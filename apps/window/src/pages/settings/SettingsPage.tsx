import { useT } from '@/shared/i18n/provider';
import { useUiStore } from '@/shared/store/ui-store';

import { SettingsTabs } from './ui/settings-tabs';
import { AboutTab } from './ui/tabs/about-tab';
import { AppearanceTab } from './ui/tabs/appearance-tab';
import { GeneralTab } from './ui/tabs/general-tab';

export function SettingsPage() {
  const t = useT();
  const settingsTab = useUiStore((state) => state.settingsTab);

  return (
    <div className="flex h-full w-full flex-col overflow-hidden px-8 pt-1">
      <div className="flex shrink-0 items-center pb-5">
        <SettingsTabs />
      </div>

      <div className="flex-1 overflow-y-auto pr-2 pb-10">
        <div className="flex max-w-4xl flex-col gap-6">
          {settingsTab === 'general' ? (
            <GeneralTab />
          ) : settingsTab === 'appearance' ? (
            <AppearanceTab />
          ) : (
            <AboutTab />
          )}
        </div>
      </div>
    </div>
  );
}
