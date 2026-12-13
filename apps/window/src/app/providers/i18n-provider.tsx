import type { ReactNode } from 'react';

import { useSettings } from '@/entities/settings';
import { I18nProvider } from '@/shared/i18n/provider';

export function AppI18nProvider({ children }: { children: ReactNode }) {
  const { data: snapshot } = useSettings();

  return (
    <I18nProvider locale={snapshot.settings.language}>{children}</I18nProvider>
  );
}
