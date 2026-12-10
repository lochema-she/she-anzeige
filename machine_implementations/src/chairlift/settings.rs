//! Einstellungen der Anlage (SPEC Abschnitt 6): Seillängen, Verweildauer
//! Bergstation, Ausgänge und Geschwindigkeit des virtuellen Impulsgebers.
//!
//! Eingegeben wird in der Oberfläche in Metern, gespeichert werden **Impulse**.
//! Die Datei liegt im Zustandsordner des Dienstes (`$STATE_DIRECTORY`, unter
//! NixOS `/var/lib/qitech`), damit die Werte einen Neustart überleben.
//! Der Testmodus wird bewusst **nicht** gespeichert: nach einem Neustart ist er aus.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::config::ChairliftConfig;

/// Passwort für die Einstellungen. Fest im Programm, Klartext erlaubt (SPEC 6).
pub const SETTINGS_PASSWORD: &str = "3778";

/// Encoder-Auflösung, fest (nicht einstellbar).
pub const PULSES_PER_METER: u64 = 29;

const FILE_NAME: &str = "chairlift-settings.json";

/// Ein Ausgang (DO1 Bergstation, DO2 Talstation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputSettings {
    /// Vorlauf vor der Einfahrt der Station, in Impulsen.
    pub lead_pulses: u64,
    /// Impulslänge in Millisekunden.
    pub pulse_ms: u64,
}

