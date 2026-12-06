import { Page } from "@/components/Page";
import { ControlCard } from "@/control/ControlCard";
import { TouchButton } from "@/components/touch/TouchButton";
import React, { useEffect, useState } from "react";
import { useChairlift } from "./useChairlift";
import { ChairliftLoop } from "./ChairliftLoop";

/**
 * Übergangsseite für Schritt 1 (Server-Logik): zeigt den Zustand des Servers
 * und bietet die Testknöpfe. Die neue Oberfläche nach dem Mockup kommt in
 * Schritt 3, Testmodus und Passwort in Schritt 2.
 */
export function ChairliftControlPage() {
  const {
    state,
    isLoading,
    isMutating,
    departure,
    pressMarkKey,
    setVirtualEncoder,
    setVirtualEncoderSpeed,
  } = useChairlift();

  const chairs = state?.chairs ?? [];
  const visibleCount = chairs.filter(
    (c) => c.section === "Up" || c.section === "Down",
  ).length;
  const count = (section: string) =>
    chairs.filter((c) => c.section === section).length;
  const markedCount = chairs.filter((c) => c.marked).length;

  const [speedInput, setSpeedInput] = useState("5.0");
  const serverSpeed = state?.virtual_encoder.speed_mps;
  useEffect(() => {
    if (serverSpeed !== undefined) setSpeedInput(serverSpeed.toFixed(1));
  }, [serverSpeed]);

  const applySpeed = () => {
    const value = parseFloat(speedInput.replace(",", "."));
    if (!isNaN(value)) setVirtualEncoderSpeed(value);
  };

  return (
    <Page>
      <ControlCard title="Seilposition" className="min-h-[280px]">
        {state ? (
          <ChairliftLoop
            chairs={chairs}
            layout={{
              valleyToMountainPulses: state.valley_to_mountain_pulses,
              mountainToValleyPulses: state.mountain_to_valley_pulses,
              mountainStationPulses: state.mountain_station_pulses,
              valleyStationPulses: state.valley_station_pulses,
              pulsesPerMeter: state.pulses_per_meter,
            }}
          />
        ) : (
          <div className="text-muted-foreground flex h-full min-h-[200px] items-center justify-center italic">
            {isLoading ? "Warte auf Daten..." : "Keine Daten empfangen"}
          </div>
        )}
      </ControlCard>

      {state?.deviation_warning && (
        <div className="rounded-lg border border-orange-500 bg-orange-500/10 p-3 text-lg font-semibold text-orange-600">
          Abweichung Sesselposition: Korrigiert
          <span className="ml-2 text-sm font-normal">
            {state.deviation_warning.meters === null
              ? "(kein Sessel in der Nähe)"
              : `(${state.deviation_warning.meters.toFixed(1)} m)`}
          </span>
        </div>
      )}
      {state?.mark_pending && (
        <div className="rounded-lg border border-orange-500 bg-orange-500/10 p-3 text-lg text-orange-600">
          Nächste Ausfahrt wird markiert
        </div>
      )}

      <div className="flex flex-wrap gap-6">
        <ControlCard title="Seilstatus">
          <div className="flex flex-col gap-1 text-lg">
            <Row
              label="Geschwindigkeit"
              value={
                state
                  ? `${state.speed_mps.toFixed(1)} m/s${state.virtual_encoder.enabled ? " · virtuell" : ""}`
                  : "–"
              }
            />
            <Row
              label="Seilposition"
              value={state ? `${state.rope_position_meters.toFixed(1)} m` : "–"}
            />
            <Row label="Sichtbare Sessel" value={visibleCount} />
            <Row
              label="Bergfahrt / Talfahrt"
              value={`${count("Up")} / ${count("Down")}`}
            />
            <Row
              label="In Bergstation (rechnerisch)"
              value={count("MountainStation")}
            />
            <Row
              label="Überfällig an Einfahrt Tal"
              value={count("ValleyStation")}
            />
            <Row label="In Talstation" value={count("NotActive")} />
            <Row label="Markiert" value={markedCount} />
          </div>
        </ControlCard>

        <ControlCard title="Eingänge">
          <div className="flex flex-col gap-1 text-lg">
            <Input label="KL1 / DI1 Encoder" on={state?.inputs.di1} />
            <Input label="KL2 / DI2 Ausfahrt Tal" on={state?.inputs.di2} />
            <Input label="KL3 / DI3 Markiertaste" on={state?.inputs.di3} />
            <Input label="KL4 / DI4 Einfahrt Tal" on={state?.inputs.di4} />
            <div className="text-muted-foreground mt-2 text-sm">
              Rohwerte Index 0 bis 7 (Inbetriebnahme)
            </div>
            <div className="flex gap-2">
              {(state?.inputs.raw ?? Array(8).fill(false)).map((on, i) => (
                <div key={i} className="flex flex-col items-center text-xs">
                  <span
                    className="inline-block size-3 rounded-full"
                    style={{ backgroundColor: on ? "#16a34a" : "#9ca3af" }}
                  />
                  {i}
                </div>
              ))}
            </div>
          </div>
        </ControlCard>

        <ControlCard title="Test">
          <div className="flex flex-col gap-3">
            <TouchButton
              variant={state?.virtual_encoder.enabled ? "default" : "outline"}
              icon="lu:Gauge"
              className="h-14"
              onClick={() =>
                setVirtualEncoder(!(state?.virtual_encoder.enabled ?? false))
              }
              disabled={!state || isMutating}
            >
              {state?.virtual_encoder.enabled
                ? "Impulsgeber: Aus"
                : "Impulsgeber: Ein"}
            </TouchButton>
            <label className="flex items-center gap-2 text-sm">
              Geschwindigkeit
              <input
                className="w-20 rounded border px-2 py-1 text-right font-mono"
                value={speedInput}
                onChange={(e) => setSpeedInput(e.target.value)}
                onBlur={applySpeed}
                onKeyDown={(e) => e.key === "Enter" && applySpeed()}
              />
              m/s (0–5)
            </label>
            <TouchButton
              variant="default"
              icon="lu:CableCar"
              className="h-14"
              onClick={() => departure()}
              disabled={!state || isMutating}
            >
              Abfahrt auslösen
            </TouchButton>
            <TouchButton
              variant="outline"
              icon="lu:Flag"
              className="h-14"
              onClick={() => pressMarkKey()}
              disabled={!state || isMutating}
            >
              Markiertaste
            </TouchButton>
          </div>
        </ControlCard>
      </div>
    </Page>
  );
}

function Row({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <span>
      {label}: <span className="font-mono">{value}</span>
    </span>
  );
}

function Input({ label, on }: { label: string; on: boolean | undefined }) {
  return (
    <div className="flex items-center gap-2">
      <span
        className="inline-block size-3 rounded-full"
        style={{ backgroundColor: on ? "#16a34a" : "#9ca3af" }}
      />
      <span>{label}</span>
    </div>
  );
}
