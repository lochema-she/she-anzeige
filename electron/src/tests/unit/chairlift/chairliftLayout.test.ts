import { describe, expect, it } from "vitest";
import {
  chairDialog,
  chairLabel,
  formatSpeed,
  laneLengths,
  leftPercent,
  markedCount,
  outputHint,
  scaleTicks,
  visibleChairs,
} from "@/machines/chairlift/chairliftLayout";

const lengths = laneLengths(58000, 58000, 29); // 2000 m pro Seite

describe("laneLengths", () => {
  it("rechnet Impulse in Meter um", () => {
    expect(laneLengths(58000, 29000, 29)).toEqual({
      upMeters: 2000,
      downMeters: 1000,
    });
  });
  it("teilt nicht durch null", () => {
    expect(laneLengths(100, 100, 0).upMeters).toBe(100);
  });
});

describe("leftPercent", () => {
  it("0 m ist links (Talstation), Seillänge rechts (Bergstation)", () => {
    expect(leftPercent(0, 2000)).toBe(0);
    expect(leftPercent(1000, 2000)).toBe(50);
    expect(leftPercent(2000, 2000)).toBe(100);
  });
  it("begrenzt auf 0 bis 100", () => {
    expect(leftPercent(-5, 2000)).toBe(0);
    expect(leftPercent(2500, 2000)).toBe(100);
    expect(leftPercent(10, 0)).toBe(0);
  });
});

describe("visibleChairs", () => {
  const chairs = [
    { id: 1, section: "Up" as const, meter: 500, marked: false },
    { id: 2, section: "Down" as const, meter: 1500, marked: true },
    { id: 3, section: "MountainStation" as const, meter: 2000, marked: false },
    { id: 4, section: "ValleyStation" as const, meter: 0, marked: false },
    { id: 5, section: "NotActive" as const, meter: 0, marked: false },
    { id: 6, section: "Up" as const, meter: 1000, marked: false },
  ];

  it("zeigt nur Sessel auf Bergfahrt und Talfahrt", () => {
    const ids = visibleChairs(chairs, lengths).map((c) => c.id);
    expect(ids.sort()).toEqual([1, 2, 6]);
  });

  it("Bergfahrt unten, Talfahrt oben, Lage nach Meterskala", () => {
    const visible = visibleChairs(chairs, lengths);
    const up = visible.find((c) => c.id === 1)!;
    const down = visible.find((c) => c.id === 2)!;
    expect(up.lane).toBe("Up");
    expect(up.leftPercent).toBe(25);
    expect(down.lane).toBe("Down");
    expect(down.leftPercent).toBe(75);
  });

  it("verwendet für die Talfahrt die eigene Seillänge", () => {
    const visible = visibleChairs(chairs, laneLengths(58000, 29000, 29));
    expect(visible.find((c) => c.id === 2)!.leftPercent).toBe(100);
  });

  it("zeichnet markierte Sessel zuletzt", () => {
    const visible = visibleChairs(chairs, lengths);
    expect(visible[visible.length - 1].id).toBe(2);
  });

  it("zählt Markierungen", () => {
    expect(markedCount(chairs)).toBe(1);
  });
});

describe("scaleTicks", () => {
  it("Striche alle 50 m, Beschriftung alle 250 m", () => {
    const ticks = scaleTicks(2000);
    expect(ticks).toHaveLength(41);
    expect(ticks.filter((t) => t.label).map((t) => t.meter)).toEqual([
      0, 250, 500, 750, 1000, 1250, 1500, 1750, 2000,
    ]);
    expect(ticks.find((t) => t.meter === 50)!.height).toBe(5);
    expect(ticks.find((t) => t.meter === 100)!.height).toBe(8);
    expect(ticks.find((t) => t.meter === 250)!.height).toBe(12);
    expect(ticks[ticks.length - 1].leftPercent).toBe(100);
  });

  it("leer ohne Seillänge", () => {
    expect(scaleTicks(0)).toEqual([]);
    expect(scaleTicks(NaN)).toEqual([]);
  });

  it("begrenzt die Anzahl bei sehr langen Strecken", () => {
    const ticks = scaleTicks(20000);
    expect(ticks.length).toBeLessThanOrEqual(101);
    expect(ticks[0].label).toBe(true);
  });
});

describe("Texte", () => {
  it("Geschwindigkeit mit einer Nachkommastelle und Komma", () => {
    expect(formatSpeed(5)).toBe("5,0");
    expect(formatSpeed(4.96)).toBe("5,0");
    expect(formatSpeed(-0.01)).toBe("0,0");
  });

  it("Dialog zum Markieren und Entfernen", () => {
    const [up] = visibleChairs(
      [{ id: 7, section: "Up", meter: 734.4, marked: false }],
      lengths,
    );
    expect(chairDialog(up)).toEqual({
      id: 7,
      marked: false,
      title: "Sessel markieren?",
      text: "Sessel auf der Bergfahrt, bei 734 m.",
    });
    const [down] = visibleChairs(
      [{ id: 8, section: "Down", meter: 120, marked: true }],
      lengths,
    );
    expect(chairDialog(down).title).toBe("Markierung entfernen?");
    expect(chairDialog(down).text).toBe("Sessel auf der Talfahrt, bei 120 m.");
  });

  it("Beschriftung ohne Sesselnummer", () => {
    const [chair] = visibleChairs(
      [{ id: 42, section: "Up", meter: 10, marked: false }],
      lengths,
    );
    expect(chairLabel(chair)).not.toContain("42");
  });

  it("Hinweis bei Ausgangsimpuls", () => {
    expect(outputHint({ seq: 1, output: 1, pulse_s: 1, lead_meters: 35 })).toBe(
      "Ausgang 1: Impuls 1,0 s · markierter Sessel 35 m vor der Bergstation",
    );
    expect(
      outputHint({ seq: 2, output: 2, pulse_s: 0.5, lead_meters: 34.6 }),
    ).toBe(
      "Ausgang 2: Impuls 0,5 s · markierter Sessel 35 m vor der Talstation",
    );
    expect(
      outputHint({ seq: 3, output: 2, pulse_s: 1, lead_meters: null }),
    ).toBe("Ausgang 2: Impuls 1,0 s · Test");
  });
});
