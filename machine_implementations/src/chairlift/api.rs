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
    pub mark_pending: bool,
    pub deviation_warning: Option<DeviationWarningEvent>,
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
    /// Testknopf „Abfahrt auslösen“: wirkt wie eine Flanke an DI2.
    Departure,
    /// Testknopf „Markiertaste“: wirkt wie eine Flanke an DI3.
    MarkKey,
    /// Markierung eines Sessels per Mausklick setzen oder entfernen.
    SetMarked { id: u16, marked: bool },
    /// Virtuellen Impulsgeber ein- oder ausschalten.
    SetVirtualEncoder { enabled: bool },
    /// Geschwindigkeit des virtuellen Impulsgebers in m/s (0 bis 5).
    SetVirtualEncoderSpeed { speed_mps: f64 },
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
        match mutation {
            Mutation::Departure => {
                self.departure();
            }
            Mutation::MarkKey => self.press_mark_key(),
            Mutation::SetMarked { id, marked } => {
                self.tracker.set_marked(id, marked);
            }
            Mutation::SetVirtualEncoder { enabled } => self.virtual_encoder.set_enabled(enabled),
            Mutation::SetVirtualEncoderSpeed { speed_mps } => {
                self.virtual_encoder.set_speed_mps(speed_mps);
            }
        }
        self.emit_state();
        Ok(())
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
            serde_json::from_value::<Mutation>(
                json!({"SetVirtualEncoderSpeed": {"speed_mps": 2.5}})
            )
            .unwrap(),
            Mutation::SetVirtualEncoderSpeed { speed_mps: 2.5 }
        );
    }
}