impl Default for OutputSettings {
    fn default() -> Self {
        Self {
            lead_pulses: 35 * PULSES_PER_METER,
            pulse_ms: 1_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChairliftSettings {
    /// Seillänge Bergfahrt (Tal → Berg) in Impulsen.
    pub valley_to_mountain_pulses: u64,
    /// Seillänge Talfahrt (Berg → Tal) in Impulsen.
    pub mountain_to_valley_pulses: u64,
    /// Verweildauer Bergstation in Seilimpulsen.
    pub mountain_station_pulses: u64,
    /// Ausgang 1 (Bergstation).
    pub output_mountain: OutputSettings,
    /// Ausgang 2 (Talstation).
    pub output_valley: OutputSettings,
    /// Geschwindigkeit des virtuellen Impulsgebers in m/s.
    pub virtual_encoder_speed_mps: f64,
    /// Markiertaste auf dem Bildschirm einblenden (Ersatz für DI3, z. B. solange
    /// noch kein Hardwareknopf angeschlossen ist). Wirkt auch ohne Testmodus.
    pub screen_mark_key: bool,
}

impl Default for ChairliftSettings {
    fn default() -> Self {
        Self {
            valley_to_mountain_pulses: 2_000 * PULSES_PER_METER,
            mountain_to_valley_pulses: 2_000 * PULSES_PER_METER,
            mountain_station_pulses: 100 * PULSES_PER_METER,
            output_mountain: OutputSettings::default(),
            output_valley: OutputSettings::default(),
            virtual_encoder_speed_mps: 5.0,
            screen_mark_key: false,
        }
    }
}

impl ChairliftSettings {
    pub const MIN_ROPE_METERS: u64 = 10;
    pub const MAX_ROPE_METERS: u64 = 20_000;
    pub const MAX_DWELL_METERS: u64 = 1_000;
    pub const MIN_PULSE_MS: u64 = 100;
    pub const MAX_PULSE_MS: u64 = 10_000;

    /// Prüft die Werte. Gibt eine deutsche Fehlermeldung zurück, wenn etwas
    /// nicht passt, damit die Oberfläche sie anzeigen kann.
    pub fn validate(&self) -> Result<(), String> {
        let ppm = PULSES_PER_METER;
        let rope = |name: &str, pulses: u64| {
            if pulses < Self::MIN_ROPE_METERS * ppm || pulses > Self::MAX_ROPE_METERS * ppm {
                Err(format!(
                    "{name}: erlaubt sind {} bis {} m",
                    Self::MIN_ROPE_METERS,
                    Self::MAX_ROPE_METERS
                ))
            } else {
                Ok(())
            }
        };
        rope("Seillänge Bergfahrt", self.valley_to_mountain_pulses)?;
        rope("Seillänge Talfahrt", self.mountain_to_valley_pulses)?;
        if self.mountain_station_pulses > Self::MAX_DWELL_METERS * ppm {
            return Err(format!(
                "Verweildauer Bergstation: höchstens {} m",
                Self::MAX_DWELL_METERS
            ));
        }
        let output = |name: &str, out: &OutputSettings, line_pulses: u64| {
            if out.lead_pulses >= line_pulses {
                return Err(format!(
                    "{name}: Vorlauf muss kürzer sein als die Seillänge davor"
                ));
            }
            if out.pulse_ms < Self::MIN_PULSE_MS || out.pulse_ms > Self::MAX_PULSE_MS {
                return Err(format!(
                    "{name}: Impulslänge {:.1} bis {:.1} s",
                    Self::MIN_PULSE_MS as f64 / 1000.0,
                    Self::MAX_PULSE_MS as f64 / 1000.0
                ));
            }
            Ok(())
        };
        output(
            "Ausgang 1 (Bergstation)",
            &self.output_mountain,
            self.valley_to_mountain_pulses,
        )?;
        output(
            "Ausgang 2 (Talstation)",
            &self.output_valley,
            self.mountain_to_valley_pulses,
        )?;
        if !self.virtual_encoder_speed_mps.is_finite()
            || !(0.0..=5.0).contains(&self.virtual_encoder_speed_mps)
        {
            return Err("Virtueller Impulsgeber: 0 bis 5 m/s".into());
        }
        Ok(())
    }

    /// Streckenmodell für den Tracker.
    pub fn to_config(&self) -> ChairliftConfig {
        ChairliftConfig {
            valley_to_mountain_pulses: self.valley_to_mountain_pulses,
            mountain_to_valley_pulses: self.mountain_to_valley_pulses,
            mountain_station_pulses: self.mountain_station_pulses,
            valley_station_pulses: ChairliftConfig::default().valley_station_pulses,
            pulses_per_meter: PULSES_PER_METER,
        }
    }

    /// Ort der Einstellungsdatei: `$STATE_DIRECTORY/chairlift-settings.json`.
    /// Ohne `STATE_DIRECTORY` (z. B. beim Entwickeln unter Windows) im
    /// Arbeitsverzeichnis.
    pub fn default_path() -> PathBuf {
        let dir = std::env::var_os("STATE_DIRECTORY")
            .and_then(|dirs| {
                // systemd kann mehrere Ordner mit ':' getrennt übergeben.
                dirs.to_str()
                    .and_then(|s| s.split(':').next())
                    .map(PathBuf::from)
            })
            .unwrap_or_else(|| PathBuf::from("."));
        dir.join(FILE_NAME)
    }

    /// Lädt die Einstellungen. Fehlt die Datei oder ist sie ungültig, gelten
    /// die Vorgabewerte.
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str::<Self>(&text) {
                Ok(settings) if settings.validate().is_ok() => settings,
                Ok(settings) => {
                    tracing::warn!(
                        "Chairlift: Einstellungen in {} ungültig ({}), nehme Vorgabewerte",
                        path.display(),
                        settings.validate().unwrap_err()
                    );
                    Self::default()
                }
                Err(e) => {
                    tracing::warn!(
                        "Chairlift: Einstellungen in {} nicht lesbar ({e}), nehme Vorgabewerte",
                        path.display()
                    );
                    Self::default()
                }
            },
            Err(_) => {
                tracing::info!(
                    "Chairlift: keine Einstellungen in {}, nehme Vorgabewerte",
                    path.display()
                );
                Self::default()
            }
        }
    }

    /// Speichert die Einstellungen (erst in eine temporäre Datei, dann
    /// umbenennen, damit bei Stromausfall keine halbe Datei liegen bleibt).
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_in_pulses() {
        let s = ChairliftSettings::default();
        assert!(s.validate().is_ok());
        assert_eq!(s.valley_to_mountain_pulses, 58_000);
        assert_eq!(s.output_mountain.lead_pulses, 1_015); // 35 m × 29
        assert_eq!(s.output_valley.pulse_ms, 1_000);
    }

    #[test]
    fn validate_rejects_bad_values() {
        let mut s = ChairliftSettings::default();
        s.output_mountain.lead_pulses = s.valley_to_mountain_pulses;
        assert!(s.validate().is_err());

        let mut s = ChairliftSettings::default();
        s.output_valley.pulse_ms = 50;
        assert!(s.validate().is_err());

        let mut s = ChairliftSettings::default();
        s.valley_to_mountain_pulses = 0;
        assert!(s.validate().is_err());

        let mut s = ChairliftSettings::default();
        s.virtual_encoder_speed_mps = 7.0;
        assert!(s.validate().is_err());
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("chairlift-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(FILE_NAME);

        let mut s = ChairliftSettings::default();
        s.mountain_station_pulses = 1_234;
        s.output_valley.lead_pulses = 580;
        s.screen_mark_key = true;
        s.save(&path).unwrap();

        assert_eq!(ChairliftSettings::load(&path), s);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn load_falls_back_to_defaults() {
        let path = std::env::temp_dir().join("chairlift-does-not-exist.json");
        assert_eq!(ChairliftSettings::load(&path), ChairliftSettings::default());
    }

    #[test]
    fn missing_fields_take_defaults() {
        let s: ChairliftSettings =
            serde_json::from_str(r#"{"mountain_station_pulses": 290}"#).unwrap();
        assert_eq!(s.mountain_station_pulses, 290);
        assert_eq!(s.output_mountain, OutputSettings::default());
        // Ältere Dateien ohne den Schalter: Markiertaste am Bildschirm aus.
        assert!(!s.screen_mark_key);
    }
}
