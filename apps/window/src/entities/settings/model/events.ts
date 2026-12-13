import { useEffect } from 'react';

import { queryKeys } from '@/shared/api/query-keys';
import { events } from '@/shared/ipc/bindings';
import { useQueryClient } from '@tanstack/react-query';

export function useSettingsEvents(): void {
  const queryClient = useQueryClient();

  useEffect(() => {
    const unlisten = events.settingsChanged.listen((event) => {
      queryClient.setQueryData(queryKeys.settings, event.payload.snapshot);
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, [queryClient]);
}
