import { toastError } from "@/components/Toast";
import { chairlift1 } from "@/machines/properties";
import { MachineIdentificationUnique } from "@/machines/types";
import { chairlift1SerialRoute } from "@/routes/routes";
import { useMemo } from "react";
import { useChairliftNamespace } from "./chairliftNamespace";
import z from "zod";
import { useMachineMutate } from "@/client/useClient";

const mutationSchema = z.union([
  z.literal("Departure"),
  z.literal("MarkKey"),
  z.object({ SetMarked: z.object({ id: z.number(), marked: z.boolean() }) }),
  z.object({ SetVirtualEncoder: z.object({ enabled: z.boolean() }) }),
  z.object({
    SetVirtualEncoderSpeed: z.object({ speed_mps: z.number() }),
  }),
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
    /** Test: wirkt wie DI5 (Ausfahrt Talstation) */
    departure: () => mutate("Departure"),
    /** Test: wirkt wie DI2 (Markiertaste) */
    pressMarkKey: () => mutate("MarkKey"),
    setMarked: (id: number, marked: boolean) =>
      mutate({ SetMarked: { id, marked } }),
    setVirtualEncoder: (enabled: boolean) =>
      mutate({ SetVirtualEncoder: { enabled } }),
    setVirtualEncoderSpeed: (speed_mps: number) =>
      mutate({ SetVirtualEncoderSpeed: { speed_mps } }),
  };
}
