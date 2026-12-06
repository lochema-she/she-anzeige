//! Rechnerische Verfolgung der Sessel (SPEC Abschnitt 5), ohne Hardware.
//!
//! Der Tracker zählt die Encoder-Impulse fortlaufend und kennt für jeden aktiven
//! Sessel den Zählerstand bei seiner letzten Ausfahrt aus der Talstation. Daraus
//! folgt seine Umlaufposition `s` und der Abschnitt (Bergfahrt, Bergstation,
//! Talfahrt, Talstation).

use super::chair::{Chair, ChairSection};
use super::config::ChairliftConfig;
use super::position::RopePosition;

/// Anzahl Sessel der Anlage. Nummern 1 bis 113 laufen intern im Kreis.
pub const CHAIR_COUNT: u16 = 113;

/// Toleranz an der Einfahrt Talstation (DI4), bevor eine Abweichung gemeldet wird.
/// Vorschlag aus SPEC 5.3, noch zu bestätigen.
pub const DEVIATION_TOLERANCE_METERS: u64 = 20;

/// Ein Ausgang wurde rechnerisch ausgelöst (SPEC 5.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputTrigger {
    /// 1 = Bergstation (DO1), 2 = Talstation (DO2).
    pub output: u8,
    /// Nummer des markierten Sessels.
    pub chair_id: u16,
}

/// Warnung „Abweichung Sesselposition: Korrigiert“ (SPEC 5.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeviationWarning {
    /// Abweichung in Impulsen, `None` wenn rechnerisch kein Sessel in der Nähe war.
    pub deviation_pulses: Option<u64>,
}

/// Ergebnis einer Einfahrt in die Talstation (DI4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValleyEntry {
    /// Sessel innerhalb der Toleranz gelöscht, eine bestehende Warnung ist weg.
    Deleted { id: u16, deviation_pulses: u64 },
    /// Sessel gelöscht, aber zu weit weg: Warnung gesetzt.
    Corrected { id: u16, deviation_pulses: u64 },
    /// Kein Sessel auf der Talfahrt: Warnung gesetzt.
    NoChairNearby,
    /// Kurz nach dem Start, solange noch Sessel einfahren können, die vor dem
    /// Start ausgefahren sind und deshalb nicht verfolgt werden: ignoriert.
    IgnoredDuringStartup,
}

#[derive(Debug, Clone)]
pub struct ChairTracker {
    config: ChairliftConfig,
    /// Seilposition modulo Seillänge, für die Anzeige.
    rope_position: RopePosition,
    /// Fortlaufender Impulszähler seit dem Start, läuft nie über.
    total_pulses: u64,
    chairs: Vec<Chair>,
    /// Nummer des Sessels, der als nächster aus der Talstation ausfährt.
    next_departure_id: u16,
    /// Markiertaste gedrückt: nächste Ausfahrt wird markiert.
    mark_pending: bool,
    deviation_warning: Option<DeviationWarning>,
    /// Vorlauf Ausgang 1 vor der Einfahrt Bergstation, in Impulsen.
    mountain_lead_pulses: u64,
    /// Vorlauf Ausgang 2 vor der Einfahrt Talstation, in Impulsen.
    valley_lead_pulses: u64,
}

impl ChairTracker {
    pub fn new(config: ChairliftConfig) -> Self {
        let rope_position = RopePosition::new(&config);
        Self {
            config,
            rope_position,
            total_pulses: 0,
            chairs: (1..=CHAIR_COUNT)
                .map(|id| Chair::new(id, rope_position))
                .collect(),
            next_departure_id: 1,
            mark_pending: false,
            deviation_warning: None,
            mountain_lead_pulses: 35 * 29,
            valley_lead_pulses: 35 * 29,
        }
    }

    /// Neues Streckenmodell aus den Einstellungen. Die Sessel behalten ihre
    /// Umlaufposition `s`, nur die Abschnitte verschieben sich.
    pub fn set_config(&mut self, config: ChairliftConfig) {
        self.config = config;
        let mut rope = RopePosition::new(&config);
        rope.set_pulses(self.total_pulses);
        self.rope_position = rope;
    }

