import { describe, expect, it } from "vitest";
import {
  fromForm,
  metersToPulses,
  parseNumber,
  pulsesHint,
  pulsesPerSecondHint,
  toForm,
} from "@/machines/chairlift/chairliftSettingsForm";
import type { ChairliftSettings } from "@/machines/chairlift/chairliftNamespace";

const settings: ChairliftSettings = {
  valley_to_mountain_pulses: 58000,
  mountain_to_valley_pulses: 58000,
  mountain_station_pulses: 1740,
  output_mountain: { lead_pulses: 1015, pulse_ms: 1000 },
  output_valley: { lead_pulses: 1015, pulse_ms: 500 },
  virtual_encoder_speed_mps: 5,
  screen_mark_key: true,
};

describe("parseNumber", () => {
  it("akzeptiert Komma und Punkt", () => {
    expect(parseNumber("12,5")).toBe(12.5);
    expect(parseNumber(" 12.5 ")).toBe(12.5);
    expect(parseNumber("7")).toBe(7);
  });
  it("lehnt Unsinn und negative Werte ab", () => {
    expect(parseNumber("")).toBeNaN();
    expect(parseNumber("abc")).toBeNaN();
    expect(parseNumber("12abc")).toBeNaN();
    expect(parseNumber("-3")).toBeNaN();
  });
});

describe("Meter und Impulse", () => {
  it("Meter × 29", () => {
    expect(metersToPulses("2000", 29)).toBe(58000);
    expect(metersToPulses("35", 29)).toBe(1015);
    expect(metersToPulses("x", 29)).toBeNull();
  });
  it("Hinweise neben den Feldern", () => {
    expect(pulsesHint("2000", 29)).toMatch(/^= 58.000 Impulse$/);
    expect(pulsesHint("", 29)).toBe("= – Impulse");
    expect(pulsesPerSecondHint("5,0", 29)).toBe("= 145 Impulse/s");
  });
});

describe("Formular", () => {
  it("zeigt Meter und Sekunden mit Komma", () => {
    const form = toForm(settings, 29, true);
    expect(form.up_m).toBe("2000,0");
    expect(form.dwell_m).toBe("60,0");
    expect(form.out1_lead_m).toBe("35,0");
    expect(form.out2_pulse_s).toBe("0,5");
    expect(form.speed_mps).toBe("5,0");
    expect(form.test_mode).toBe(true);
    expect(form.screen_mark_key).toBe(true);
  });

  it("hin und zurück ergibt dieselben Einstellungen", () => {
    expect(fromForm(toForm(settings, 29, false), 29)).toEqual(settings);
  });

  it("meldet ungültige Eingaben", () => {
    const form = { ...toForm(settings, 29, false), up_m: "" };
    expect(typeof fromForm(form, 29)).toBe("string");
    const form2 = { ...toForm(settings, 29, false), out1_pulse_s: "x" };
    expect(typeof fromForm(form2, 29)).toBe("string");
  });
});
