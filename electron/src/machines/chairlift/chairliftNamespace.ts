import { StoreApi } from "zustand";
import { create } from "zustand";
import { z } from "zod";
import {
  EventHandler,
  eventSchema,
  Event,
  handleUnhandledEventError,
  NamespaceId,
  createNamespaceHookImplementation,
  ThrottledStoreUpdater,
} from "../../client/socketioStore";
import { MachineIdentificationUnique } from "@/machines/types";
import { useMemo } from "react";

export const chairStatusSchema = z.enum([
  "NotActive",
  "OnRope",
  "MountainStation",
  "ValleyStation",
]);

export type ChairStatus = z.infer<typeof chairStatusSchema>;

/** Abschnitt des Umlaufs, siehe docs/chairlift-ui/SPEC.md 5.1 */
export const chairSectionSchema = z.enum([
  "NotActive",
  "Up",
  "MountainStation",
  "Down",
  "ValleyStation",
]);

export type ChairSection = z.infer<typeof chairSectionSchema>;

export const chairEventSchema = z.object({
  id: z.number(),
  status: chairStatusSchema,
  section: chairSectionSchema,
  position_pulses: z.number(),
  position_meters: z.number(),
  meter: z.number(),
  marked: z.boolean(),
});

export const outputSettingsSchema = z.object({
  /** Vorlauf vor der Einfahrt der Station, in Impulsen */
  lead_pulses: z.number(),
  /** Impulslänge in Millisekunden */
  pulse_ms: z.number(),
});

/** Einstellungen, wie sie der Server speichert (Impulse, ms) */
export const settingsSchema = z.object({
  valley_to_mountain_pulses: z.number(),
  mountain_to_valley_pulses: z.number(),
  mountain_station_pulses: z.number(),
  output_mountain: outputSettingsSchema,
  output_valley: outputSettingsSchema,
  virtual_encoder_speed_mps: z.number(),
  /** Markiertaste auf dem Bildschirm einblenden (Ersatz für DI3) */
  screen_mark_key: z.boolean(),
});

export type ChairliftSettings = z.infer<typeof settingsSchema>;

export const stateEventSchema = eventSchema(
  z.object({
    rope_position_pulses: z.number(),
    rope_length_pulses: z.number(),
    rope_position_meters: z.number(),
    valley_to_mountain_pulses: z.number(),
    mountain_to_valley_pulses: z.number(),
    mountain_station_pulses: z.number(),
    valley_station_pulses: z.number(),
    dwell_berg_pulses: z.number(),
    pulses_per_meter: z.number(),
    speed_mps: z.number(),
    /** Seilmeterzähler im Testmodus, seit dem letzten Zurücksetzen */
    rope_meter_counter: z.object({
      pulses: z.number(),
      meters: z.number(),
    }),
    mark_pending: z.boolean(),
    deviation_warning: z.object({ meters: z.number().nullable() }).nullable(),
    test_mode: z.boolean(),
    settings: settingsSchema,
    settings_unlocked: z.boolean(),
    wrong_password: z.boolean(),
    settings_error: z.string().nullable(),
    outputs: z.object({ do1: z.boolean(), do2: z.boolean() }),
    last_output_event: z
      .object({
        seq: z.number(),
        output: z.number(),
        pulse_s: z.number(),
        lead_meters: z.number().nullable(),
      })
      .nullable(),
    virtual_encoder: z.object({
      enabled: z.boolean(),
      speed_mps: z.number(),
    }),
    inputs: z.object({
      di1: z.boolean(),
      di2: z.boolean(),
      di3: z.boolean(),
      di4: z.boolean(),
      raw: z.array(z.boolean()),
    }),
    chairs: z.array(chairEventSchema),
  }),
);

export type StateEvent = z.infer<typeof stateEventSchema>;

export type ChairliftNamespaceStore = {
  state: StateEvent | null;
  defaultState: StateEvent | null;
};

const createChairliftNamespaceStore = (): StoreApi<ChairliftNamespaceStore> =>
  create<ChairliftNamespaceStore>(() => {
    return {
      state: null,
      defaultState: null,
    };
  });

function chairliftMessageHandler(
  store: StoreApi<ChairliftNamespaceStore>,
  throttledUpdater: ThrottledStoreUpdater<ChairliftNamespaceStore>,
): EventHandler {
  return (event: Event<any>) => {
    const eventName = event.name;

    const updateStore = (
      updater: (state: ChairliftNamespaceStore) => ChairliftNamespaceStore,
    ) => {
      throttledUpdater.updateWith(updater);
    };

    try {
      if (eventName === "StateEvent") {
        const stateEvent = stateEventSchema.parse(event);

        updateStore((state) => ({
          ...state,
          state: stateEvent,
        }));
      } else {
        handleUnhandledEventError(eventName);
      }
    } catch (e) {
      console.error(e);
    }
  };
}

const useChairliftNamespaceImplementation =
  createNamespaceHookImplementation<ChairliftNamespaceStore>({
    createStore: createChairliftNamespaceStore,
    createEventHandler: chairliftMessageHandler,
  });

export function useChairliftNamespace(
  machine_identification_unique: MachineIdentificationUnique,
): ChairliftNamespaceStore {
  const namespaceId = useMemo<NamespaceId>(
    () => ({
      type: "machine",
      machine_identification_unique,
    }),
    [machine_identification_unique],
  );

  return useChairliftNamespaceImplementation(namespaceId);
}
