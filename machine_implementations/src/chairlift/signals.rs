//! Hardware-unabhängige Signalverarbeitung: Entprellung der Sensoreingänge,
//! virtueller Impulsgeber und Geschwindigkeitsmessung. Alles mit explizit
//! übergebenen Zeitpunkten, damit es ohne Hardware testbar ist.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Entprellter Digitaleingang mit Erkennung der steigenden Flanke.
///
/// Ein neuer Pegel gilt erst, wenn er `stable_for` lang unverändert anliegt.
/// Für die induktiven Näherungsschalter (DI2, DI4) und die Markiertaste (DI3).
/// Nicht für den Encoder (DI1), der bis ~145 Hz schnell ist.
#[derive(Debug, Clone)]
pub struct DebouncedInput {
    stable: bool,
    candidate: bool,
    candidate_since: Option<Instant>,
    stable_for: Duration,
}

impl DebouncedInput {
    pub const DEFAULT_STABLE_FOR: Duration = Duration::from_millis(20);

    pub fn new(stable_for: Duration) -> Self {
        Self {
            stable: false,
            candidate: false,
            candidate_since: None,
            stable_for,
        }
    }

    pub fn level(&self) -> bool {
        self.stable
    }

    /// Neuen Rohwert übernehmen. Gibt `true` zurück, wenn der entprellte Pegel
    /// gerade von LO auf HI gewechselt hat.
    pub fn update(&mut self, raw: bool, now: Instant) -> bool {
        if raw == self.stable {
            self.candidate = raw;
            self.candidate_since = None;
            return false;
        }

        if raw != self.candidate || self.candidate_since.is_none() {
            self.candidate = raw;
            self.candidate_since = Some(now);
        }

        let since = self.candidate_since.unwrap_or(now);
        if now.duration_since(since) >= self.stable_for {
            self.stable = raw;
            self.candidate_since = None;
            return raw;
        }
        false
    }
}

impl Default for DebouncedInput {
    fn default() -> Self {
        Self::new(Self::DEFAULT_STABLE_FOR)
    }
}

/// Virtueller Impulsgeber für Tests: erzeugt Encoder-Impulse wie DI1 mit einer
/// einstellbaren Seilgeschwindigkeit. Simuliert nur den Encoder, nicht DI2/DI4.
#[derive(Debug, Clone)]
pub struct VirtualEncoder {
    enabled: bool,
    speed_mps: f64,
    last_tick: Option<Instant>,
    /// Bruchteil eines Impulses, der beim letzten Aufruf übrig blieb.
    fraction: f64,
}

impl VirtualEncoder {
    pub const DEFAULT_SPEED_MPS: f64 = 5.0;
    pub const MAX_SPEED_MPS: f64 = 5.0;
    /// Längere Pausen der Regelschleife nicht nachholen, damit die Sessel nach
    /// einem Hänger nicht springen.
    const MAX_STEP: Duration = Duration::from_millis(500);

