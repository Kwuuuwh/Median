import {
  AccentPicker,
  SurfacePicker,
} from '@/features/set-appearance';
import { useT } from '@/shared/i18n/provider';

import { SettingsRow } from '../../settings-row';
import { SettingsSection } from '../../settings-section';

export function AppearanceTab() {
  const t = useT();

  return (
    <SettingsSection title={t("settings.section.theme")}>
      <SettingsRow
        title={t("settings.accent")}
        description={t("settings.accentHint")}
      >
        <AccentPicker />
      </SettingsRow>
      <SettingsRow
        title={t("settings.surface")}
        description={t("settings.surfaceHint")}
      >
        <SurfacePicker />
      </SettingsRow>
    </SettingsSection>
  );
}
