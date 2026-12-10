import React, { useEffect, useState } from "react";
import { Link, useNavigate } from "@tanstack/react-router";
import { chairlift1SerialRoute } from "@/routes/routes";
import { useChairlift } from "./useChairlift";
import { ChairliftSettings } from "./chairliftNamespace";
import { LockIcon } from "./ChairliftControlPage";
import logoWeiss from "@/assets/ml-technik-logo-weiss.svg";
import {
  SettingsForm,
  fromForm,
  pulsesHint,
  pulsesPerSecondHint,
  toForm,
} from "./chairliftSettingsForm";
import "./chairlift.css";

/**
 * Einstellungen (SPEC Abschnitt 6) im Stil des Mockups: zuerst Passwort,
 * dann Seillänge, Bergstation, Ausgänge und Testmodus. Eingabe in Metern bzw.
 * Sekunden, der Server speichert Impulse bzw. Millisekunden.
 */
export function ChairliftSettingsPage() {
  const { state, isMutating, unlock, lock, saveSettings, setTestMode } =
    useChairlift();
  const { serial } = chairlift1SerialRoute.useParams();
  const navigate = useNavigate();
  const mainPath = "/_sidebar/machines/chairlift1/$serial/control" as const;
  const back = () => navigate({ to: mainPath, params: { serial } });

  // Beim Verlassen der Seite wieder sperren.
  useEffect(() => () => void lock(), []);

  return (
    <div className="cl-screen" style={{ gap: 24 }}>
      <div className="cl-header">
        <div>
          <img className="cl-logo" src={logoWeiss} alt="ML Technik" />
          <div className="cl-eyebrow">
            Stellungsanzeiger · Sesselbahn Horneggli
          </div>
          <h1 className="cl-h1">Einstellungen</h1>
        </div>
        <Link className="cl-btn cl-big" to={mainPath} params={{ serial }}>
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
            <path d="M15 18l-6-6 6-6" />
          </svg>
          Zurück zur Anzeige
        </Link>
      </div>

      {!state ? (
        <div className="cl-muted" style={{ fontStyle: "italic" }}>
          Warte auf Daten…
        </div>
      ) : !state.settings_unlocked ? (
        <PasswordCard
          wrong={state.wrong_password}
          busy={isMutating}
          onUnlock={unlock}
        />
      ) : (
        <SettingsFormView
          settings={state.settings}
          ppm={state.pulses_per_meter}
          testMode={state.test_mode}
          serverError={state.settings_error}
          busy={isMutating}
          onCancel={back}
          onSave={async (settings, testMode) => {
            await saveSettings(settings);
            if (testMode !== state.test_mode) await setTestMode(testMode);
          }}
        />
      )}
    </div>
  );
}

function PasswordCard({
  wrong,
  busy,
  onUnlock,
}: {
  wrong: boolean;
  busy: boolean;
  onUnlock: (password: string) => unknown;
}) {
  const [password, setPassword] = useState("");
  const [tried, setTried] = useState(false);
  const submit = () => {
    setTried(true);
    onUnlock(password);
    setPassword("");
  };
  return (
    <div className="cl-card cl-lock-card">
      <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
        <span style={{ color: "#F59E0B", display: "flex" }}>
          <LockIcon />
        </span>
        <h2 className="cl-h2">Passwort erforderlich</h2>
      </div>
      <p style={{ margin: 0 }}>
        Die Anlagewerte sind geschützt. Bitte Passwort eingeben.
      </p>
      <div className="cl-field-row">
        <label htmlFor="cl-pw">Passwort</label>
        <input
          id="cl-pw"
          type="password"
          autoComplete="off"
          className="cl-field"
          style={{ maxWidth: "none", textAlign: "left" }}
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && submit()}
          autoFocus
        />
      </div>
      {tried && wrong && <span className="cl-error">Falsches Passwort.</span>}
      <div style={{ display: "flex", justifyContent: "flex-end" }}>
        <button
          type="button"
          className="cl-btn cl-primary"
          onClick={submit}
          disabled={busy}
        >
          Entsperren
        </button>
      </div>
    </div>
  );
}

