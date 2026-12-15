import { commands, unwrap } from '@/shared/api/ipc';
import { queryKeys } from '@/shared/api/query-keys';
import { queryOptions, useQuery } from '@tanstack/react-query';

export const buildInfoQuery = queryOptions({
  queryKey: queryKeys.buildInfo,
  queryFn: () => unwrap(commands.getBuildInfo()),
  staleTime: Number.POSITIVE_INFINITY,
});

export function useBuildInfo() {
  const { data } = useQuery(buildInfoQuery);
  return data ?? null;
}
