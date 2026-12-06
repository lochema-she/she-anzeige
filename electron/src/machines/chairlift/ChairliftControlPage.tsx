import { Page } from "@/components/Page";
import { ControlCard } from "@/control/ControlCard";
import { TouchButton } from "@/components/touch/TouchButton";
import React, { useEffect, useRef, useState } from "react";
import { useChairlift } from "./useChairlift";
import { ChairliftLoop } from "./ChairliftLoop";

/**
 * Übergangsseite für Schritt 1 und 2: zeigt den Zustand des Servers. Die
 * Testknöpfe und der Ausgangshinweis erscheinen nur im Testmodus, der in den
 * Einstellungen eingeschaltet wird. Die neue Oberfläche nach dem Mockup kommt
 * in Schritt 3.
 */
export function ChairliftControlPage() {
  const {
    state,
    isLoading,
    isMutating,
    departure,
    pressMarkKey,
    setVirtualEncoder,
    testOutput,
  } = useChairlift();
  const testMode = state?.test_mode ?? false;

  const chairs = state?.chairs ?? [];
  const visibleCount = chairs.filter(
    (c) => c.section === "Up" || c.section === "Down",
  ).length;
  const count = (section: string) =>
    chairs.filter((c) => c.section === section).length;
  const markedCount = chairs.filter((c) => c.marked).length;

  // Hinweis bei Ausgangsimpuls, nur im Testmodus, ca. 2,5 s (SPEC 5.6).
  const outputEvent = state?.last_output_event ?? null;
  const outputSeq = outputEvent?.seq ?? null;
  const [hint, setHint] = useState<{ seq: number; text: string } | null>(null);
  const lastSeq = useRef<number | null | undefined>(undefined);
  useEffect(() => {
    const first = lastSeq.current === undefined;
    if (lastSeq.current === outputSeq) return;
    lastSeq.current = outputSeq;
    // Beim Öffnen der Seite keinen alten Impuls anzeigen.
    if (first || !outputEvent || !testMode) return;
    const station = outputEvent.output === 1 ? "Bergstation" : "Talstation";
    const pulse = outputEvent.pulse_s.toFixed(1).replace(".", ",");
    setHint({
      seq: outputEvent.seq,
      text:
        outputEvent.lead_meters === null
          ? `Ausgang ${outputEvent.output}: Impuls ${pulse} s · Test`
          : `Ausgang ${outputEvent.output}: Impuls ${pulse} s · markierter Sessel ${Math.round(outputEvent.lead_meters)} m vor der ${station}`,
    });
  }, [outputSeq, outputEvent, testMode]);
  useEffect(() => {
    if (!hint) return;
    const timer = setTimeout(() => setHint(null), 2500);
    return () => clearTimeout(timer);
  }, [hint]);

  return (
    <Page>
      {testMode && (
        <div className="flex flex-wrap items-center gap-4">
          <span className="rounded-md bg-orange-500 px-3 py-1 text-lg font-bold text-white">
            Testmodus
          </span>
          {hint && (
            <span className="rounded-md border border-orange-500 bg-orange-500/10 px-3 py-1 text-lg text-orange-600">
              {hint.text}
            </span>
          )}
        </div>
      )}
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

        <ControlCard title="Ausgänge">
          <div className="flex flex-col gap-1 text-lg">
            <Input
              label="KL1–2 / Ausgang 1 Bergstation"
              on={state?.outputs.do1}
            />
            <Input
              label="KL5–6 / Ausgang 2 Talstation"
              on={state?.outputs.do2}
            />
          </div>
        </ControlCard>

        {testMode && (
          <ControlCard title="Test">
            <div className="flex flex-col gap-3">
              <TouchButton
                variant="outline"
                icon="lu:Gauge"
                className={
                  "h-14" +
                  (state?.virtual_encoder.enabled
                    ? " border-orange-500 bg-orange-500 text-white hover:bg-orange-600"
                    : "")
                }
                onClick={() =>
                  setVirtualEncoder(!(state?.virtual_encoder.enabled ?? false))
                }
                disabled={!state || isMutating}
              >
                {state?.virtual_encoder.enabled
                  ? `Impulsgeber: Ein (${state.virtual_encoder.speed_mps.toFixed(1)} m/s)`
                  : "Impulsgeber: Aus"}
              </TouchButton>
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
              <div className="flex gap-2">
                <TouchButton
                  variant="outline"
                  className="h-12 flex-1"
                  onClick={() => testOutput(1)}
                  disabled={!state || isMutating}
                >
                  Ausgang 1 testen
                </TouchButton>
                <TouchButton
                  variant="outline"
                  className="h-12 flex-1"
                  onClick={() => testOutput(2)}
                  disabled={!state || isMutating}
                >
                  Ausgang 2 testen
                </TouchButton>
              </div>
            </div>
          </ControlCard>
        )}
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