function SettingsFormView({
  settings,
  ppm,
  testMode,
  serverError,
  busy,
  onCancel,
  onSave,
}: {
  settings: ChairliftSettings;
  ppm: number;
  testMode: boolean;
  serverError: string | null;
  busy: boolean;
  onCancel: () => void;
  onSave: (settings: ChairliftSettings, testMode: boolean) => Promise<void>;
}) {
  const [form, setForm] = useState<SettingsForm>(() =>
    toForm(settings, ppm, testMode),
  );
  const [message, setMessage] = useState<string | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);
  const set = (key: keyof SettingsForm) => (value: string | boolean) => {
    setMessage(null);
    setForm((f) => ({ ...f, [key]: value }));
  };

  const save = async () => {
    setMessage(null);
    const result = fromForm(form, ppm);
    if (typeof result === "string") {
      setLocalError(result);
      return;
    }
    setLocalError(null);
    await onSave(result, form.test_mode);
    setMessage("Gespeichert.");
  };

  const error = localError ?? serverError;

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 24 }}>
      <div className="cl-grid2">
        <div className="cl-card">
          <div>
            <h2 className="cl-h2">Seillänge</h2>
            <p>Strecke pro Seite, von Stationsausfahrt bis Stationseinfahrt.</p>
          </div>
          <MeterField
            id="cl-up"
            label="Tal → Berg (Bergfahrt)"
            value={form.up_m}
            onChange={set("up_m")}
            ppm={ppm}
          />
          <MeterField
            id="cl-down"
            label="Berg → Tal (Talfahrt)"
            value={form.down_m}
            onChange={set("down_m")}
            ppm={ppm}
          />
        </div>

        <div className="cl-card">
          <div>
            <h2 className="cl-h2">Bergstation</h2>
            <p>
              Seilmeter, in denen ein Sessel in der Bergstation unsichtbar ist.
              Die Talstation läuft über die Sensoren (DI4, DI2) und hat keine
              Verweildauer.
            </p>
          </div>
          <MeterField
            id="cl-dwell"
            label="Verweildauer"
            value={form.dwell_m}
            onChange={set("dwell_m")}
            ppm={ppm}
          />
        </div>

        <div className="cl-card">
          <div>
            <h2 className="cl-h2">Ausgänge</h2>
            <p>
              Ein markierter Sessel löst den Ausgang so viele Meter vor der
              Einfahrt aus.
            </p>
          </div>
          <MeterField
            id="cl-o1-lead"
            label="Ausgang 1 (Bergstation): Vorlauf"
            value={form.out1_lead_m}
            onChange={set("out1_lead_m")}
            ppm={ppm}
          />
          <Field
            id="cl-o1-len"
            label="Ausgang 1: Impulslänge"
            unit="s"
            value={form.out1_pulse_s}
            onChange={set("out1_pulse_s")}
          />
          <MeterField
            id="cl-o2-lead"
            label="Ausgang 2 (Talstation): Vorlauf"
            value={form.out2_lead_m}
            onChange={set("out2_lead_m")}
            ppm={ppm}
          />
          <Field
            id="cl-o2-len"
            label="Ausgang 2: Impulslänge"
            unit="s"
            value={form.out2_pulse_s}
            onChange={set("out2_pulse_s")}
          />
        </div>

        <div className="cl-card">
          <div>
            <h2 className="cl-h2">Testmodus</h2>
            <p>
              Zeigt in der Anzeige die Testknöpfe „Impulsgeber“, „Abfahrt
              auslösen“ und „Markiertaste“, die Diagnose der Ein- und Ausgänge
              sowie einen Hinweis bei jedem Ausgangsimpuls und den
              Seilmeterzähler zum Einmessen. Im Normalbetrieb ausgeschaltet;
              nach einem Neustart wieder aus.
            </p>
          </div>
          <label className="cl-check">
            <input
              type="checkbox"
              checked={form.test_mode}
              onChange={(e) => set("test_mode")(e.target.checked)}
            />
            Testmodus einschalten
          </label>
          <label className="cl-check">
            <input
              type="checkbox"
              checked={form.screen_mark_key}
              onChange={(e) => set("screen_mark_key")(e.target.checked)}
            />
            Markiertaste am Bildschirm anzeigen
          </label>
          <p className="cl-muted" style={{ fontSize: 13, margin: 0 }}>
            Blendet unten in der Anzeige einen Knopf „Markiertaste“ ein, der wie
            der Hardwareknopf (DI3) den nächsten ausfahrenden Sessel markiert.
            Wirkt auch ohne Testmodus und bleibt nach einem Neustart
            gespeichert.
          </p>
          <Field
            id="cl-virt"
            label="Virtueller Impulsgeber: Geschwindigkeit"
            unit="m/s"
            value={form.speed_mps}
            onChange={set("speed_mps")}
            hint={pulsesPerSecondHint(form.speed_mps, ppm)}
          />
        </div>
      </div>

      <div className="cl-footer">
        <span className="cl-muted" style={{ fontSize: 13 }}>
          Umrechnung: {ppm} Impulse pro Meter. Intern werden die Werte in
          Impulsen gespeichert.
        </span>
        <div
          style={{
            display: "flex",
            alignItems: "center",
            gap: 10,
            flexWrap: "wrap",
          }}
        >
          {error ? (
            <span className="cl-error">{error}</span>
          ) : (
            message && <span className="cl-ok">{message}</span>
          )}
          <button
            type="button"
            className="cl-btn"
            onClick={onCancel}
            disabled={busy}
          >
            Abbrechen
          </button>
          <button
            type="button"
            className="cl-btn cl-primary"
            onClick={save}
            disabled={busy}
          >
            Speichern
          </button>
        </div>
      </div>
    </div>
  );
}

function Field({
  id,
  label,
  unit,
  value,
  onChange,
  hint,
}: {
  id: string;
  label: string;
  unit: string;
  value: string;
  onChange: (value: string) => void;
  hint?: string;
}) {
  return (
    <div className="cl-field-row">
      <label htmlFor={id}>{label}</label>
      <div className="cl-field-line">
        <input
          id={id}
          className="cl-field"
          inputMode="decimal"
          value={value}
          onChange={(e) => onChange(e.target.value)}
        />
        <span>{unit}</span>
        {hint && <span className="cl-pulses">{hint}</span>}
      </div>
    </div>
  );
}

function MeterField({
  id,
  label,
  value,
  onChange,
  ppm,
}: {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  ppm: number;
}) {
  return (
    <Field
      id={id}
      label={label}
      unit="m"
      value={value}
      onChange={onChange}
      hint={pulsesHint(value, ppm)}
    />
  );
}
