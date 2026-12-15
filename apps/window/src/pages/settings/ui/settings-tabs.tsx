import type { TranslationKey } from '@/shared/i18n/dict';
import { useT } from '@/shared/i18n/provider';
import { cn } from '@/shared/lib/cn';
import {
  type SettingsTab,
  useUiStore,
} from '@/shared/store/ui-store';

const TABS: { value: SettingsTab; labelKey: TranslationKey }[] = [
  { value: "general", labelKey: "settings.tabs.general" },
  { value: "appearance", labelKey: "settings.tabs.appearance" },
  { value: "about", labelKey: "settings.tabs.about" },
];

export function SettingsTabs() {
  const t = useT();
  const value = useUiStore((state) => state.settingsTab);
  const onChange = useUiStore((state) => state.setSettingsTab);

  return (
    <div className="inline-flex items-center gap-1 rounded-xl border border-border bg-card/60 p-1">
      {TABS.map((tab) => {
        const active = value === tab.value;
        return (
          <button
            key={tab.value}
            type="button"
            onClick={() => onChange(tab.value)}
            className={cn(
              "rounded-lg border px-3.5 py-1.5 text-xs font-medium transition-colors",
              active
                ? "border-border bg-muted text-foreground"
                : "border-transparent text-muted-foreground hover:text-foreground",
            )}
          >
            {t(tab.labelKey)}
          </button>
        );
      })}
    </div>
  );
}
