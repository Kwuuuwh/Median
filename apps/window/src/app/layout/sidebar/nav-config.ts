import {
  Backpack,
  type LucideIcon,
  Settings,
} from 'lucide-react';

import type { TranslationKey } from '@/shared/i18n/dict';

export interface NavItem {
  to: "/" | "/settings";
  labelKey: TranslationKey;
  icon: LucideIcon;
}

export const mainNav: NavItem[] = [
  { to: "/", labelKey: "nav.inventory", icon: Backpack },
];

export const footerNav: NavItem[] = [
  { to: "/settings", labelKey: "nav.settings", icon: Settings },
];

export function pageTitleKey(pathname: string): TranslationKey | undefined {
  return [...mainNav, ...footerNav].find((item) => item.to === pathname)
    ?.labelKey;
}
