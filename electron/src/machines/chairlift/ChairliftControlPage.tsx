import React, { useEffect, useMemo, useRef, useState } from "react";
import { Link } from "@tanstack/react-router";
import { chairlift1SerialRoute } from "@/routes/routes";
import { useChairlift } from "./useChairlift";
import {
  ChairDialog,
  DisplayChair,
  OutputEvent,
  chairDialog,
  chairLabel,
  formatDecimal,
  formatSpeed,
  laneLengths,
  markedCount,
  outputHint,
  scaleTicks,
  visibleChairs,
} from "./chairliftLayout";
import "./chairlift.css";
import logoWeiss from "@/assets/ml-technik-logo-weiss.svg";

/** Höhe der Seillinien im Streckenbild (px), passend zu chairlift.css */
const LANE_Y = { Down: 100, Up: 220 } as const;

/**
 * Hauptanzeige nach docs/chairlift-ui/mockup.html (SPEC Abschnitt 3):
 * Kopfzeile mit Seilgeschwindigkeit, Meterskala, Streckenbild mit Tal- und
 * Bergstation, Fusszeile mit Legende. Testknöpfe, Diagnose und Hinweis bei
 * Ausgangsimpulsen nur im Testmodus.
 */
export function ChairliftControlPage() {
  const {
    state,
    isLoading,
    isMutating,
    departure,
    pressMarkKey,
    setMarked,
    setVirtualEncoder,
    testOutput,
    resetRopeMeterCounter,
  } = useChairlift();
  const { serial } = chairlift1SerialRoute.useParams();
  const testMode = state?.test_mode ?? false;
  const virtualOn = state?.virtual_encoder.enabled ?? false;
  const screenMarkKey = state?.settings.screen_mark_key ?? false;
  const markKeyClass =
    "cl-btn cl-mark-key" + (state?.mark_pending ? " cl-mark-key-pending" : "");

  const lengths = state
    ? laneLengths(
        state.valley_to_mountain_pulses,
        state.mountain_to_valley_pulses,
        state.pulses_per_meter,
      )
    : { upMeters: 0, downMeters: 0 };
  const ticks = useMemo(() => scaleTicks(lengths.upMeters), [lengths.upMeters]);
  const chairs = state ? visibleChairs(state.chairs, lengths) : [];

  const hint = useOutputHint(state?.last_output_event ?? null, testMode);
  const [dialog, setDialog] = useState<ChairDialog | null>(null);

  const confirm = () => {
    if (dialog) setMarked(dialog.id, !dialog.marked);
    setDialog(null);
  };

  return (
    <div className="cl-screen">
      <div className="cl-header">
        <div>
          <img className="cl-logo" src={logoWeiss} alt="ML Technik" />
          <div className="cl-eyebrow">
            Sesselbahn Horneggli · Talstation
            {testMode && <span className="cl-testbadge">Testmodus</span>}
          </div>
          <h1 className="cl-h1">Stellungsanzeiger</h1>
        </div>
        <div className="cl-header-right">
          <div className="cl-speed">
            <small>
              Seilgeschwindigkeit{" "}
              {virtualOn && <span className="cl-virt-tag">· virtuell</span>}
            </small>
            <span>
              <span className="cl-speed-value">
                {state ? formatSpeed(state.speed_mps) : "–"}
              </span>{" "}
              <span className="cl-speed-unit">m/s</span>
            </span>
          </div>
          <Link
            className="cl-btn cl-big"
            to="/_sidebar/machines/chairlift1/$serial/settings"
            params={{ serial }}
          >
            <LockIcon />
            Einstellungen
          </Link>
        </div>
      </div>

      <div className="cl-panel">
        <div className="cl-row3">
          <div className="cl-scale-label">Meter</div>
          <div className="cl-scale">
            {ticks.map((t) => (
              <React.Fragment key={t.meter}>
                <div
                  className="cl-tick"
                  style={{ left: `${t.leftPercent}%`, height: t.height }}
                />
                {t.label && (
                  <span
                    className="cl-tick-label"
                    style={{ left: `${t.leftPercent}%` }}
                  >
                    {t.meter}
                  </span>
                )}
              </React.Fragment>
            ))}
          </div>
          <div />
        </div>

        <div className="cl-row3 cl-track">
          <div className="cl-station cl-tal">
            <div className="cl-loop" />
            <div className="cl-station-name">Talstation</div>
            {state?.deviation_warning && (
              <div className="cl-warn" role="alert">
                Abweichung Sesselposition: Korrigiert
              </div>
            )}
            {state?.mark_pending && (
              <div className="cl-pending">Nächste Ausfahrt wird markiert</div>
            )}
          </div>

          <div className="cl-lanes">
            {/* Talfahrt oben (rechts → links), Bergfahrt unten (links → rechts) */}
            <div className="cl-rope" style={{ top: LANE_Y.Down - 1 }} />
            <div className="cl-rope" style={{ top: LANE_Y.Up - 1 }} />
            <div className="cl-lane-label" style={{ right: 12, top: 56 }}>
              <ArrowLeft />
              Talfahrt
            </div>
            <div className="cl-lane-label" style={{ left: 12, top: 250 }}>
              Bergfahrt
              <ArrowRight />
            </div>
            {!state && (
              <div className="cl-empty">
                {isLoading ? "Warte auf Daten…" : "Keine Daten empfangen"}
              </div>
            )}
            {chairs.map((chair) => (
              <ChairButton
                key={chair.id}
                chair={chair}
                onClick={() => setDialog(chairDialog(chair))}
              />
            ))}
          </div>

          <div className="cl-station cl-berg">
            <div className="cl-loop" />
            <div className="cl-station-name">Bergstation</div>
          </div>
        </div>

        <div className="cl-footer">
          <div className="cl-legend">
            <span>
              <span className="cl-swatch" />
              Sessel
            </span>
            <span>
              <FlagIcon />
              Markiert ({state ? markedCount(state.chairs) : 0})
            </span>
            <span className="cl-muted">
              Klick auf einen Sessel: markieren oder Markierung entfernen
            </span>
          </div>
          {testMode && (
            <div className="cl-test">
              <span className="cl-test-label">Test</span>
              <button
                type="button"
                className={"cl-btn" + (virtualOn ? " cl-on" : "")}
                title="erzeugt Encoder-Impulse statt DI1"
                disabled={!state || isMutating}
                onClick={() => setVirtualEncoder(!virtualOn)}
              >
                Impulsgeber: {virtualOn ? "Ein" : "Aus"}
              </button>
              <button
                type="button"
                className="cl-btn"
                title="wie DI2"
                disabled={!state || isMutating}
                onClick={() => departure()}
              >
                Abfahrt auslösen
              </button>
              <button
                type="button"
                className={markKeyClass}
                title="wie DI3"
                disabled={!state || isMutating}
                onClick={() => pressMarkKey()}
              >
                Markiertaste
              </button>
            </div>
          )}
          {!testMode && screenMarkKey && (
            <div className="cl-test">
              <button
                type="button"
                className={markKeyClass + " cl-big"}
                title="wie die Markiertaste (DI3): markiert den nächsten ausfahrenden Sessel"
                disabled={!state || isMutating}
                onClick={() => pressMarkKey()}
              >
                Markiertaste
              </button>
            </div>
          )}
        </div>
      </div>

      {testMode && state && (
        <div className="cl-panel">
          <div className="cl-diag">
            <div className="cl-diag-col">
              <span className="cl-diag-title">Seilmeterzähler</span>
              <span className="cl-counter">
                <span className="cl-counter-value">
                  {formatDecimal(state.rope_meter_counter.meters, 1)}
                </span>
                <span className="cl-speed-unit">m</span>
              </span>
              <span className="cl-muted">
                {state.rope_meter_counter.pulses.toLocaleString("de-CH")}{" "}
                Impulse
              </span>
              <div className="cl-test">
                <button
                  type="button"
                  className="cl-btn"
                  title="Zähler auf 0 stellen"
                  disabled={isMutating}
                  onClick={() => resetRopeMeterCounter()}
                >
                  Zurücksetzen
                </button>
              </div>
            </div>
            <div className="cl-diag-col">
              <span className="cl-diag-title">Eingänge (750-430)</span>
              <Led on={state.inputs.di1} label="KL1 / DI1 Encoder" />
              <Led on={state.inputs.di2} label="KL2 / DI2 Ausfahrt Tal" />
              <Led on={state.inputs.di3} label="KL3 / DI3 Markiertaste" />
              <Led on={state.inputs.di4} label="KL4 / DI4 Einfahrt Tal" />
            </div>
            <div className="cl-diag-col">
              <span className="cl-diag-title">Rohwerte Index 0 bis 7</span>
              <div className="cl-raw">
                {state.inputs.raw.map((on, i) => (
                  <span key={i}>
                    <span className={"cl-led" + (on ? " cl-led-on" : "")} />
                    {i}
                  </span>
                ))}
              </div>
            </div>
            <div className="cl-diag-col">
              <span className="cl-diag-title">Ausgänge (750-517)</span>
              <Led
                on={state.outputs.do1}
                label="KL1–2 / Ausgang 1 Bergstation"
              />
              <Led
                on={state.outputs.do2}
                label="KL5–6 / Ausgang 2 Talstation"
              />
              <div className="cl-test">
                <button
                  type="button"
                  className="cl-btn"
                  disabled={isMutating}
                  onClick={() => testOutput(1)}
                >
                  Ausgang 1 testen
                </button>
                <button
                  type="button"
                  className="cl-btn"
                  disabled={isMutating}
                  onClick={() => testOutput(2)}
                >
                  Ausgang 2 testen
                </button>
              </div>
            </div>
            <div className="cl-diag-col">
              <span className="cl-diag-title">Sessel</span>
              <span>
                Bergfahrt / Talfahrt:{" "}
                {state.chairs.filter((c) => c.section === "Up").length} /{" "}
                {state.chairs.filter((c) => c.section === "Down").length}
              </span>
              <span>
                In Bergstation:{" "}
                {
                  state.chairs.filter((c) => c.section === "MountainStation")
                    .length
                }
              </span>
              <span>
                Überfällig an Einfahrt Tal:{" "}
                {
                  state.chairs.filter((c) => c.section === "ValleyStation")
                    .length
                }
              </span>
              <span>
                In Talstation:{" "}
                {state.chairs.filter((c) => c.section === "NotActive").length}
              </span>
            </div>
          </div>
        </div>
      )}

      {hint && (
        <div className="cl-toast" role="status">
          {hint}
        </div>
      )}

      {dialog && (
        <div className="cl-overlay" onClick={() => setDialog(null)}>
          <div
            className="cl-dialog"
            role="dialog"
            aria-modal="true"
            aria-labelledby="cl-dlg-title"
            onClick={(e) => e.stopPropagation()}
          >
            <h2 className="cl-h2" id="cl-dlg-title">
              {dialog.title}
            </h2>
            <p>{dialog.text}</p>
            <div className="cl-actions">
              <button
                type="button"
                className="cl-btn"
                onClick={() => setDialog(null)}
              >
                Nein
              </button>
              <button
                type="button"
                className="cl-btn cl-primary"
                onClick={confirm}
              >
                Ja
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

/**
 * Hinweis bei einem Ausgangsimpuls, ca. 2,5 s, nur im Testmodus (SPEC 5.6).
 * Beim Öffnen der Seite wird kein alter Impuls angezeigt.
 */
function useOutputHint(
  event: OutputEvent | null,
  testMode: boolean,
): string | null {
  const seq = event?.seq ?? null;
  const [hint, setHint] = useState<string | null>(null);
  const lastSeq = useRef<number | null | undefined>(undefined);
  useEffect(() => {
    const first = lastSeq.current === undefined;
    if (lastSeq.current === seq) return;
    lastSeq.current = seq;
    if (first || !event || !testMode) return;
    setHint(outputHint(event));
  }, [seq, event, testMode]);
  useEffect(() => {
    if (!hint) return;
    const timer = setTimeout(() => setHint(null), 2500);
    return () => clearTimeout(timer);
  }, [hint]);
  useEffect(() => {
    if (!testMode) setHint(null);
  }, [testMode]);
  return hint;
}

function ChairButton({
  chair,
  onClick,
}: {
  chair: DisplayChair;
  onClick: () => void;
}) {
  const label = chairLabel(chair);
  return (
    <button
      type="button"
      className={"cl-chair" + (chair.marked ? " cl-marked" : "")}
      style={{ left: `${chair.leftPercent}%`, top: LANE_Y[chair.lane] }}
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      {chair.marked && (
        <svg
          className="cl-flag"
          width="12"
          height="14"
          viewBox="0 0 12 14"
          aria-hidden="true"
        >
          <path d="M1 14V1" stroke="#F59E0B" strokeWidth="1.6" />
          <path d="M1.5 1.5h9L8 4.5l2.5 3h-9z" fill="#F59E0B" />
        </svg>
      )}
      <span className="cl-dot" />
    </button>
  );
}

function Led({ on, label }: { on: boolean; label: string }) {
  return (
    <span>
      <span className={"cl-led" + (on ? " cl-led-on" : "")} />
      {label}
    </span>
  );
}

function LockIcon() {
  return (
    <svg
      width="16"
      height="16"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <rect x="4" y="11" width="16" height="10" rx="2" />
      <path d="M8 11V7a4 4 0 0 1 8 0v4" />
    </svg>
  );
}

function FlagIcon() {
  return (
    <svg width="14" height="18" viewBox="0 0 14 18" aria-hidden="true">
      <path d="M1 18V1" stroke="#F59E0B" strokeWidth="1.6" />
      <path d="M1.5 1.5h10L9 5l2.5 3.5h-10z" fill="#F59E0B" />
    </svg>
  );
}

function ArrowLeft() {
  return (
    <svg
      width="18"
      height="10"
      viewBox="0 0 18 10"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      aria-hidden="true"
    >
      <path d="M17 5H2M6 1L2 5l4 4" />
    </svg>
  );
}

function ArrowRight() {
  return (
    <svg
      width="18"
      height="10"
      viewBox="0 0 18 10"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      aria-hidden="true"
    >
      <path d="M1 5h15M12 1l4 4-4 4" />
    </svg>
  );
}

export { LockIcon };
