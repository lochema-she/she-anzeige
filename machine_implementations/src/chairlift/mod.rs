use std::{cell::RefCell, rc::Rc, time::Instant};

use control_core::socketio::namespace::NamespaceCacheingLogic;
use qitech_lib::ethercat_hal::devices::wago_modules::wago_750_354::Wago750_354;
use qitech_lib::machines::{MachineIdentification, MachineIdentificationUnique};
use tokio::sync::mpsc::{Receiver, Sender};

use crate::{MACHINE_CHAIRLIFT_V1, MachineMessage, VENDOR_QITECH};

pub mod act;
pub mod api;
pub mod chair;
pub mod config;
pub mod new;
pub mod position;
pub mod settings;
pub mod signals;
pub mod tracker;

pub struct ChairliftMachine {
    pub machine_identification_unique: MachineIdentificationUnique,

    sender: Sender<MachineMessage>,
    receiver: Receiver<MachineMessage>,

    /// WAGO 750-354 bus coupler carrying the 750-430 DI module (DI1 to DI4).
    wago_750_354: Rc<RefCell<Wago750_354>>,
    /// Last sampled encoder input value, used for software rising-edge detection.
    last_encoder_input: bool,
    /// Alle 8 Bits der 750-430 nach Index im Prozessabbild, für die Inbetriebnahme.
    raw_inputs: [bool; 8],
    /// DI2: Näherungsschalter Ausfahrt Talstation.
    valley_exit_input: signals::DebouncedInput,
    /// DI3: Markiertaste.
    mark_key_input: signals::DebouncedInput,
    /// DI4: Näherungsschalter Einfahrt Talstation.
    valley_entry_input: signals::DebouncedInput,

    /// Virtueller Impulsgeber für Tests. Solange er läuft, wird DI1 ignoriert.
    virtual_encoder: signals::VirtualEncoder,
    speed: signals::SpeedEstimator,
    /// Seilmeterzähler mit Rückstellknopf, nur im Testmodus sichtbar.
    rope_meter_counter: signals::RopeMeterCounter,

    namespace: api::ChairliftMachineNamespace,
    last_state_emit: Instant,

    pub tracker: tracker::ChairTracker,

    /// Einstellungen (in Impulsen) und wo sie gespeichert werden.
    settings: settings::ChairliftSettings,
    settings_path: std::path::PathBuf,
    /// Fehlermeldung vom letzten Speichern, für die Oberfläche.
    settings_error: Option<String>,
    settings_lock: signals::SettingsLock,
    /// Testmodus: blendet Testknöpfe und Ausgangshinweis ein. Nach dem Start aus.
    test_mode: bool,
    /// DO1 (Bergstation) und DO2 (Talstation).
    outputs: [signals::PulseOutput; 2],
    output_levels: [bool; 2],
    /// Ausgelöste Ausgänge, die im nächsten Zyklus geschaltet werden.
    pending_triggers: Vec<tracker::OutputTrigger>,
    last_output_event: Option<api::OutputEvent>,
}

/// Activates the first inactive chair. Superseded by
/// [`tracker::ChairTracker::departure`], which takes the chairs in a circle;
/// kept for the original tests.
#[cfg_attr(not(test), allow(dead_code))]
fn activate_next_chair(
    chairs: &mut [chair::Chair],
    position: position::RopePosition,
) -> Option<u16> {
    if let Some(chair) = chairs.iter_mut().find(|chair| !chair.is_active()) {
        let id = chair.id;
        chair.activate(position);
        Some(id)
    } else {
        None
    }
}

impl ChairliftMachine {
    pub const MACHINE_IDENTIFICATION: MachineIdentification = MachineIdentification {
        vendor: VENDOR_QITECH,
        machine: MACHINE_CHAIRLIFT_V1,
    };

    pub fn chair(&self, id: u16) -> Option<&chair::Chair> {
        self.tracker.chair(id)
    }

    pub fn chair_count(&self) -> usize {
        self.tracker.chairs().len()
    }

