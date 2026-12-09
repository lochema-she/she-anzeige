use std::time::{Duration, Instant};

use qitech_lib::ethercat_hal::devices::wago_modules::wago_750_430::Wago750_430;
use qitech_lib::ethercat_hal::devices::wago_modules::wago_750_501::Wago750_501;
use qitech_lib::ethercat_hal::io::digital_input::DigitalInputDevice;
use qitech_lib::ethercat_hal::io::digital_output::DigitalOutputDevice;
use qitech_lib::machines::{
    Machine, MachineDataRegistry, MachineError, MachineIdentificationUnique,
};

use crate::{MachineApi, QiTechMachine};

use super::ChairliftMachine;

impl ChairliftMachine {
    /// Index im Prozessabbild der WAGO 750-430 für jeden Eingang.
    /// Gewünschte Belegung: Klemme 1 bis 4 = DI1 bis DI4, Klemme 5 bis 8 frei.
    ///
    /// Der Index ist nicht gleich der Klemmennummer minus 1 (an der Maschine
    /// festgestellt: Index 0 = KL1, 2 = KL2, 4 = KL3, 6 = KL4, 1 = KL5, 5 = KL7).
    /// Belegung am 06.12.2026 an der Maschine geprüft; nicht ohne neuen Test ändern.
    /// Die Karte „Eingänge“ zeigt alle 8 Bits roh an.
    const ENCODER_PORT: usize = 0; // DI1 Encoder, KL1
    const VALLEY_EXIT_PORT: usize = 2; // DI2 Ausfahrt Talstation, KL2
    const MARK_KEY_PORT: usize = 4; // DI3 Markiertaste, KL3
    const VALLEY_ENTRY_PORT: usize = 6; // DI4 Einfahrt Talstation, KL4

    /// Ausgänge auf der WAGO 750-517 (2 Relais, Wechsler). Der Koppler meldet sie
    /// mit derselben Kennung wie eine 750-501 (0x80000022 = 2 digitale Ausgänge),
    /// darum wird sie über den Treiber `Wago750_501` angesprochen. Prozessabbild:
    /// Bit 0 = Relais 1, Bit 1 = Relais 2.
    /// Verdrahtung: Ausgang 1 zwischen Klemme 1 und 2,
    /// Ausgang 2 zwischen Klemme 5 und 6. Am 06.12.2026 an der Maschine geprüft
    /// (Testknöpfe „Ausgang 1/2 testen“).
    const MOUNTAIN_OUTPUT_PORT: usize = 0; // DO1 Bergstation, Klemme 1–2
    const VALLEY_OUTPUT_PORT: usize = 1; // DO2 Talstation, Klemme 5–6

    /// Schreibt DO1/DO2 auf das erste 2-Kanal-Ausgangsmodul (750-517) am Koppler.
    fn write_outputs(&mut self, now: Instant) {
        let levels = [self.outputs[0].is_on(now), self.outputs[1].is_on(now)];
        self.output_levels = levels;
        let mut coupler = self.wago_750_354.borrow_mut();
        let Some(dout) = coupler
            .slot_devices
            .iter_mut()
            .flatten()
            .find_map(|device| device.as_any_mut().downcast_mut::<Wago750_501>())
        else {
            return;
        };
        dout.set_output(Self::MOUNTAIN_OUTPUT_PORT, levels[0]);
        dout.set_output(Self::VALLEY_OUTPUT_PORT, levels[1]);
    }

    /// Reads all 8 bits of the first 750-430 on the coupler, by process image index.
    fn read_raw_inputs(&self) -> [bool; 8] {
        let coupler = self.wago_750_354.borrow();
        let di = coupler
            .slot_devices
            .iter()
            .flatten()
            .find_map(|device| device.as_any().downcast_ref::<Wago750_430>());
        std::array::from_fn(|port| di.and_then(|di| di.get_input(port).ok()).unwrap_or(false))
    }

    /// Samples DI1 to DI4. DI1 counts a rope pulse on every rising edge
    /// (single channel, always forward). DI2 to DI4 are debounced and act on
    /// their rising edge.
    fn poll_inputs(&mut self, now: Instant) {
        let raw = self.read_raw_inputs();
        self.raw_inputs = raw;
        let encoder = raw[Self::ENCODER_PORT];
        let valley_exit = raw[Self::VALLEY_EXIT_PORT];
        let mark_key = raw[Self::MARK_KEY_PORT];
        let valley_entry = raw[Self::VALLEY_ENTRY_PORT];

        if encoder && !self.last_encoder_input {
            self.process_encoder_pulse();
        }
        self.last_encoder_input = encoder;

        let pulses = self
            .virtual_encoder
            .tick(now, self.tracker.config().pulses_per_meter);
        self.add_pulses(pulses);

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
        self.fire_pending_outputs(now);
        self.write_outputs(now);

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
