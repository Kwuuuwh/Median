import { queryOptions, useSuspenseQuery } from "@tanstack/react-query";
import { commands, unwrap } from "@/shared/api/ipc";
import { queryKeys } from "@/shared/api/query-keys";
import type { FeatureFlag } from "@/shared/ipc/bindings";

export const flagsQuery = queryOptions({
  queryKey: queryKeys.flags,
  queryFn: () => unwrap(commands.getFlags()),
  staleTime: Number.POSITIVE_INFINITY,
});

export function useFlags(): FeatureFlag[] {
  const { data } = useSuspenseQuery(flagsQuery);
  return data.flags;
}

export function useHasFlag(flag: FeatureFlag): boolean {
  return useFlags().includes(flag);
}
