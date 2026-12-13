import {
  commands,
  unwrap,
} from '@/shared/api/ipc';
import { queryKeys } from '@/shared/api/query-keys';
import type { SettingsPatch } from '@/shared/ipc/bindings';
import {
  queryOptions,
  useMutation,
  useQueryClient,
  useSuspenseQuery,
} from '@tanstack/react-query';

export const settingsQuery = queryOptions({
  queryKey: queryKeys.settings,
  queryFn: () => unwrap(commands.getSettings()),
  staleTime: Number.POSITIVE_INFINITY,
});

export function useSettings() {
  return useSuspenseQuery(settingsQuery);
}

export function useUpdateSettings() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (patch: SettingsPatch) =>
      unwrap(commands.updateSettings(patch)),
    onSuccess: (snapshot) =>
      queryClient.setQueryData(queryKeys.settings, snapshot),
  });
}
