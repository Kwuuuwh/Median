import { queryOptions, useQuery } from "@tanstack/react-query";
import { commands, unwrap } from "@/shared/api/ipc";
import { queryKeys } from "@/shared/api/query-keys";

export const dataInfoQuery = queryOptions({
  queryKey: queryKeys.dataInfo,
  queryFn: () => unwrap(commands.getDataInfo()),
  staleTime: Number.POSITIVE_INFINITY,
});

export function useDataVersion(): string | null {
  const { data } = useQuery(dataInfoQuery);
  return data?.version ?? null;
}
