use std::time::{Duration, Instant};

use qitech_lib::ethercat_hal::devices::wago_modules::wago_750_430::Wago750_430;
use qitech_lib::ethercat_hal::io::digital_input::DigitalInputDevice;
use qitech_lib::machines::{
    Machine, MachineDataRegistry, MachineError, MachineIdentificationUnique,
};

use crate::{MachineApi, QiTechMachine};

use super::ChairliftMachine;

impl ChairliftMachine {
    /// Index im Prozessabbild der WAGO 750-430 für jeden Eingang. Die DI-Nummern
    /// sind wie auf der Klemme aufgedruckt; WAGO nummeriert abwechselnd
    /// (links DI1, DI3, DI5, DI7, rechts DI2, DI4, DI6, DI8). Der Index ist nicht
    /// gleich der DI-Nummer minus 1. Diese Zuordnung wurde am 06.12.2026 an der
    /// Maschine geprüft und funktioniert; nicht ohne neuen Test ändern.
    const ENCODER_PORT: usize = 0; // DI1 Encoder
    const MARK_KEY_PORT: usize = 1; // DI3 Markiertaste
    const VALLEY_EXIT_PORT: usize = 4; // DI2 Ausfahrt Talstation
    const VALLEY_ENTRY_PORT: usize = 5; // DI4 Einfahrt Talstation

    /// Reads DI1 to DI4 from the first 750-430 on the coupler.
    fn read_inputs(&self) -> [bool; 4] {
        let coupler = self.wago_750_354.borrow();
        let di = coupler
            .slot_devices
            .iter()
            .flatten()
            .find_map(|device| device.as_any().downcast_ref::<Wago750_430>());
        let read = |port: usize| di.and_then(|di| di.get_input(port).ok()).unwrap_or(false);
        [
            read(Self::ENCODER_PORT),
            read(Self::VALLEY_EXIT_PORT),
            read(Self::MARK_KEY_PORT),
            read(Self::VALLEY_ENTRY_PORT),
        ]
    }

    /// Samples DI1 to DI4. DI1 counts a rope pulse on every rising edge
    /// (single channel, always forward). DI2 to DI4 are debounced and act on
    /// their rising edge.
    fn poll_inputs(&mut self, now: Instant) {
        let [encoder, valley_exit, mark_key, valley_entry] = self.read_inputs();

        if encoder && !self.last_encoder_input {
            self.process_encoder_pulse();
        }
        self.last_encoder_input = encoder;

        let pulses = self
            .virtual_encoder
            .tick(now, self.tracker.config().pulses_per_meter);
        self.tracker.add_pulses(pulses);

        // Einfahrt vor Ausfahrt auswerten, damit bei gleichzeitigen Flanken der
        // einfahrende Sessel gelöscht wird, bevor der nächste ausfährt.
        if self.valley_entry_input.update(valley_entry, now) {
            self.valley_entry();
        }
        if self.mark_key_input.update(mark_key, now) {
            self.press_mark_key();
        }
        if self.valley_exit_input.update(valley_exit, now) {
            self.departure();
        }

        self.speed.update(
            now,
            self.tracker.total_pulses(),
            self.tracker.config().pulses_per_meter,
        );
    }
}

impl Machine for ChairliftMachine {
    fn act(&mut self, _registry: Option<&mut MachineDataRegistry>) -> Result<(), MachineError> {
        while let Ok(msg) = self.receiver.try_recv() {
            self.act_machine_message(msg);
        }

        let now = Instant::now();
        self.poll_inputs(now);

        if now.duration_since(self.last_state_emit) > Duration::from_secs_f64(1.0 / 30.0) {
            self.emit_state();
            self.last_state_emit = now;
        }

        Ok(())
    }

    fn react(&mut self, _registry: &MachineDataRegistry) {}

    fn get_identification(&self) -> MachineIdentificationUnique {
        self.machine_identification_unique
    }
}

impl QiTechMachine for ChairliftMachine {}
