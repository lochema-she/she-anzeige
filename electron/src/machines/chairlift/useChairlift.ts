import { toastError } from "@/components/Toast";
import { chairlift1 } from "@/machines/properties";
import { MachineIdentificationUnique } from "@/machines/types";
import { chairlift1SerialRoute } from "@/routes/routes";
import { useMemo } from "react";
import {
  ChairliftSettings,
  settingsSchema,
  useChairliftNamespace,
} from "./chairliftNamespace";
import z from "zod";
import { useMachineMutate } from "@/client/useClient";

const mutationSchema = z.union([
  z.literal("Departure"),
  z.literal("MarkKey"),
  z.object({ SetMarked: z.object({ id: z.number(), marked: z.boolean() }) }),
  z.object({ SetVirtualEncoder: z.object({ enabled: z.boolean() }) }),
  z.object({ TestOutput: z.object({ output: z.number() }) }),
  z.literal("ResetRopeMeterCounter"),
  z.object({ Unlock: z.object({ password: z.string() }) }),
  z.literal("Lock"),
  z.object({ SaveSettings: z.object({ settings: settingsSchema }) }),
  z.object({ SetTestMode: z.object({ enabled: z.boolean() }) }),
]);

type Mutation = z.infer<typeof mutationSchema>;

export function useChairlift() {
  const { serial: serialString } = chairlift1SerialRoute.useParams();
  const machineIdentification: MachineIdentificationUnique = useMemo(() => {
    const serial = parseInt(serialString);
    if (isNaN(serial)) {
      toastError(
        "Invalid Serial Number",
        `"${serialString}" is not a valid serial number.`,
      );

      return {
        machine_identification: {
          vendor: 0,
          machine: 0,
        },
        serial: 0,
      };
    }

    return {
      machine_identification: chairlift1.machine_identification,
      serial,
    };
  }, [serialString]);

  const { state } = useChairliftNamespace(machineIdentification);

  const { request, isLoading: isMutating } = useMachineMutate(mutationSchema);

  const mutate = (data: Mutation) =>
    request({ machine_identification_unique: machineIdentification, data });

  return {
    state: state?.data,
    isLoading: !state,
    isMutating,
    /** Test: wirkt wie DI2 (Ausfahrt Talstation) */
    departure: () => mutate("Departure"),
    /** Wirkt wie DI3 (Markiertaste): im Testmodus oder mit Markiertaste am Bildschirm */
    pressMarkKey: () => mutate("MarkKey"),
    setMarked: (id: number, marked: boolean) =>
      mutate({ SetMarked: { id, marked } }),
    setVirtualEncoder: (enabled: boolean) =>
      mutate({ SetVirtualEncoder: { enabled } }),
    /** Test: Ausgang 1 (Berg) oder 2 (Tal) einmal pulsen */
    testOutput: (output: 1 | 2) => mutate({ TestOutput: { output } }),
    /** Test: Seilmeterzähler auf 0 stellen */
    resetRopeMeterCounter: () => mutate("ResetRopeMeterCounter"),
    unlock: (password: string) => mutate({ Unlock: { password } }),
    lock: () => mutate("Lock"),
    saveSettings: (settings: ChairliftSettings) =>
      mutate({ SaveSettings: { settings } }),
    setTestMode: (enabled: boolean) => mutate({ SetTestMode: { enabled } }),
  };
}
