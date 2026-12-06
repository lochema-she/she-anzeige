import { Page } from "@/components/Page";
import { ControlCard } from "@/control/ControlCard";
import { TouchButton } from "@/components/touch/TouchButton";
import React, { useEffect, useState } from "react";
import { useChairlift } from "./useChairlift";
import { ChairliftSettings } from "./chairliftNamespace";

/**
 * Einstellungen (SPEC Abschnitt 6): zuerst Passwort, dann Seillängen,
 * Verweildauer Bergstation, Ausgänge und Testmodus. Eingabe in Metern bzw.
 * Sekunden, der Server speichert Impulse bzw. Millisekunden.
 */

type Form = {
  up_m: string;
  down_m: string;
  dwell_m: string;
  out1_lead_m: string;
  out1_pulse_s: string;
  out2_lead_m: string;
  out2_pulse_s: string;
  speed_mps: string;
  test_mode: boolean;
};

const fmt = (value: number, digits: number) =>
  value.toFixed(digits).replace(".", ",");

function toForm(s: ChairliftSettings, ppm: number, testMode: boolean): Form {
  return {
    up_m: fmt(s.valley_to_mountain_pulses / ppm, 1),
    down_m: fmt(s.mountain_to_valley_pulses / ppm, 1),
    dwell_m: fmt(s.mountain_station_pulses / ppm, 1),
    out1_lead_m: fmt(s.output_mountain.lead_pulses / ppm, 1),
    out1_pulse_s: fmt(s.output_mountain.pulse_ms / 1000, 1),
    out2_lead_m: fmt(s.output_valley.lead_pulses / ppm, 1),
    out2_pulse_s: fmt(s.output_valley.pulse_ms / 1000, 1),
    speed_mps: fmt(s.virtual_encoder_speed_mps, 1),
    test_mode: testMode,
  };
}

const parse = (text: string) => parseFloat(text.replace(",", ".").trim());

/** Meter in Impulse, `null` wenn keine Zahl */
const pulses = (text: string, ppm: number) => {
  const m = parse(text);
  return isNaN(m) || m < 0 ? null : Math.round(m * ppm);
};

function fromForm(f: Form, ppm: number): ChairliftSettings | string {
  const values = {
    up: pulses(f.up_m, ppm),
    down: pulses(f.down_m, ppm),
    dwell: pulses(f.dwell_m, ppm),
    lead1: pulses(f.out1_lead_m, ppm),
    lead2: pulses(f.out2_lead_m, ppm),
  };
  const pulse1 = parse(f.out1_pulse_s);
  const pulse2 = parse(f.out2_pulse_s);
  const speed = parse(f.speed_mps);
  if (Object.values(values).some((v) => v === null)) {
    return "Bitte bei allen Metern eine Zahl eingeben.";
  }
  if ([pulse1, pulse2, speed].some((v) => isNaN(v) || v < 0)) {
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
  };
}

export function ChairliftSettingsPage() {
  const { state, isMutating, unlock, lock, saveSettings, setTestMode } =
    useChairlift();

  // Beim Verlassen der Seite wieder sperren.
  useEffect(() => () => void lock(), []);

  if (!state) {
    return (
      <Page>
        <div className="text-muted-foreground italic">Warte auf Daten...</div>
      </Page>
    );
  }

  if (!state.settings_unlocked) {
    return (
      <Page>
        <PasswordCard
          wrong={state.wrong_password}
          busy={isMutating}
          onUnlock={unlock}
        />
      </Page>
    );
  }

  return (
    <Page>
      <SettingsForm
        key="unlocked"
        settings={state.settings}
        ppm={state.pulses_per_meter}
        testMode={state.test_mode}
        serverError={state.settings_error}
        busy={isMutating}
        onSave={async (settings, testMode) => {
          await saveSettings(settings);
          if (testMode !== state.test_mode) await setTestMode(testMode);
        }}
      />
    </Page>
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
    <ControlCard title="Passwort erforderlich">
      <div className="flex max-w-sm flex-col gap-3">
        <p>Die Anlagewerte sind geschützt. Bitte Passwort eingeben.</p>
        <input
          type="password"
          autoComplete="off"
          className="rounded border px-3 py-2 text-lg"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && submit()}
          autoFocus
        />
        {tried && wrong && (
          <span className="text-red-600">Falsches Passwort.</span>
        )}
        <TouchButton
          variant="default"
          icon="lu:LockOpen"
          className="h-12"
          onClick={submit}
          disabled={busy}
        >
          Entsperren
        </TouchButton>
      </div>
    </ControlCard>
  );
}

