import type { ReactNode } from 'react';

import { AppI18nProvider } from '@/app/providers/i18n-provider';
import { queryClient } from '@/app/router/query-client';
import { QueryClientProvider } from '@tanstack/react-query';

export function AppProviders({ children }: { children: ReactNode }) {
  return (
    <QueryClientProvider client={queryClient}>
      <AppI18nProvider>{children}</AppI18nProvider>
    </QueryClientProvider>
  );
}
