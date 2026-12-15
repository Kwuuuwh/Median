import {
  CloseToTrayToggle,
  LaunchOnStartupToggle,
  LocaleSelector,
  WhisperSoundToggle,
  WhisperVolumeSlider,
} from '@/features/set-general-options';
import { useT } from '@/shared/i18n/provider';

import { SettingsRow } from '../../settings-row';
import { SettingsSection } from '../../settings-section';

export function GeneralTab() {
  const t = useT();

  return (
    <>
      <SettingsSection title={t('settings.section.general')}>
        <SettingsRow
          title={t('settings.language')}
          description={t('settings.languageHint')}
        >
          <LocaleSelector />
        </SettingsRow>
        <SettingsRow
          title={t('settings.launchOnStartup')}
          description={t('settings.launchOnStartupHint')}
        >
          <LaunchOnStartupToggle />
        </SettingsRow>
        <SettingsRow
          title={t('settings.closeToTray')}
          description={t('settings.closeToTrayHint')}
        >
          <CloseToTrayToggle />
        </SettingsRow>
      </SettingsSection>

      <SettingsSection title={t('settings.section.audio')}>
        <SettingsRow
          title={t('settings.whisperSound')}
          description={t('settings.whisperSoundHint')}
        >
          <WhisperSoundToggle />
        </SettingsRow>
        <SettingsRow
          title={t('settings.volume')}
          description={t('settings.volumeHint')}
        >
          <WhisperVolumeSlider />
        </SettingsRow>
      </SettingsSection>
    </>
  );
}
