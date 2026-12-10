use std::sync::Arc;

use control_core::socketio::{
    event::{Event, GenericEvent},
    namespace::{
        CacheFn, CacheableEvents, Namespace, NamespaceCacheingLogic, cache_first_and_last_event,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{MachineApi, MachineMessage, MachineValues};

use super::{
    ChairliftMachine,
    chair::{ChairSection, ChairState},
    settings::{ChairliftSettings, SETTINGS_PASSWORD},
};

#[derive(Serialize, Debug, Clone)]
pub struct ChairEvent {
    pub id: u16,
    /// `NotActive` (in der Talstation) oder `OnRope` (unterwegs).
    pub status: ChairState,
    /// Abschnitt des Umlaufs, siehe SPEC 5.1.
    pub section: ChairSection,
    /// Umlaufposition `s` seit der Ausfahrt Talstation.
    pub position_pulses: u64,
    pub position_meters: f64,
    /// Position auf der Meterskala (0 m = Talstation), auf beiden Linien.
    pub meter: f64,
    pub marked: bool,
}

#[derive(Serialize, Debug, Clone)]
pub struct DeviationWarningEvent {
    /// Abweichung in Metern, `None` wenn rechnerisch kein Sessel in der Nähe war.
    pub meters: Option<f64>,
}

#[derive(Serialize, Debug, Clone)]
pub struct VirtualEncoderEvent {
    pub enabled: bool,
    pub speed_mps: f64,
}

/// Seilmeterzähler im Testmodus: gefahrene Strecke seit dem letzten Zurücksetzen.
#[derive(Serialize, Debug, Clone)]
pub struct RopeMeterCounterEvent {
    pub pulses: u64,
    pub meters: f64,
}

/// Entprellte Pegel der Eingänge, zur Kontrolle bei der Inbetriebnahme.
#[derive(Serialize, Debug, Clone)]
pub struct InputsEvent {
    pub di1: bool,
    pub di2: bool,
    pub di3: bool,
    pub di4: bool,
    /// Alle 8 Bits der 750-430 nach Index im Prozessabbild (0 bis 7).
    pub raw: [bool; 8],
}

/// Pegel der Ausgänge DO1 (Bergstation) und DO2 (Talstation).
#[derive(Serialize, Debug, Clone)]
pub struct OutputsEvent {
    pub do1: bool,
    pub do2: bool,
}

/// Letzter Ausgangsimpuls, für den Hinweis im Testmodus (SPEC 5.6).
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct OutputEvent {
    /// Fortlaufende Nummer, damit die Oberfläche neue Impulse erkennt.
    pub seq: u64,
    /// 1 = Bergstation, 2 = Talstation.
    pub output: u8,
    pub pulse_s: f64,
    /// Vorlauf in Metern, `None` beim Testknopf „Ausgang testen“.
    pub lead_meters: Option<f64>,
}

#[derive(Serialize, Debug, Clone)]
pub struct StateEvent {
    pub rope_position_pulses: u64,
    pub rope_length_pulses: u64,
    pub rope_position_meters: f64,
    // Layout of the loop, so the frontend can draw it to scale instead of assuming
    // a symmetric track. Mirrors `ChairliftConfig`.
    pub valley_to_mountain_pulses: u64,
    pub mountain_to_valley_pulses: u64,
    pub mountain_station_pulses: u64,
    pub valley_station_pulses: u64,
    pub dwell_berg_pulses: u64,
    pub pulses_per_meter: u64,
    pub speed_mps: f64,
    pub rope_meter_counter: RopeMeterCounterEvent,
    pub mark_pending: bool,
    pub deviation_warning: Option<DeviationWarningEvent>,
    pub test_mode: bool,
    /// Aktuelle Einstellungen in Impulsen bzw. Millisekunden.
    pub settings: ChairliftSettings,
    /// Einstellungen per Passwort freigeschaltet.
    pub settings_unlocked: bool,
    /// Letzter Entsperrversuch hatte ein falsches Passwort.
    pub wrong_password: bool,
    /// Fehlermeldung vom letzten Speichern, `None` wenn alles gut ging.
    pub settings_error: Option<String>,
    pub outputs: OutputsEvent,
    pub last_output_event: Option<OutputEvent>,
    pub virtual_encoder: VirtualEncoderEvent,
    pub inputs: InputsEvent,
    pub chairs: Vec<ChairEvent>,
}

impl StateEvent {
    pub fn build(&self) -> Event<Self> {
        Event::new("StateEvent", self.clone())
    }
}

pub enum ChairliftMachineEvents {
    State(Event<StateEvent>),
}

impl CacheableEvents<ChairliftMachineEvents> for ChairliftMachineEvents {
    fn event_value(&self) -> GenericEvent {
        match self {
            ChairliftMachineEvents::State(event) => event.clone().into(),
        }
    }

    fn event_cache_fn(&self) -> CacheFn {
        cache_first_and_last_event()
    }
}

#[derive(Debug, Clone)]
pub struct ChairliftMachineNamespace {
    pub namespace: Option<Namespace>,
}

impl NamespaceCacheingLogic<ChairliftMachineEvents> for ChairliftMachineNamespace {
    fn emit(&mut self, events: ChairliftMachineEvents) {
        let event = Arc::new(events.event_value());
        let buffer_fn = events.event_cache_fn();
        if let Some(ns) = &mut self.namespace {
            ns.emit(event, &buffer_fn);
        }
    }
}

#[derive(Deserialize, Serialize, Debug, PartialEq)]
pub enum Mutation {
    /// Testknopf „Abfahrt auslösen“: wirkt wie eine Flanke an DI2. Nur im Testmodus.
    Departure,
    /// Knopf „Markiertaste“: wirkt wie eine Flanke an DI3. Im Testmodus oder wenn
    /// die Markiertaste am Bildschirm in den Einstellungen eingeschaltet ist.
    MarkKey,
    /// Markierung eines Sessels per Mausklick setzen oder entfernen.
    SetMarked { id: u16, marked: bool },
    /// Virtuellen Impulsgeber ein- oder ausschalten. Nur im Testmodus.
    SetVirtualEncoder { enabled: bool },
    /// Testknopf: Ausgang 1 oder 2 einmal pulsen. Nur im Testmodus.
    TestOutput { output: u8 },
    /// Seilmeterzähler auf 0 stellen. Nur im Testmodus.
    ResetRopeMeterCounter,
    /// Einstellungen mit dem Passwort freischalten.
    Unlock { password: String },
    /// Einstellungen wieder sperren (beim Verlassen der Seite).
    Lock,
    /// Einstellungen speichern (Werte in Impulsen). Nur wenn freigeschaltet.
    SaveSettings { settings: ChairliftSettings },
    /// Testmodus ein- oder ausschalten. Nur wenn freigeschaltet.
    SetTestMode { enabled: bool },
}

impl MachineApi for ChairliftMachine {
    fn act_machine_message(&mut self, msg: MachineMessage) {
        match msg {
            MachineMessage::SubscribeNamespace(namespace) => {
                self.namespace.namespace = Some(namespace);
                self.emit_state();
            }
            MachineMessage::UnsubscribeNamespace => self.namespace.namespace = None,
            MachineMessage::HttpApiJsonRequest(value) => {
                let _res = self.api_mutate(value);
            }
            MachineMessage::RequestValues(sender) => {
                sender
                    .send(MachineValues {
                        state: serde_json::to_value(self.get_state())
                            .expect("Failed to serialize state"),
                        live_values: serde_json::Value::Null,
                    })
                    .expect("Failed to send values");
            }
        }
    }

    fn get_api_sender(&self) -> tokio::sync::mpsc::Sender<MachineMessage> {
        self.sender.clone()
    }

    fn api_mutate(&mut self, value: Value) -> Result<(), anyhow::Error> {
        let mutation: Mutation = serde_json::from_value(value)?;
        let now = std::time::Instant::now();
        let unlocked = self.settings_lock.is_unlocked(now);
        let test_mode = self.test_mode;
        let result = match mutation {
            Mutation::SetMarked { id, marked } => {
                self.tracker.set_marked(id, marked);
                Ok(())
            }
            Mutation::MarkKey if !test_mode && !self.settings.screen_mark_key => Err(
                anyhow::anyhow!("Chairlift: Markiertaste am Bildschirm ist ausgeschaltet"),
            ),
            Mutation::Departure
            | Mutation::SetVirtualEncoder { .. }
            | Mutation::TestOutput { .. }
            | Mutation::ResetRopeMeterCounter
                if !test_mode =>
            {
                Err(anyhow::anyhow!(
                    "Chairlift: Testfunktion ohne Testmodus abgelehnt"
                ))
            }
            Mutation::Departure => {
                self.departure();
                Ok(())
            }
            Mutation::MarkKey => {
                self.press_mark_key();
                Ok(())
            }
            Mutation::SetVirtualEncoder { enabled } => {
                self.virtual_encoder.set_enabled(enabled);
                Ok(())
            }
            Mutation::TestOutput { output } => {
                self.test_output(output, now);
                Ok(())
            }
            Mutation::ResetRopeMeterCounter => {
                self.reset_rope_meter_counter();
                Ok(())
            }
            Mutation::Unlock { password } => {
                if self.settings_lock.unlock(&password, SETTINGS_PASSWORD, now) {
                    self.settings_error = None;
                    Ok(())
                } else {
                    Err(anyhow::anyhow!("Chairlift: falsches Passwort"))
                }
            }
            Mutation::Lock => {
                self.settings_lock.lock();
                self.settings_error = None;
                Ok(())
            }
            Mutation::SaveSettings { .. } | Mutation::SetTestMode { .. } if !unlocked => Err(
                anyhow::anyhow!("Chairlift: Einstellungen sind nicht freigeschaltet"),
            ),
            Mutation::SaveSettings { settings } => {
                let result = self.save_settings(settings);
                self.settings_error = result.clone().err();
                result.map_err(|e| anyhow::anyhow!(e))
            }
            Mutation::SetTestMode { enabled } => {
                self.set_test_mode(enabled);
                Ok(())
            }
        };
        if let Err(e) = &result {
            tracing::warn!("{e}");
        }
        self.emit_state();
        result
    }

    fn api_event_namespace(&mut self) -> Option<Namespace> {
        self.namespace.namespace.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn mutations_parse_from_frontend_json() {
        assert_eq!(
            serde_json::from_value::<Mutation>(json!("Departure")).unwrap(),
            Mutation::Departure
        );
        assert_eq!(
            serde_json::from_value::<Mutation>(json!("MarkKey")).unwrap(),
            Mutation::MarkKey
        );
        assert_eq!(
            serde_json::from_value::<Mutation>(json!({"SetMarked": {"id": 7, "marked": true}}))
                .unwrap(),
            Mutation::SetMarked {
                id: 7,
                marked: true
            }
        );
        assert_eq!(
            serde_json::from_value::<Mutation>(json!({"SetVirtualEncoder": {"enabled": true}}))
                .unwrap(),
            Mutation::SetVirtualEncoder { enabled: true }
        );
        assert_eq!(
            serde_json::from_value::<Mutation>(json!({"TestOutput": {"output": 2}})).unwrap(),
            Mutation::TestOutput { output: 2 }
        );
        assert_eq!(
            serde_json::from_value::<Mutation>(json!("ResetRopeMeterCounter")).unwrap(),
            Mutation::ResetRopeMeterCounter
        );
        assert_eq!(
            serde_json::from_value::<Mutation>(json!({"Unlock": {"password": "3778"}})).unwrap(),
            Mutation::Unlock {
                password: "3778".into()
            }
        );
        assert_eq!(
            serde_json::from_value::<Mutation>(json!({"SetTestMode": {"enabled": true}})).unwrap(),
            Mutation::SetTestMode { enabled: true }
        );
        let settings = ChairliftSettings::default();
        assert_eq!(
            serde_json::from_value::<Mutation>(
                json!({"SaveSettings": {"settings": serde_json::to_value(settings).unwrap()}})
            )
            .unwrap(),
            Mutation::SaveSettings { settings }
        );
    }
}