    /// Ein echter Encoder-Impuls (DI1). Ignoriert, solange der virtuelle
    /// Impulsgeber läuft, damit sich die beiden nicht addieren.
    pub fn process_encoder_pulse(&mut self) {
        if !self.virtual_encoder.enabled() {
            self.add_pulses(1);
        }
    }

    /// Impulse an den Tracker geben und ausgelöste Ausgänge vormerken.
    fn add_pulses(&mut self, pulses: u64) {
        let triggers = self.tracker.add_pulses(pulses);
        self.pending_triggers.extend(triggers);
    }

    /// Einstellungen übernehmen (ohne zu speichern).
    fn apply_settings(&mut self, settings: settings::ChairliftSettings) {
        self.settings = settings;
        self.tracker.set_config(settings.to_config());
        self.tracker.set_output_leads(
            settings.output_mountain.lead_pulses,
            settings.output_valley.lead_pulses,
        );
        self.virtual_encoder
            .set_speed_mps(settings.virtual_encoder_speed_mps);
    }

    /// Einstellungen prüfen, speichern und übernehmen.
    pub fn save_settings(&mut self, settings: settings::ChairliftSettings) -> Result<(), String> {
        settings.validate()?;
        settings.save(&self.settings_path).map_err(|e| {
            format!(
                "Speichern nach {} fehlgeschlagen: {e}",
                self.settings_path.display()
            )
        })?;
        self.apply_settings(settings);
        tracing::info!("Chairlift: Einstellungen gespeichert: {settings:?}");
        Ok(())
    }

    /// Testmodus ein/aus. Aus schaltet auch den virtuellen Impulsgeber aus.
    pub fn set_test_mode(&mut self, enabled: bool) {
        self.test_mode = enabled;
        if !enabled {
            self.virtual_encoder.set_enabled(false);
        }
    }

    /// Schaltet DO1/DO2 für ausgelöste Ausgänge ein.
    fn fire_pending_outputs(&mut self, now: std::time::Instant) {
        for trigger in std::mem::take(&mut self.pending_triggers) {
            let (index, out, lead_pulses) = match trigger.output {
                1 => (
                    0,
                    self.settings.output_mountain,
                    self.settings.output_mountain.lead_pulses,
                ),
                _ => (
                    1,
                    self.settings.output_valley,
                    self.settings.output_valley.lead_pulses,
                ),
            };
            self.outputs[index].trigger(now, std::time::Duration::from_millis(out.pulse_ms));
            tracing::info!(
                "Chairlift: Ausgang {}: Impuls {} ms, markierter Sessel {} ist {} Impulse vor der Station",
                trigger.output,
                out.pulse_ms,
                trigger.chair_id,
                lead_pulses
            );
            self.record_output_event(trigger.output, out.pulse_ms, Some(lead_pulses));
        }
    }

    fn record_output_event(&mut self, output: u8, pulse_ms: u64, lead_pulses: Option<u64>) {
        let seq = self.last_output_event.as_ref().map_or(1, |e| e.seq + 1);
        let ppm = self.tracker.config().pulses_per_meter.max(1) as f64;
        self.last_output_event = Some(api::OutputEvent {
            seq,
            output,
            pulse_s: pulse_ms as f64 / 1000.0,
            lead_meters: lead_pulses.map(|p| p as f64 / ppm),
        });
    }

    /// Seilmeterzähler auf 0 stellen (Testknopf „Zurücksetzen“).
    pub fn reset_rope_meter_counter(&mut self) {
        self.rope_meter_counter.reset(self.tracker.total_pulses());
    }

    /// Testknopf: Ausgang von Hand pulsen, um die Verdrahtung zu prüfen.
    pub fn test_output(&mut self, output: u8, now: std::time::Instant) {
        let (index, out) = match output {
            1 => (0, self.settings.output_mountain),
            2 => (1, self.settings.output_valley),
            _ => return,
        };
        self.outputs[index].trigger(now, std::time::Duration::from_millis(out.pulse_ms));
        self.record_output_event(output, out.pulse_ms, None);
    }

