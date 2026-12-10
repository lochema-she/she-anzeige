/**
 * Umrechnung zwischen Eingabefeldern (Meter, Sekunden, Dezimalkomma) und den
 * Einstellungen des Servers (Impulse, Millisekunden). SPEC Abschnitt 6.
 */

import type { ChairliftSettings } from "./chairliftNamespace";
import { formatDecimal } from "./chairliftLayout";

export type SettingsForm = {
  up_m: string;
  down_m: string;
  dwell_m: string;
  out1_lead_m: string;
  out1_pulse_s: string;
  out2_lead_m: string;
  out2_pulse_s: string;
  speed_mps: string;
  test_mode: boolean;
  screen_mark_key: boolean;
};

export function toForm(
  s: ChairliftSettings,
  ppm: number,
  testMode: boolean,
): SettingsForm {
  return {
    up_m: formatDecimal(s.valley_to_mountain_pulses / ppm, 1),
    down_m: formatDecimal(s.mountain_to_valley_pulses / ppm, 1),
    dwell_m: formatDecimal(s.mountain_station_pulses / ppm, 1),
    out1_lead_m: formatDecimal(s.output_mountain.lead_pulses / ppm, 1),
    out1_pulse_s: formatDecimal(s.output_mountain.pulse_ms / 1000, 1),
    out2_lead_m: formatDecimal(s.output_valley.lead_pulses / ppm, 1),
    out2_pulse_s: formatDecimal(s.output_valley.pulse_ms / 1000, 1),
    speed_mps: formatDecimal(s.virtual_encoder_speed_mps, 1),
    test_mode: testMode,
    screen_mark_key: s.screen_mark_key,
  };
}

/** Zahl aus einem Feld, Komma oder Punkt als Dezimaltrenner; sonst NaN */
export function parseNumber(text: string): number {
  const t = text.replace(",", ".").trim();
  if (!/^\d+(\.\d*)?$|^\.\d+$/.test(t)) return NaN;
  return parseFloat(t);
}

/** Meter in Impulse, `null` wenn keine gültige Zahl */
export function metersToPulses(text: string, ppm: number): number | null {
  const m = parseNumber(text);
  return isNaN(m) ? null : Math.round(m * ppm);
}

export function fromForm(
  f: SettingsForm,
  ppm: number,
): ChairliftSettings | string {
  const values = {
    up: metersToPulses(f.up_m, ppm),
    down: metersToPulses(f.down_m, ppm),
    dwell: metersToPulses(f.dwell_m, ppm),
    lead1: metersToPulses(f.out1_lead_m, ppm),
    lead2: metersToPulses(f.out2_lead_m, ppm),
  };
  const pulse1 = parseNumber(f.out1_pulse_s);
  const pulse2 = parseNumber(f.out2_pulse_s);
  const speed = parseNumber(f.speed_mps);
  if (Object.values(values).some((v) => v === null)) {
    return "Bitte bei allen Metern eine Zahl eingeben.";
  }
  if ([pulse1, pulse2, speed].some((v) => isNaN(v))) {
    return "Bitte bei Impulslänge und Geschwindigkeit eine Zahl eingeben.";
  }
  return {
    valley_to_mountain_pulses: values.up!,
    mountain_to_valley_pulses: values.down!,
    mountain_station_pulses: values.dwell!,
    output_mountain: {
      lead_pulses: values.lead1!,
      pulse_ms: Math.round(pulse1 * 1000),
    },
    output_valley: {
      lead_pulses: values.lead2!,
      pulse_ms: Math.round(pulse2 * 1000),
    },
    virtual_encoder_speed_mps: speed,
    screen_mark_key: f.screen_mark_key,
  };
}

/** Anzeige neben einem Meter-Feld, z. B. „= 58’000 Impulse“ */
export function pulsesHint(text: string, ppm: number): string {
  const p = metersToPulses(text, ppm);
  return p === null ? "= – Impulse" : `= ${p.toLocaleString("de-CH")} Impulse`;
}

/** Anzeige neben der Geschwindigkeit, z. B. „= 145 Impulse/s“ */
export function pulsesPerSecondHint(text: string, ppm: number): string {
  const v = parseNumber(text);
  return isNaN(v) ? "= – Impulse/s" : `= ${Math.round(v * ppm)} Impulse/s`;
}
