import {
  createContext,
  type ReactNode,
  useCallback,
  useContext,
} from 'react';

import {
  dict,
  type Locale,
  type TranslationKey,
} from '@/shared/i18n/dict';

const I18nContext = createContext<(key: TranslationKey) => string>(() => "");

export function I18nProvider({
  locale,
  children,
}: {
  locale: Locale;
  children: ReactNode;
}) {
  const t = useCallback((key: TranslationKey) => dict[locale][key], [locale]);
  return <I18nContext value={t}>{children}</I18nContext>;
}

export function useT() {
  return useContext(I18nContext);
}
