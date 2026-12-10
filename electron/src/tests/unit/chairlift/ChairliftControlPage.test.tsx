import React from "react";
import { describe, expect, it, vi, beforeEach } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";

const setMarked = vi.fn();
const setVirtualEncoder = vi.fn();
const pressMarkKey = vi.fn();
const resetRopeMeterCounter = vi.fn();
let mockState: any;

vi.mock("@/machines/chairlift/useChairlift", () => ({
  useChairlift: () => ({
    state: mockState,
    isLoading: false,
    isMutating: false,
    departure: vi.fn(),
    pressMarkKey,
    resetRopeMeterCounter,
    setMarked,
    setVirtualEncoder,
    testOutput: vi.fn(),
  }),
}));
vi.mock("@/routes/routes", () => ({
  chairlift1SerialRoute: { useParams: () => ({ serial: "1" }) },
}));
vi.mock("@tanstack/react-router", () => ({
  Link: ({ children, className }: any) => (
    <a className={className}>{children}</a>
  ),
}));

import { ChairliftControlPage } from "@/machines/chairlift/ChairliftControlPage";

function makeState(overrides: any = {}) {
  return {
    valley_to_mountain_pulses: 58000,
    mountain_to_valley_pulses: 58000,
    pulses_per_meter: 29,
    speed_mps: 4.98,
    rope_meter_counter: { pulses: 36250, meters: 1250 },
    settings: { screen_mark_key: false },
    mark_pending: false,
    deviation_warning: null,
    test_mode: false,
    last_output_event: null,
    virtual_encoder: { enabled: false, speed_mps: 5 },
    inputs: {
      di1: false,
      di2: false,
      di3: false,
      di4: false,
      raw: Array(8).fill(false),
    },
    outputs: { do1: false, do2: false },
    chairs: [
      { id: 1, section: "Up", meter: 734.4, marked: false },
      { id: 2, section: "Down", meter: 1200, marked: true },
      { id: 3, section: "MountainStation", meter: 2000, marked: false },
      { id: 4, section: "NotActive", meter: 0, marked: false },
    ],
    ...overrides,
  };
}

describe("ChairliftControlPage", () => {
  beforeEach(() => {
    setMarked.mockClear();
    setVirtualEncoder.mockClear();
    pressMarkKey.mockClear();
    resetRopeMeterCounter.mockClear();
  });

  it("zeigt Geschwindigkeit und nur sichtbare Sessel, ohne Testknöpfe", () => {
    mockState = makeState();
    render(<ChairliftControlPage />);
    expect(screen.getByText("5,0")).toBeTruthy();
    expect(screen.getAllByRole("button", { name: /Sessel auf/ })).toHaveLength(
      2,
    );
    expect(screen.getByText("Markiert (1)")).toBeTruthy();
    expect(screen.queryByText("Abfahrt auslösen")).toBeNull();
    expect(screen.queryByText("Markiertaste")).toBeNull();
    expect(screen.queryByText("Seilmeterzähler")).toBeNull();
    expect(screen.queryByText("Testmodus")).toBeNull();
    expect(
      screen.queryByText("Abweichung Sesselposition: Korrigiert"),
    ).toBeNull();
  });

  it("zeigt Warnung und Hinweis Markiertaste in der Talstation", () => {
    mockState = makeState({
      deviation_warning: { meters: 30 },
      mark_pending: true,
    });
    render(<ChairliftControlPage />);
    expect(
      screen.getByText("Abweichung Sesselposition: Korrigiert"),
    ).toBeTruthy();
    expect(screen.getByText("Nächste Ausfahrt wird markiert")).toBeTruthy();
  });

  it("markiert einen Sessel erst nach Bestätigung", () => {
    mockState = makeState();
    render(<ChairliftControlPage />);
    fireEvent.click(
      screen.getByRole("button", { name: "Sessel auf Bergfahrt bei 734 m" }),
    );
    expect(screen.getByText("Sessel markieren?")).toBeTruthy();
    expect(
      screen.getByText("Sessel auf der Bergfahrt, bei 734 m."),
    ).toBeTruthy();
    fireEvent.click(screen.getByText("Nein"));
    expect(setMarked).not.toHaveBeenCalled();

    fireEvent.click(
      screen.getByRole("button", {
        name: "Markierter Sessel auf Talfahrt bei 1200 m",
      }),
    );
    expect(screen.getByText("Markierung entfernen?")).toBeTruthy();
    fireEvent.click(screen.getByText("Ja"));
    expect(setMarked).toHaveBeenCalledWith(2, false);
  });

  it("zeigt im Testmodus Testknöpfe und schaltet den Impulsgeber", () => {
    mockState = makeState({
      test_mode: true,
      virtual_encoder: { enabled: true, speed_mps: 5 },
    });
    render(<ChairliftControlPage />);
    expect(screen.getByText("Testmodus")).toBeTruthy();
    expect(screen.getByText("· virtuell")).toBeTruthy();
    expect(screen.getByText("Abfahrt auslösen")).toBeTruthy();
    expect(screen.getByText("Markiertaste")).toBeTruthy();
    fireEvent.click(screen.getByText("Impulsgeber: Ein"));
    expect(setVirtualEncoder).toHaveBeenCalledWith(false);
  });

  it("zeigt die Markiertaste am Bildschirm auch ohne Testmodus", () => {
    mockState = makeState({ settings: { screen_mark_key: true } });
    render(<ChairliftControlPage />);
    expect(screen.queryByText("Abfahrt auslösen")).toBeNull();
    fireEvent.click(screen.getByText("Markiertaste"));
    expect(pressMarkKey).toHaveBeenCalledTimes(1);
  });

  it("zeigt im Testmodus den Seilmeterzähler und setzt ihn zurück", () => {
    mockState = makeState({ test_mode: true });
    render(<ChairliftControlPage />);
    expect(screen.getByText("Seilmeterzähler")).toBeTruthy();
    expect(screen.getByText("1250,0")).toBeTruthy();
    fireEvent.click(screen.getByText("Zurücksetzen"));
    expect(resetRopeMeterCounter).toHaveBeenCalledTimes(1);
  });
});
