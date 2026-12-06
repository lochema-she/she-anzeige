/**
 * Reine Hilfsfunktionen für die Anzeige (ohne React), damit sie sich mit
 * Unit-Tests prüfen lassen. Siehe docs/chairlift-ui/SPEC.md Abschnitte 3 und 5.
 *
 * Umlauf gegen den Uhrzeigersinn: Talstation links, Bergstation rechts.
 * Bergfahrt ist die untere Linie (links → rechts), Talfahrt die obere
 * (rechts → links). `meter` kommt vom Server und ist bereits die Position auf
 * der Meterskala (0 m = Talstation).
 */

import type { ChairSection } from "./chairliftNamespace";

export type ChairInput = {
  id: number;
  section: ChairSection;
  meter: number;
  marked: boolean;
};

export type Lane = "Up" | "Down";

export type DisplayChair = {
  id: number;
  lane: Lane;
  /** Position auf der Meterskala, 0 m = Talstation */
  meter: number;
  /** Horizontale Lage im Streckenbild, 0 = Talstation, 100 = Bergstation */
  leftPercent: number;
  marked: boolean;
};

export type LaneLengths = { upMeters: number; downMeters: number };

export function laneLengths(
  valleyToMountainPulses: number,
  mountainToValleyPulses: number,
  pulsesPerMeter: number,
): LaneLengths {
  const ppm = pulsesPerMeter > 0 ? pulsesPerMeter : 1;
  return {
    upMeters: valleyToMountainPulses / ppm,
    downMeters: mountainToValleyPulses / ppm,
  };
}

const clamp = (value: number, min: number, max: number) =>
  Math.min(Math.max(value, min), max);

/** Lage auf der Linie in Prozent, 0 = Talstation, 100 = Bergstation */
export function leftPercent(meter: number, lengthMeters: number): number {
  if (!(lengthMeters > 0) || !Number.isFinite(meter)) return 0;
  return clamp((meter / lengthMeters) * 100, 0, 100);
}

/**
 * Sessel, die im Streckenbild erscheinen: nur Bergfahrt und Talfahrt. Sessel
 * in den Stationen oder inaktive Sessel sind unsichtbar.
 */
export function visibleChairs(
  chairs: ChairInput[],
  lengths: LaneLengths,
): DisplayChair[] {
  const result: DisplayChair[] = [];
  for (const chair of chairs) {
    if (chair.section !== "Up" && chair.section !== "Down") continue;
    const length =
      chair.section === "Up" ? lengths.upMeters : lengths.downMeters;
    result.push({
      id: chair.id,
      lane: chair.section,
      meter: chair.meter,
      leftPercent: leftPercent(chair.meter, length),
      marked: chair.marked,
    });
  }
  // Markierte zuletzt zeichnen, damit sie über anderen Sesseln liegen.
  result.sort((a, b) => Number(a.marked) - Number(b.marked));
  return result;
}

export function markedCount(chairs: ChairInput[]): number {
  return chairs.filter((chair) => chair.marked).length;
}

export type ScaleTick = {
  meter: number;
  leftPercent: number;
  /** Strichhöhe in px: 50 m kurz, 100 m mittel, 250 m lang */
  height: number;
  label: boolean;
};

/**
 * Meterskala wie in der alten Anzeige: Striche alle 50 m (kurz), 100 m
 * (mittel), Beschriftung alle 250 m. Bei sehr langen Strecken werden die
 * Abstände vergrössert, damit nicht zu viele Striche entstehen.
 */
export function scaleTicks(lengthMeters: number): ScaleTick[] {
  if (!(lengthMeters > 0) || !Number.isFinite(lengthMeters)) return [];
  // Faktor so wählen, dass höchstens ~100 Striche entstehen.
  let factor = 1;
  while (lengthMeters / (50 * factor) > 100) factor *= 2;
  const step = 50 * factor;
  const mid = 100 * factor;
  const label = 250 * factor;
  const ticks: ScaleTick[] = [];
  for (let m = 0; m <= lengthMeters + 1e-6; m += step) {
    const isLabel = m % label === 0;
    ticks.push({
      meter: m,
      leftPercent: leftPercent(m, lengthMeters),
      height: isLabel ? 12 : m % mid === 0 ? 8 : 5,
      label: isLabel,
    });
  }
  return ticks;
}

/** Zahl mit Dezimalkomma */
export function formatDecimal(value: number, digits: number): string {
  return value.toFixed(digits).replace(".", ",");
}

/** Seilgeschwindigkeit mit einer Nachkommastelle, z. B. „5,0“ */
export function formatSpeed(mps: number): string {
  if (!Number.isFinite(mps)) return "–";
  // Kein „-0,0“ bei kleinen negativen Rundungsfehlern
  return formatDecimal(Math.max(0, mps), 1);
}

export type ChairDialog = {
  id: number;
  marked: boolean;
  title: string;
  text: string;
};

/** Text für den Bestätigungsdialog beim Klick auf einen Sessel (SPEC 5.5) */
export function chairDialog(chair: DisplayChair): ChairDialog {
  const lane = chair.lane === "Up" ? "Bergfahrt" : "Talfahrt";
  return {
    id: chair.id,
    marked: chair.marked,
    title: chair.marked ? "Markierung entfernen?" : "Sessel markieren?",
    text: `Sessel auf der ${lane}, bei ${Math.round(chair.meter)} m.`,
  };
}

/** Beschriftung für Screenreader und Tooltip, ohne Sesselnummer */
export function chairLabel(chair: DisplayChair): string {
  const lane = chair.lane === "Up" ? "Bergfahrt" : "Talfahrt";
  return `${chair.marked ? "Markierter Sessel" : "Sessel"} auf ${lane} bei ${Math.round(chair.meter)} m`;
}

export type OutputEvent = {
  seq: number;
  output: number;
  pulse_s: number;
  lead_meters: number | null;
};

/** Hinweis bei einem Ausgangsimpuls, nur im Testmodus angezeigt (SPEC 5.6) */
export function outputHint(event: OutputEvent): string {
  const station = event.output === 1 ? "Bergstation" : "Talstation";
  const pulse = formatDecimal(event.pulse_s, 1);
  if (event.lead_meters === null) {
    return `Ausgang ${event.output}: Impuls ${pulse} s · Test`;
  }
  return `Ausgang ${event.output}: Impuls ${pulse} s · markierter Sessel ${Math.round(event.lead_meters)} m vor der ${station}`;
}
