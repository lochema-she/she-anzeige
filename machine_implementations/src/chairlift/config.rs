#[derive(Debug, Clone, Copy)]
pub struct ChairliftConfig {
    pub valley_to_mountain_pulses: u64,
    pub mountain_to_valley_pulses: u64,
    /// Verweildauer in der Bergstation in Seilimpulsen: so lange ist ein Sessel
    /// nach dem Ende der Bergfahrt unsichtbar, bevor er auf der Talfahrt erscheint.
    pub mountain_station_pulses: u64,
    /// Nur noch für die alte Zonen-Einteilung (`zone_at`). Die Talstation hat
    /// keine Verweildauer, sie läuft über DI4 (Einfahrt) und DI2 (Ausfahrt).
    pub valley_station_pulses: u64,
    /// Encoder resolution: pulses generated per meter of rope travel.
    /// Needs to be calibrated to the real installation.
    pub pulses_per_meter: u64,
}

impl ChairliftConfig {
    pub fn total_rope_pulses(&self) -> u64 {
        self.valley_to_mountain_pulses + self.mountain_to_valley_pulses
    }

    pub fn dwell_berg_pulses(&self) -> u64 {
        self.mountain_station_pulses
    }

    /// Umlaufposition, an der ein Sessel rechnerisch die Einfahrt der Talstation
    /// (DI4) erreicht: Bergfahrt + Verweildauer Bergstation + Talfahrt.
    pub fn valley_entry_pulses(&self) -> u64 {
        self.valley_to_mountain_pulses + self.dwell_berg_pulses() + self.mountain_to_valley_pulses
    }

    /// Abschnitt für die Umlaufposition `s` eines aktiven Sessels (SPEC 5.1).
    pub fn section_at(&self, s: u64) -> super::chair::ChairSection {
        use super::chair::ChairSection;

        let up = self.valley_to_mountain_pulses;
        let down_start = up + self.dwell_berg_pulses();
        if s < up {
            ChairSection::Up
        } else if s < down_start {
            ChairSection::MountainStation
        } else if s < self.valley_entry_pulses() {
            ChairSection::Down
        } else {
            ChairSection::ValleyStation
        }
    }

    /// Position auf der Meterskala (0 m = Talstation) für die Umlaufposition `s`.
    /// Bergfahrt: `m = s`, Talfahrt: `m = L_down − (s − L_up − D_berg)`.
    /// In der Bergstation steht er am oberen Ende der Skala, in der Talstation bei 0.
    pub fn scale_meters(&self, s: u64) -> f64 {
        use super::chair::ChairSection;

        let ppm = self.pulses_per_meter.max(1) as f64;
        let up = self.valley_to_mountain_pulses;
        let pulses = match self.section_at(s) {
            ChairSection::Up => s,
            ChairSection::MountainStation => up,
            ChairSection::Down => {
                self.mountain_to_valley_pulses - (s - up - self.dwell_berg_pulses())
            }
            ChairSection::ValleyStation | ChairSection::NotActive => 0,
        };
        pulses as f64 / ppm
    }

    /// Classifies an absolute rope-pulse position into the zone a chair at that
    /// position currently occupies.
    ///
    /// Station zones are centered on the segment boundaries (0 / total for the
    /// valley station, `valley_to_mountain_pulses` for the mountain station)
    /// since a chair passes continuously through a station as it goes around the
    /// bullwheel, rather than the station adding extra length to the loop.
    pub fn zone_at(&self, pulses: u64) -> super::chair::ChairState {
        use super::chair::ChairState;

        let total = self.total_rope_pulses();
        if total == 0 {
            return ChairState::OnRope;
        }
        let p = pulses % total;

        let valley_half = self.valley_station_pulses / 2;
        if p < valley_half || p >= total - valley_half {
            return ChairState::ValleyStation;
        }

        let mountain_half = self.mountain_station_pulses / 2;
        let mountain_center = self.valley_to_mountain_pulses % total;
        let lower = mountain_center.saturating_sub(mountain_half);
        let upper = (mountain_center + mountain_half).min(total);
        if p >= lower && p < upper {
            return ChairState::MountainStation;
        }

        ChairState::OnRope
    }
}

impl Default for ChairliftConfig {
    fn default() -> Self {
        Self {
            valley_to_mountain_pulses: 58_000,
            mountain_to_valley_pulses: 58_000,
            mountain_station_pulses: 2_900,
            valley_station_pulses: 2_900,
            pulses_per_meter: 29,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::chair::ChairState;
    use super::*;

    #[test]
    fn zone_at_classifies_valley_station_around_wrap_point() {
        let config = ChairliftConfig::default();

        assert_eq!(config.zone_at(0), ChairState::ValleyStation);
        assert_eq!(config.zone_at(1_449), ChairState::ValleyStation);
        assert_eq!(
            config.zone_at(config.total_rope_pulses() - 1),
            ChairState::ValleyStation
        );
    }

    #[test]
    fn zone_at_classifies_mountain_station_around_segment_boundary() {
        let config = ChairliftConfig::default();

        assert_eq!(
            config.zone_at(config.valley_to_mountain_pulses),
            ChairState::MountainStation
        );
        assert_eq!(
            config.zone_at(config.valley_to_mountain_pulses - 1_000),
            ChairState::MountainStation
        );
        assert_eq!(
            config.zone_at(config.valley_to_mountain_pulses + 1_000),
            ChairState::MountainStation
        );
    }

    #[test]
    fn zone_at_classifies_open_rope_between_stations() {
        let config = ChairliftConfig::default();

        assert_eq!(config.zone_at(1_450), ChairState::OnRope);
        assert_eq!(config.zone_at(30_000), ChairState::OnRope);
        assert_eq!(
            config.zone_at(config.total_rope_pulses() - 30_000),
            ChairState::OnRope
        );
    }

    #[test]
    fn section_at_follows_loop_model() {
        use super::super::chair::ChairSection;
        let config = ChairliftConfig::default(); // 58'000 / 2'900 / 58'000

        assert_eq!(config.section_at(0), ChairSection::Up);
        assert_eq!(config.section_at(57_999), ChairSection::Up);
        assert_eq!(config.section_at(58_000), ChairSection::MountainStation);
        assert_eq!(config.section_at(60_899), ChairSection::MountainStation);
        assert_eq!(config.section_at(60_900), ChairSection::Down);
        assert_eq!(config.section_at(118_899), ChairSection::Down);
        assert_eq!(config.section_at(118_900), ChairSection::ValleyStation);
        assert_eq!(config.valley_entry_pulses(), 118_900);
    }

    #[test]
    fn scale_meters_counts_from_valley_station_on_both_lines() {
        let config = ChairliftConfig::default();

        assert_eq!(config.scale_meters(0), 0.0);
        assert_eq!(config.scale_meters(29 * 734), 734.0);
        // Direkt nach der Bergstation oben bei 2000 m, dann Richtung 0 m.
        assert_eq!(config.scale_meters(60_900), 2000.0);
        assert_eq!(config.scale_meters(60_900 + 29 * 500), 1500.0);
        assert_eq!(config.scale_meters(58_500), 2000.0);
    }

    #[test]
    fn zone_at_wraps_positions_beyond_total_length() {
        let config = ChairliftConfig::default();

        assert_eq!(
            config.zone_at(config.total_rope_pulses()),
            config.zone_at(0)
        );
    }
}