function SettingsForm({
  settings,
  ppm,
  testMode,
  serverError,
  busy,
  onSave,
}: {
  settings: ChairliftSettings;
  ppm: number;
  testMode: boolean;
  serverError: string | null;
  busy: boolean;
  onSave: (settings: ChairliftSettings, testMode: boolean) => Promise<void>;
}) {
  const [form, setForm] = useState<Form>(() => toForm(settings, ppm, testMode));
  const [message, setMessage] = useState<string | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);
  const set = (key: keyof Form) => (value: string | boolean) =>
    setForm((f) => ({ ...f, [key]: value }));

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

  const cancel = () => {
    setForm(toForm(settings, ppm, testMode));
    setLocalError(null);
    setMessage(null);
  };

  const speed = parse(form.speed_mps);
  const error = localError ?? serverError;

  return (
    <>
      <div className="flex flex-wrap gap-6">
        <ControlCard title="Seillänge">
          <div className="flex flex-col gap-3">
            <MeterField
              label="Tal → Berg (Bergfahrt)"
              value={form.up_m}
              onChange={set("up_m")}
              ppm={ppm}
            />
            <MeterField
              label="Berg → Tal (Talfahrt)"
              value={form.down_m}
              onChange={set("down_m")}
              ppm={ppm}
            />
          </div>
        </ControlCard>

        <ControlCard title="Bergstation">
          <div className="flex flex-col gap-3">
            <MeterField
              label="Verweildauer (Seilmeter)"
              value={form.dwell_m}
              onChange={set("dwell_m")}
              ppm={ppm}
            />
            <span className="text-muted-foreground max-w-xs text-sm">
              Die Talstation hat keine Verweildauer, sie läuft über die
              Näherungsschalter Ein- und Ausfahrt.
            </span>
          </div>
        </ControlCard>

        <ControlCard title="Ausgänge">
          <div className="flex flex-col gap-3">
            <span className="font-semibold">Ausgang 1 (Bergstation)</span>
            <MeterField
              label="Vorlauf vor der Einfahrt"
              value={form.out1_lead_m}
              onChange={set("out1_lead_m")}
              ppm={ppm}
            />
            <Field
              label="Impulslänge"
              unit="s"
              value={form.out1_pulse_s}
              onChange={set("out1_pulse_s")}
            />
            <span className="mt-2 font-semibold">Ausgang 2 (Talstation)</span>
            <MeterField
              label="Vorlauf vor der Einfahrt"
              value={form.out2_lead_m}
              onChange={set("out2_lead_m")}
              ppm={ppm}
            />
            <Field
              label="Impulslänge"
              unit="s"
              value={form.out2_pulse_s}
              onChange={set("out2_pulse_s")}
            />
          </div>
        </ControlCard>

        <ControlCard title="Testmodus">
          <div className="flex max-w-sm flex-col gap-3">
            <span className="text-muted-foreground text-sm">
              Zeigt in der Anzeige die Testknöpfe und einen Hinweis bei jedem
              Ausgangsimpuls. Nach einem Neustart wieder aus.
            </span>
            <label className="flex items-center gap-2 text-lg">
              <input
                type="checkbox"
                className="size-5"
                checked={form.test_mode}
                onChange={(e) => set("test_mode")(e.target.checked)}
              />
              Testmodus einschalten
            </label>
            <Field
              label="Virtueller Impulsgeber: Geschwindigkeit"
              unit="m/s"
              value={form.speed_mps}
              onChange={set("speed_mps")}
              hint={isNaN(speed) ? "–" : `${Math.round(speed * ppm)} Impulse/s`}
            />
          </div>
        </ControlCard>
      </div>

      <div className="flex flex-wrap items-center gap-4">
        <TouchButton
          variant="outline"
          className="h-12 w-40"
          onClick={cancel}
          disabled={busy}
        >
          Abbrechen
        </TouchButton>
        <TouchButton
          variant="default"
          icon="lu:Save"
          className="h-12 w-40"
          onClick={save}
          disabled={busy}
        >
          Speichern
        </TouchButton>
        {error ? (
          <span className="text-lg text-red-600">{error}</span>
        ) : (
          message && <span className="text-lg text-green-700">{message}</span>
        )}
      </div>
    </>
  );
}

function Field({
  label,
  unit,
  value,
  onChange,
  hint,
}: {
  label: string;
  unit: string;
  value: string;
  onChange: (value: string) => void;
  hint?: string;
}) {
  return (
    <label className="flex flex-wrap items-center gap-2">
      <span className="w-56">{label}</span>
      <input
        className="w-28 rounded border px-2 py-1 text-right font-mono"
        value={value}
        onChange={(e) => onChange(e.target.value)}
      />
      <span className="w-8">{unit}</span>
      {hint && (
        <span className="text-muted-foreground font-mono text-sm">{hint}</span>
      )}
    </label>
  );
}

function MeterField({
  label,
  value,
  onChange,
  ppm,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  ppm: number;
}) {
  const p = pulses(value, ppm);
  return (
    <Field
      label={label}
      unit="m"
      value={value}
      onChange={onChange}
      hint={p === null ? "–" : `${p} Impulse`}
    />
  );
}