    pub fn chair_position(&self, id: u16) -> Option<u64> {
        self.tracker.traveled(id)
    }

    /// Ausfahrt Talstation (DI2 oder Testknopf).
    pub fn departure(&mut self) -> u16 {
        let id = self.tracker.departure();
        tracing::debug!("Chairlift: Sessel {id} fährt aus der Talstation aus");
        id
    }

    /// Einfahrt Talstation (DI4).
    pub fn valley_entry(&mut self) -> tracker::ValleyEntry {
        let result = self.tracker.valley_entry();
        match result {
            tracker::ValleyEntry::Corrected {
                id,
                deviation_pulses,
            } => tracing::warn!(
                "Chairlift: Abweichung Sesselposition bei Einfahrt Talstation: Sessel {id}, {deviation_pulses} Impulse, korrigiert"
            ),
            tracker::ValleyEntry::NoChairNearby => tracing::warn!(
                "Chairlift: Einfahrt Talstation, aber rechnerisch kein Sessel in der Nähe"
            ),
            other => tracing::debug!("Chairlift: Einfahrt Talstation: {other:?}"),
        }
        result
    }

    /// Markiertaste (DI3 oder Testknopf).
    pub fn press_mark_key(&mut self) {
        self.tracker.press_mark_key();
    }

    pub fn get_state(&self) -> api::StateEvent {
        let config = self.tracker.config();
        let pulses_per_meter = config.pulses_per_meter;
        let rope_position = self.tracker.rope_position();
        let total = self.tracker.total_pulses();

        api::StateEvent {
            rope_position_pulses: rope_position.pulses(),
            rope_length_pulses: rope_position.rope_length_pulses(),
            rope_position_meters: rope_position.meters(pulses_per_meter),
            valley_to_mountain_pulses: config.valley_to_mountain_pulses,
            mountain_to_valley_pulses: config.mountain_to_valley_pulses,
            mountain_station_pulses: config.mountain_station_pulses,
            valley_station_pulses: config.valley_station_pulses,
            dwell_berg_pulses: config.dwell_berg_pulses(),
            pulses_per_meter,
            speed_mps: self.speed.speed_mps(),
            rope_meter_counter: api::RopeMeterCounterEvent {
                pulses: self.rope_meter_counter.pulses(total),
                meters: self.rope_meter_counter.meters(total, pulses_per_meter),
            },
            mark_pending: self.tracker.mark_pending(),
            deviation_warning: self.tracker.deviation_warning().map(|warning| {
                api::DeviationWarningEvent {
                    meters: warning
                        .deviation_pulses
                        .map(|p| p as f64 / pulses_per_meter as f64),
                }
            }),
            test_mode: self.test_mode,
            settings: self.settings,
            settings_unlocked: self.settings_lock.is_unlocked(std::time::Instant::now()),
            wrong_password: self.settings_lock.wrong_password(),
            settings_error: self.settings_error.clone(),
            outputs: api::OutputsEvent {
                do1: self.output_levels[0],
                do2: self.output_levels[1],
            },
            last_output_event: self.last_output_event.clone(),
            virtual_encoder: api::VirtualEncoderEvent {
                enabled: self.virtual_encoder.enabled(),
                speed_mps: self.virtual_encoder.speed_mps(),
            },
            inputs: api::InputsEvent {
                di1: self.last_encoder_input,
                di2: self.valley_exit_input.level(),
                di3: self.mark_key_input.level(),
                di4: self.valley_entry_input.level(),
                raw: self.raw_inputs,
            },
            chairs: self
                .tracker
                .chairs()
                .iter()
                .map(|chair| {
                    let position_pulses = chair.traveled(total).unwrap_or(0);
                    let section = self.tracker.section(chair);
                    api::ChairEvent {
                        id: chair.id,
                        status: chair.state,
                        section,
                        position_pulses,
                        position_meters: position_pulses as f64 / pulses_per_meter as f64,
                        meter: if chair.is_active() {
                            config.scale_meters(position_pulses)
                        } else {
                            0.0
                        },
                        marked: chair.marked,
                    }
                })
                .collect(),
        }
    }