    /// Vorlauf der beiden Ausgänge in Impulsen (Ausgang 1 Berg, Ausgang 2 Tal).
    pub fn set_output_leads(&mut self, mountain_lead_pulses: u64, valley_lead_pulses: u64) {
        self.mountain_lead_pulses = mountain_lead_pulses;
        self.valley_lead_pulses = valley_lead_pulses;
    }

    /// Umlaufposition, an der Ausgang 1 auslöst (Vorlauf vor der Bergstation).
    pub fn mountain_trigger_pulses(&self) -> u64 {
        self.config
            .valley_to_mountain_pulses
            .saturating_sub(self.mountain_lead_pulses)
            .max(1)
    }

    /// Umlaufposition, an der Ausgang 2 auslöst (Vorlauf vor der Talstation).
    pub fn valley_trigger_pulses(&self) -> u64 {
        let down_start = self.config.valley_to_mountain_pulses + self.config.dwell_berg_pulses();
        self.config
            .valley_entry_pulses()
            .saturating_sub(self.valley_lead_pulses)
            .max(down_start + 1)
    }

    pub fn config(&self) -> &ChairliftConfig {
        &self.config
    }

    pub fn chairs(&self) -> &[Chair] {
        &self.chairs
    }

    pub fn chair(&self, id: u16) -> Option<&Chair> {
        self.chairs.iter().find(|chair| chair.id == id)
    }

    fn chair_mut(&mut self, id: u16) -> Option<&mut Chair> {
        self.chairs.iter_mut().find(|chair| chair.id == id)
    }

    pub fn rope_position(&self) -> RopePosition {
        self.rope_position
    }

    pub fn total_pulses(&self) -> u64 {
        self.total_pulses
    }

    pub fn mark_pending(&self) -> bool {
        self.mark_pending
    }

    pub fn deviation_warning(&self) -> Option<DeviationWarning> {
        self.deviation_warning
    }

    pub fn next_departure_id(&self) -> u16 {
        self.next_departure_id
    }

    fn tolerance_pulses(&self) -> u64 {
        DEVIATION_TOLERANCE_METERS * self.config.pulses_per_meter
    }

    /// Umlaufposition `s` eines Sessels in Impulsen, `None` wenn inaktiv.
    pub fn traveled(&self, id: u16) -> Option<u64> {
        self.chair(id)?.traveled(self.total_pulses)
    }

    pub fn section(&self, chair: &Chair) -> ChairSection {
        match chair.traveled(self.total_pulses) {
            Some(s) => self.config.section_at(s),
            None => ChairSection::NotActive,
        }
    }

    /// Ein oder mehrere Encoder-Impulse (DI1 oder virtueller Impulsgeber).
    ///
    /// Gibt die Ausgänge zurück, die dabei ausgelöst wurden: Ausgang 1, wenn ein
    /// markierter Sessel den Vorlauf vor der Bergstation erreicht, Ausgang 2 vor
    /// der Talstation (SPEC 5.6, rein rechnerisch).
    pub fn add_pulses(&mut self, pulses: u64) -> Vec<OutputTrigger> {
        let mut triggers = Vec::new();
        if pulses == 0 {
            return triggers;
        }
        let before = self.total_pulses;
        self.total_pulses += pulses;
        self.rope_position.add_pulses(pulses);

        let mountain_trigger = self.mountain_trigger_pulses();
        let valley_trigger = self.valley_trigger_pulses();
        let crossed = |from: u64, to: u64, point: u64| from < point && to >= point;

        // Markierung löschen, sobald ein markierter Sessel in die Bergstation
        // einfährt (SPEC 5.6). In der Talstation erledigt das DI4.
        let mountain = self.config.valley_to_mountain_pulses;
        for chair in self.chairs.iter_mut().filter(|chair| chair.marked) {
            if let (Some(s_before), Some(s_after)) =
                (chair.traveled(before), chair.traveled(self.total_pulses))
            {
                if crossed(s_before, s_after, mountain_trigger) {
                    triggers.push(OutputTrigger {
                        output: 1,
                        chair_id: chair.id,
                    });
                }
                if crossed(s_before, s_after, valley_trigger) {
                    triggers.push(OutputTrigger {
                        output: 2,
                        chair_id: chair.id,
                    });
                }
                if crossed(s_before, s_after, mountain) {
                    chair.marked = false;
                }
            }
        }
        triggers
    }