    pub fn new() -> Self {
        Self {
            enabled: false,
            speed_mps: Self::DEFAULT_SPEED_MPS,
            last_tick: None,
            fraction: 0.0,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn speed_mps(&self) -> f64 {
        self.speed_mps
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        if enabled != self.enabled {
            self.last_tick = None;
            self.fraction = 0.0;
        }
        self.enabled = enabled;
    }

    /// Setzt die Geschwindigkeit, begrenzt auf 0 bis 5 m/s.
    pub fn set_speed_mps(&mut self, speed_mps: f64) {
        self.speed_mps = if speed_mps.is_finite() {
            speed_mps.clamp(0.0, Self::MAX_SPEED_MPS)
        } else {
            0.0
        };
    }

    /// Gibt die Anzahl Impulse zurück, die seit dem letzten Aufruf fällig sind.
    pub fn tick(&mut self, now: Instant, pulses_per_meter: u64) -> u64 {
        if !self.enabled {
            self.last_tick = None;
            return 0;
        }
        let Some(last) = self.last_tick.replace(now) else {
            return 0;
        };
        let dt = now.duration_since(last).min(Self::MAX_STEP);
        let exact = self.speed_mps * pulses_per_meter as f64 * dt.as_secs_f64() + self.fraction;
        // Kleiner Zuschlag gegen Rundungsfehler (z. B. 144.99999999 statt 145).
        let whole = (exact + 1e-9).floor();
        self.fraction = (exact - whole).max(0.0);
        whole as u64
    }
}

impl Default for VirtualEncoder {
    fn default() -> Self {
        Self::new()
    }
}

/// Seilgeschwindigkeit aus der Impulsrate, geglättet über ~1 s
/// (gleitender Mittelwert über 4 Fenster à 250 ms).
#[derive(Debug, Clone)]
pub struct SpeedEstimator {
    window_start: Option<(Instant, u64)>,
    rates: VecDeque<f64>,
    speed_mps: f64,
}

impl SpeedEstimator {
    const WINDOW: Duration = Duration::from_millis(250);
    const WINDOWS: usize = 4;

    pub fn new() -> Self {
        Self {
            window_start: None,
            rates: VecDeque::with_capacity(Self::WINDOWS),
            speed_mps: 0.0,
        }
    }

    pub fn speed_mps(&self) -> f64 {
        self.speed_mps
    }

    /// `total_pulses` ist der fortlaufende Impulszähler (nie zurückgesetzt).
    pub fn update(&mut self, now: Instant, total_pulses: u64, pulses_per_meter: u64) {
        let Some((start, start_pulses)) = self.window_start else {
            self.window_start = Some((now, total_pulses));
            return;
        };
        let elapsed = now.duration_since(start);
        if elapsed < Self::WINDOW {
            return;
        }
        let pulses = total_pulses.saturating_sub(start_pulses) as f64;
        let rate = pulses / elapsed.as_secs_f64();
        if self.rates.len() == Self::WINDOWS {
            self.rates.pop_front();
        }
        self.rates.push_back(rate);
        let avg = self.rates.iter().sum::<f64>() / self.rates.len() as f64;
        self.speed_mps = if pulses_per_meter > 0 {
            avg / pulses_per_meter as f64
        } else {
            0.0
        };
        self.window_start = Some((now, total_pulses));
    }
}

impl Default for SpeedEstimator {
    fn default() -> Self {
        Self::new()
    }
}

/// Ausgang mit Impuls fester Länge (DO1, DO2). Ein neuer Auslöser während
/// eines laufenden Impulses verlängert ihn bis zur vollen Länge ab jetzt.
#[derive(Debug, Clone, Default)]
pub struct PulseOutput {
    on_until: Option<Instant>,
}

impl PulseOutput {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn trigger(&mut self, now: Instant, length: Duration) {
        let until = now + length;
        self.on_until = Some(match self.on_until {
            Some(current) if current > until => current,
            _ => until,
        });
    }

    /// Pegel des Ausgangs zum Zeitpunkt `now`.
    pub fn is_on(&mut self, now: Instant) -> bool {
        match self.on_until {
            Some(until) if now < until => true,
            Some(_) => {
                self.on_until = None;
                false
            }
            None => false,
        }
    }

    pub fn off(&mut self) {
        self.on_until = None;
    }
}

/// Freischaltung der Einstellungen per Passwort. Bleibt eine Weile gültig,
/// damit nicht jeder Speichern-Klick das Passwort braucht, und läuft ab, falls
/// jemand die Einstellungen offen stehen lässt.
#[derive(Debug, Clone, Default)]
pub struct SettingsLock {
    unlocked_until: Option<Instant>,
    /// Letzter Versuch war ein falsches Passwort (für die Meldung in der Oberfläche).
    wrong_password: bool,
}

impl SettingsLock {
    pub const UNLOCK_DURATION: Duration = Duration::from_secs(15 * 60);

    pub fn unlock(&mut self, password: &str, expected: &str, now: Instant) -> bool {
        let ok = password.trim() == expected;
        self.wrong_password = !ok;
        if ok {
            self.unlocked_until = Some(now + Self::UNLOCK_DURATION);
        }
        ok
    }

    pub fn lock(&mut self) {
        self.unlocked_until = None;
        self.wrong_password = false;
    }

    pub fn is_unlocked(&self, now: Instant) -> bool {
        self.unlocked_until.is_some_and(|until| now < until)
    }

    pub fn wrong_password(&self) -> bool {
        self.wrong_password
    }
}

/// Seilmeterzähler für den Testmodus: zählt die gefahrenen Impulse seit dem
/// letzten Zurücksetzen. Hilft beim Einmessen der Einstellungen (Seillänge,
/// Verweildauer, Vorlauf). Läuft auf dem Gesamtzähler des Trackers mit, zählt
/// also echte DI1-Impulse und den virtuellen Impulsgeber gleich.
#[derive(Debug, Default, Clone, Copy)]
pub struct RopeMeterCounter {
    /// Gesamtimpulse beim letzten Zurücksetzen.
    start_pulses: u64,
}

impl RopeMeterCounter {
    /// Gefahrene Impulse seit dem letzten Zurücksetzen.
    pub fn pulses(&self, total_pulses: u64) -> u64 {
        total_pulses.saturating_sub(self.start_pulses)
    }

    /// Gefahrene Meter seit dem letzten Zurücksetzen.
    pub fn meters(&self, total_pulses: u64, pulses_per_meter: u64) -> f64 {
        self.pulses(total_pulses) as f64 / pulses_per_meter.max(1) as f64
    }

    /// Zähler auf 0 stellen.
    pub fn reset(&mut self, total_pulses: u64) {
        self.start_pulses = total_pulses;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn debounce_reports_rising_edge_after_stable_time() {
        let t0 = Instant::now();
        let mut input = DebouncedInput::new(ms(20));

        assert!(!input.update(true, t0));
        assert!(!input.update(true, t0 + ms(10)));
        assert!(input.update(true, t0 + ms(20)));
        assert!(input.level());
        // Pegel bleibt HI: keine weitere Flanke.
        assert!(!input.update(true, t0 + ms(100)));
    }

    #[test]
    fn debounce_ignores_short_spikes() {
        let t0 = Instant::now();
        let mut input = DebouncedInput::new(ms(20));

        assert!(!input.update(true, t0));
        assert!(!input.update(false, t0 + ms(5)));
        assert!(!input.update(true, t0 + ms(10)));
        assert!(!input.update(true, t0 + ms(25)));
        assert!(input.update(true, t0 + ms(30)));
    }

    #[test]
    fn debounce_counts_each_new_activation() {
        let t0 = Instant::now();
        let mut input = DebouncedInput::new(ms(20));
        let mut edges = 0;
        for cycle in 0..3u64 {
            let base = t0 + ms(cycle * 200);
            input.update(true, base);
            if input.update(true, base + ms(25)) {
                edges += 1;
            }
            input.update(false, base + ms(100));
            input.update(false, base + ms(125));
        }
        assert_eq!(edges, 3);
    }

    #[test]
    fn virtual_encoder_produces_pulses_at_set_speed() {
        let t0 = Instant::now();
        let mut enc = VirtualEncoder::new();
        assert_eq!(enc.speed_mps(), 5.0);
        enc.set_enabled(true);

        let mut total = enc.tick(t0, 29);
        for i in 1..=100u64 {
            total += enc.tick(t0 + ms(i * 10), 29);
        }
        // 1 s bei 5 m/s und 29 Impulsen/m = 145 Impulse
        assert_eq!(total, 145);
    }

    #[test]
    fn virtual_encoder_is_silent_when_disabled() {
        let t0 = Instant::now();
        let mut enc = VirtualEncoder::new();
        enc.tick(t0, 29);
        assert_eq!(enc.tick(t0 + ms(1000), 29), 0);
    }

    #[test]
    fn virtual_encoder_clamps_speed() {
        let mut enc = VirtualEncoder::new();
        enc.set_speed_mps(12.0);
        assert_eq!(enc.speed_mps(), 5.0);
        enc.set_speed_mps(-1.0);
        assert_eq!(enc.speed_mps(), 0.0);
        enc.set_speed_mps(f64::NAN);
        assert_eq!(enc.speed_mps(), 0.0);
    }

    #[test]
    fn speed_estimator_measures_rope_speed() {
        let t0 = Instant::now();
        let mut speed = SpeedEstimator::new();
        let mut pulses = 0;
        speed.update(t0, pulses, 29);
        for i in 1..=8u64 {
            pulses += 29; // 29 Impulse pro 250 ms = 4 m/s
            speed.update(t0 + ms(i * 250), pulses, 29);
        }
        assert!((speed.speed_mps() - 4.0).abs() < 1e-9);
    }

    #[test]
    fn speed_estimator_drops_to_zero_when_rope_stops() {
        let t0 = Instant::now();
        let mut speed = SpeedEstimator::new();
        speed.update(t0, 0, 29);
        speed.update(t0 + ms(250), 36, 29);
        for i in 2..=6u64 {
            speed.update(t0 + ms(i * 250), 36, 29);
        }
        assert_eq!(speed.speed_mps(), 0.0);
    }

    #[test]
    fn pulse_output_is_on_for_the_set_length() {
        let t0 = Instant::now();
        let mut out = PulseOutput::new();
        assert!(!out.is_on(t0));
        out.trigger(t0, ms(1000));
        assert!(out.is_on(t0));
        assert!(out.is_on(t0 + ms(999)));
        assert!(!out.is_on(t0 + ms(1000)));
        assert!(!out.is_on(t0 + ms(5000)));
    }

    #[test]
    fn pulse_output_retrigger_extends_pulse() {
        let t0 = Instant::now();
        let mut out = PulseOutput::new();
        out.trigger(t0, ms(1000));
        out.trigger(t0 + ms(800), ms(1000));
        assert!(out.is_on(t0 + ms(1500)));
        assert!(!out.is_on(t0 + ms(1800)));
    }

    #[test]
    fn settings_lock_needs_right_password_and_expires() {
        let t0 = Instant::now();
        let mut lock = SettingsLock::default();
        assert!(!lock.is_unlocked(t0));

        assert!(!lock.unlock("1234", "3778", t0));
        assert!(lock.wrong_password());
        assert!(!lock.is_unlocked(t0));

        assert!(lock.unlock("3778", "3778", t0));
        assert!(!lock.wrong_password());
        assert!(lock.is_unlocked(t0 + Duration::from_secs(60)));
        assert!(!lock.is_unlocked(t0 + SettingsLock::UNLOCK_DURATION));

        lock.unlock("3778", "3778", t0);
        lock.lock();
        assert!(!lock.is_unlocked(t0));
    }

    #[test]
    fn rope_meter_counter_counts_from_reset() {
        let mut counter = RopeMeterCounter::default();
        assert_eq!(counter.pulses(0), 0);
        assert_eq!(counter.pulses(290), 290);
        assert!((counter.meters(290, 29) - 10.0).abs() < 1e-9);

        counter.reset(290);
        assert_eq!(counter.pulses(290), 0);
        assert_eq!(counter.pulses(348), 58);
        assert!((counter.meters(348, 29) - 2.0).abs() < 1e-9);
    }

    #[test]
    fn rope_meter_counter_never_negative() {
        let mut counter = RopeMeterCounter::default();
        counter.reset(100);
        assert_eq!(counter.pulses(50), 0);
        assert_eq!(counter.meters(50, 0), 0.0);
    }
}