    pub fn emit_state(&mut self) {
        let event = self.get_state().build();
        self.namespace
            .emit(api::ChairliftMachineEvents::State(event));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_chairs() -> Vec<chair::Chair> {
        let config = config::ChairliftConfig::default();

        (1..=113)
            .map(|id| chair::Chair::new(id, position::RopePosition::new(&config)))
            .collect()
    }

    #[test]
    fn machine_has_113_chairs() {
        let chairs = test_chairs();

        assert_eq!(chairs.len(), 113);
    }

    #[test]
    fn activate_next_chair_activates_first_chair() {
        let mut chairs = test_chairs();
        let position = position::RopePosition::new(&config::ChairliftConfig::default());

        let id = activate_next_chair(&mut chairs, position);

        assert_eq!(id, Some(1));
        assert_eq!(chairs[0].state, chair::ChairState::OnRope);
        assert_eq!(chairs[0].start_position.pulses(), 0);
    }

    #[test]
    fn activate_next_chair_activates_second_chair() {
        let mut chairs = test_chairs();
        let config = config::ChairliftConfig::default();

        let first_position = position::RopePosition::new(&config);
        let first_id = activate_next_chair(&mut chairs, first_position);

        let mut second_position = position::RopePosition::new(&config);
        second_position.set_pulses(5000);

        let second_id = activate_next_chair(&mut chairs, second_position);

        assert_eq!(first_id, Some(1));
        assert_eq!(second_id, Some(2));

        assert_eq!(chairs[0].state, chair::ChairState::OnRope);
        assert_eq!(chairs[1].state, chair::ChairState::OnRope);

        assert_eq!(chairs[0].start_position.pulses(), 0);
        assert_eq!(chairs[1].start_position.pulses(), 5000);
    }

    #[test]
    fn encoder_pulse_moves_rope_position() {
        let config = config::ChairliftConfig::default();

        let mut position = position::RopePosition::new(&config);

        assert_eq!(position.pulses(), 0);

        position.add_one_pulse();

        assert_eq!(position.pulses(), 1);

        position.add_pulses(99);

        assert_eq!(position.pulses(), 100);
    }

    #[test]
    fn chair_position_follows_rope_position() {
        let config = config::ChairliftConfig::default();

        let mut chairs = test_chairs();

        let start_position = position::RopePosition::new(&config);

        let id = activate_next_chair(&mut chairs, start_position);

        assert_eq!(id, Some(1));

        let mut current_position = position::RopePosition::new(&config);
        current_position.add_pulses(1000);

        let chair = &chairs[0];

        assert_eq!(chair.position(current_position), 1000);
    }

    #[test]
    fn chair_position_follows_rope_position_across_wrap() {
        let config = config::ChairliftConfig::default();
        let mut chairs = test_chairs();

        let mut start_position = position::RopePosition::new(&config);
        start_position.set_pulses(config.total_rope_pulses() - 100);

        let id = activate_next_chair(&mut chairs, start_position);

        assert_eq!(id, Some(1));

        let mut current_position = position::RopePosition::new(&config);
        current_position.set_pulses(100);

        let chair = &chairs[0];

        assert_eq!(chair.position(current_position), 200);
    }

    #[test]
    fn departure_activates_next_chair_at_current_position() {
        let config = config::ChairliftConfig::default();
        let mut chairs = test_chairs();

        let mut current_position = position::RopePosition::new(&config);
        current_position.set_pulses(5000);

        let id = activate_next_chair(&mut chairs, current_position);

        assert_eq!(id, Some(1));
        assert_eq!(chairs[0].state, chair::ChairState::OnRope);
        assert_eq!(chairs[0].start_position.pulses(), 5000);
    }
}