    /// Ausfahrt Talstation (DI2): der nächste Sessel im Kreis wird aktiviert und
    /// auf Position 0 gesetzt. Steht die Markiertaste aus, wird er markiert.
    pub fn departure(&mut self) -> u16 {
        let id = self.next_departure_id;
        let total = self.total_pulses;
        let rope = self.rope_position;
        let mark = std::mem::take(&mut self.mark_pending);
        if let Some(chair) = self.chair_mut(id) {
            chair.depart(total, rope);
            chair.marked = mark;
        }
        self.next_departure_id = id % CHAIR_COUNT + 1;
        id
    }

    /// Markiertaste (DI3): der nächste ausfahrende Sessel wird markiert.
    pub fn press_mark_key(&mut self) {
        self.mark_pending = true;
    }

    /// Markierung per Mausklick setzen oder entfernen. Nur aktive Sessel.
    pub fn set_marked(&mut self, id: u16, marked: bool) -> bool {
        match self.chair_mut(id) {
            Some(chair) if chair.is_active() => {
                chair.marked = marked;
                true
            }
            _ => false,
        }
    }

    /// Einfahrt Talstation (DI4): der Sessel, der rechnerisch am nächsten bei der
    /// Einfahrt ist, wird gelöscht. Bei Abweichung über der Toleranz oder ohne
    /// Sessel auf der Talfahrt wird die Warnung gesetzt; sie bleibt bis zur
    /// nächsten Einfahrt innerhalb der Toleranz.
    pub fn valley_entry(&mut self) -> ValleyEntry {
        let entry = self.config.valley_entry_pulses();
        let down_start = self.config.valley_to_mountain_pulses + self.config.dwell_berg_pulses();
        let tolerance = self.tolerance_pulses();
        // Bis das Seil einmal ganz herum ist, können noch Sessel einfahren, die
        // schon vor dem Start unterwegs waren und nicht verfolgt werden.
        let starting_up = self.total_pulses <= entry + tolerance;

        let total = self.total_pulses;
        let nearest = self
            .chairs
            .iter()
            .filter_map(|chair| Some((chair.id, chair.traveled(total)?)))
            .filter(|&(_, s)| s >= down_start)
            .map(|(id, s)| (id, s.abs_diff(entry)))
            .min_by_key(|&(_, deviation)| deviation);

        match nearest {
            None if starting_up => ValleyEntry::IgnoredDuringStartup,
            None => {
                self.deviation_warning = Some(DeviationWarning {
                    deviation_pulses: None,
                });
                ValleyEntry::NoChairNearby
            }
            Some((_, deviation)) if deviation > tolerance && starting_up => {
                ValleyEntry::IgnoredDuringStartup
            }
            Some((id, deviation)) => {
                if let Some(chair) = self.chair_mut(id) {
                    chair.deactivate();
                }
                if deviation > tolerance {
                    self.deviation_warning = Some(DeviationWarning {
                        deviation_pulses: Some(deviation),
                    });
                    ValleyEntry::Corrected {
                        id,
                        deviation_pulses: deviation,
                    }
                } else {
                    self.deviation_warning = None;
                    ValleyEntry::Deleted {
                        id,
                        deviation_pulses: deviation,
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PPM: u64 = 29;
    const UP: u64 = 58_000;
    const DWELL: u64 = 2_900;
    const ENTRY: u64 = 118_900; // 58'000 + 2'900 + 58'000

    fn tracker() -> ChairTracker {
        ChairTracker::new(ChairliftConfig::default())
    }

    /// Tracker, der schon länger läuft (Startphase vorbei).
    fn running_tracker() -> ChairTracker {
        let mut t = tracker();
        t.add_pulses(ENTRY + 10_000);
        t
    }

    #[test]
    fn has_113_inactive_chairs() {
        let t = tracker();
        assert_eq!(t.chairs().len(), 113);
        assert!(t.chairs().iter().all(|c| !c.is_active()));
        assert_eq!(t.section(&t.chairs()[0]), ChairSection::NotActive);
    }

    #[test]
    fn departure_activates_next_chair_at_zero() {
        let mut t = tracker();
        t.add_pulses(5_000);

        let id = t.departure();

        assert_eq!(id, 1);
        assert_eq!(t.traveled(1), Some(0));
        t.add_pulses(100);
        assert_eq!(t.traveled(1), Some(100));
        assert_eq!(t.next_departure_id(), 2);
    }

    #[test]
    fn departure_only_moves_departing_chair() {
        let mut t = tracker();
        t.departure();
        t.add_pulses(1_000);
        t.departure();
        t.add_pulses(500);

        assert_eq!(t.traveled(1), Some(1_500));
        assert_eq!(t.traveled(2), Some(500));
    }

    #[test]
    fn chair_numbers_run_in_a_circle() {
        let mut t = tracker();
        for expected in 1..=113 {
            assert_eq!(t.departure(), expected);
            t.add_pulses(1_000);
        }
        assert_eq!(t.departure(), 1);
        assert_eq!(t.traveled(1), Some(0));
    }

    #[test]
    fn chair_passes_through_all_sections() {
        let mut t = tracker();
        t.departure();
        let chair = |t: &ChairTracker| t.section(t.chair(1).unwrap());

        assert_eq!(chair(&t), ChairSection::Up);
        t.add_pulses(UP);
        assert_eq!(chair(&t), ChairSection::MountainStation);
        t.add_pulses(DWELL - 1);
        assert_eq!(chair(&t), ChairSection::MountainStation);
        t.add_pulses(1);
        assert_eq!(chair(&t), ChairSection::Down);
        t.add_pulses(58_000);
        assert_eq!(chair(&t), ChairSection::ValleyStation);
    }

    #[test]
    fn valley_entry_deletes_nearest_chair_without_warning() {
        let mut t = running_tracker();
        t.departure(); // 1
        t.add_pulses(10_000);
        t.departure(); // 2
        t.add_pulses(ENTRY - 10_000 - 100); // Sessel 1 ist 100 Impulse vor der Einfahrt

        let result = t.valley_entry();

        assert_eq!(
            result,
            ValleyEntry::Deleted {
                id: 1,
                deviation_pulses: 100
            }
        );
        assert!(!t.chair(1).unwrap().is_active());
        assert!(t.chair(2).unwrap().is_active());
        assert_eq!(t.deviation_warning(), None);
    }

    #[test]
    fn valley_entry_deletes_chair_that_overran_the_entry() {
        let mut t = running_tracker();
        t.departure();
        t.add_pulses(ENTRY + 300);

        assert_eq!(
            t.valley_entry(),
            ValleyEntry::Deleted {
                id: 1,
                deviation_pulses: 300
            }
        );
    }

    #[test]
    fn valley_entry_ignores_chairs_on_the_way_up() {
        let mut t = running_tracker();
        t.departure();
        t.add_pulses(100);

        assert_eq!(t.valley_entry(), ValleyEntry::NoChairNearby);
        assert!(t.chair(1).unwrap().is_active());
        assert_eq!(
            t.deviation_warning(),
            Some(DeviationWarning {
                deviation_pulses: None
            })
        );
    }

    #[test]
    fn valley_entry_corrects_large_deviation_and_warns_until_next_good_entry() {
        let mut t = running_tracker();
        t.departure(); // 1
        t.add_pulses(2_000);
        t.departure(); // 2
        // Sessel 1 rechnerisch 34,5 m (1000 Impulse) vor der Einfahrt.
        t.add_pulses(ENTRY - 2_000 - 1_000);

        assert_eq!(
            t.valley_entry(),
            ValleyEntry::Corrected {
                id: 1,
                deviation_pulses: 1_000
            }
        );
        assert!(!t.chair(1).unwrap().is_active());
        assert_eq!(
            t.deviation_warning(),
            Some(DeviationWarning {
                deviation_pulses: Some(1_000)
            })
        );

        // Nächste Einfahrt genau an der richtigen Stelle: Warnung verschwindet.
        t.add_pulses(3_000);
        assert_eq!(
            t.valley_entry(),
            ValleyEntry::Deleted {
                id: 2,
                deviation_pulses: 0
            }
        );
        assert_eq!(t.deviation_warning(), None);
    }

    #[test]
    fn tolerance_is_20_meters() {
        let mut t = running_tracker();
        t.departure();
        t.add_pulses(ENTRY - 20 * PPM);
        assert!(matches!(t.valley_entry(), ValleyEntry::Deleted { .. }));

        let mut t = running_tracker();
        t.departure();
        t.add_pulses(ENTRY - 20 * PPM - 1);
        assert!(matches!(t.valley_entry(), ValleyEntry::Corrected { .. }));
    }

    #[test]
    fn valley_entry_during_startup_is_ignored_for_untracked_chairs() {
        let mut t = tracker();
        // Kein verfolgter Sessel: ein Sessel von vor dem Start fährt ein.
        t.add_pulses(1_000);
        assert_eq!(t.valley_entry(), ValleyEntry::IgnoredDuringStartup);
        assert_eq!(t.deviation_warning(), None);

        // Ein verfolgter Sessel ist erst auf der Talfahrt, weit weg: nicht löschen.
        t.departure();
        t.add_pulses(70_000);
        assert_eq!(t.valley_entry(), ValleyEntry::IgnoredDuringStartup);
        assert!(t.chair(1).unwrap().is_active());
    }

    #[test]
    fn valley_entry_during_startup_still_deletes_tracked_chair_in_tolerance() {
        let mut t = tracker();
        t.departure();
        t.add_pulses(ENTRY - 50);
        assert_eq!(
            t.valley_entry(),
            ValleyEntry::Deleted {
                id: 1,
                deviation_pulses: 50
            }
        );
    }

    #[test]
    fn deleted_chair_departs_again_in_its_turn() {
        let mut t = running_tracker();
        for _ in 0..113 {
            t.departure();
            t.add_pulses(1_000);
        }
        // Sessel 1 ist am weitesten, rechnerisch an der Einfahrt
        t.add_pulses(ENTRY - 113_000);
        assert!(matches!(
            t.valley_entry(),
            ValleyEntry::Deleted { id: 1, .. }
        ));
        assert_eq!(t.departure(), 1);
        assert_eq!(t.traveled(1), Some(0));
    }

    #[test]
    fn mark_key_marks_next_departing_chair_only() {
        let mut t = tracker();
        t.departure(); // 1, unmarkiert
        t.press_mark_key();
        assert!(t.mark_pending());
        assert!(!t.chair(1).unwrap().marked);

        t.departure(); // 2, markiert
        assert!(t.chair(2).unwrap().marked);
        assert!(!t.mark_pending());

        t.departure(); // 3, unmarkiert
        assert!(!t.chair(3).unwrap().marked);
    }

    #[test]
    fn several_chairs_can_be_marked() {
        let mut t = tracker();
        t.departure();
        t.departure();
        t.departure();

        assert!(t.set_marked(1, true));
        assert!(t.set_marked(3, true));
        assert!(t.chair(1).unwrap().marked);
        assert!(!t.chair(2).unwrap().marked);
        assert!(t.chair(3).unwrap().marked);

        assert!(t.set_marked(1, false));
        assert!(!t.chair(1).unwrap().marked);
    }

    #[test]
    fn inactive_chairs_cannot_be_marked() {
        let mut t = tracker();
        assert!(!t.set_marked(5, true));
        assert!(!t.set_marked(999, true));
    }

    #[test]
    fn marking_is_removed_when_chair_enters_valley_station() {
        let mut t = running_tracker();
        t.press_mark_key();
        t.departure();
        t.add_pulses(ENTRY);
        t.valley_entry();
        assert!(!t.chair(1).unwrap().marked);
    }

    #[test]
    fn marking_is_removed_when_chair_enters_mountain_station() {
        let mut t = tracker();
        t.press_mark_key();
        t.departure();
        t.add_pulses(UP - 1);
        assert!(t.chair(1).unwrap().marked);
        t.add_pulses(1);
        assert!(!t.chair(1).unwrap().marked);
    }

    #[test]
    fn marking_survives_mountain_station_entry_of_other_chairs() {
        let mut t = tracker();
        t.departure(); // 1
        t.add_pulses(UP + DWELL + 100); // Sessel 1 auf der Talfahrt
        assert!(t.set_marked(1, true));
        t.departure(); // 2
        t.add_pulses(UP); // Sessel 2 fährt in die Bergstation ein
        assert!(t.chair(1).unwrap().marked);
    }

    #[test]
    fn redeparture_resets_marking_and_position() {
        let mut t = tracker();
        t.departure();
        t.set_marked(1, true);
        for _ in 0..112 {
            t.departure();
        }
        t.add_pulses(5_000);
        // Sessel 1 wurde nie gelöscht (DI4 verpasst), fährt trotzdem wieder aus.
        assert_eq!(t.departure(), 1);
        assert_eq!(t.traveled(1), Some(0));
        assert!(!t.chair(1).unwrap().marked);
    }
    const LEAD: u64 = 35 * PPM; // 1015

    #[test]
    fn marked_chair_triggers_output_1_before_mountain_station() {
        let mut t = tracker();
        t.press_mark_key();
        t.departure();

        assert!(t.add_pulses(UP - LEAD - 1).is_empty());
        assert_eq!(
            t.add_pulses(1),
            vec![OutputTrigger {
                output: 1,
                chair_id: 1
            }]
        );
        // Nur einmal, und bis zur Einfahrt bleibt er markiert.
        assert!(t.add_pulses(LEAD - 1).is_empty());
        assert!(t.chair(1).unwrap().marked);
        t.add_pulses(1);
        assert!(!t.chair(1).unwrap().marked);
    }

    #[test]
    fn marked_chair_triggers_output_2_before_valley_station() {
        let mut t = tracker();
        t.departure();
        t.add_pulses(UP + DWELL + 100); // auf der Talfahrt
        assert!(t.set_marked(1, true));

        assert!(
            t.add_pulses(ENTRY - LEAD - (UP + DWELL + 100) - 1)
                .is_empty()
        );
        assert_eq!(
            t.add_pulses(1),
            vec![OutputTrigger {
                output: 2,
                chair_id: 1
            }]
        );
        assert!(t.add_pulses(LEAD + 500).is_empty());
    }

    #[test]
    fn unmarked_chairs_trigger_nothing() {
        let mut t = tracker();
        t.departure();
        assert!(t.add_pulses(ENTRY + 1_000).is_empty());
    }

    #[test]
    fn output_triggers_on_large_pulse_steps() {
        // Der virtuelle Impulsgeber liefert mehrere Impulse auf einmal.
        let mut t = tracker();
        t.press_mark_key();
        t.departure();
        t.add_pulses(UP - LEAD - 3);
        assert_eq!(t.add_pulses(10).len(), 1);
    }

    #[test]
    fn several_marked_chairs_each_trigger() {
        let mut t = tracker();
        t.press_mark_key();
        t.departure(); // 1
        t.add_pulses(500);
        t.press_mark_key();
        t.departure(); // 2
        let mut fired = Vec::new();
        for _ in 0..UP {
            fired.extend(t.add_pulses(1));
        }
        assert_eq!(
            fired,
            vec![
                OutputTrigger {
                    output: 1,
                    chair_id: 1
                },
                OutputTrigger {
                    output: 1,
                    chair_id: 2
                }
            ]
        );
    }

    #[test]
    fn output_leads_are_adjustable() {
        let mut t = tracker();
        t.set_output_leads(0, 20 * PPM);
        assert_eq!(t.mountain_trigger_pulses(), UP);
        assert_eq!(t.valley_trigger_pulses(), ENTRY - 20 * PPM);

        t.press_mark_key();
        t.departure();
        assert!(t.add_pulses(UP - 1).is_empty());
        assert_eq!(t.add_pulses(1).len(), 1);
    }

    #[test]
    fn set_config_keeps_chair_positions() {
        let mut t = tracker();
        t.departure();
        t.add_pulses(1_000);
        let mut config = ChairliftConfig::default();
        config.valley_to_mountain_pulses = 500;
        t.set_config(config);
        assert_eq!(t.traveled(1), Some(1_000));
        assert_eq!(
            t.section(t.chair(1).unwrap()),
            ChairSection::MountainStation
        );
    }
}
