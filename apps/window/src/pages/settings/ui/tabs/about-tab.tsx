import { useBuildInfo } from '@/entities/build-info';
import { useDataVersion } from '@/entities/data';
import { UpdateChannelSelector } from '@/features/set-update-channel';
import { UpdateCheck, useUpdateCheck } from '@/features/update-check';
import { useT } from '@/shared/i18n/provider';

import { SettingsRow } from '../../settings-row';
import { SettingsSection } from '../../settings-section';

export function AboutTab() {
  const t = useT();
  const build = useBuildInfo();
  const dataVersion = useDataVersion();
  const check = useUpdateCheck();

  return (
    <>
      <SettingsSection title={t('about.section')}>
        <SettingsRow title={t('about.version')}>
          <span className="text-sm text-muted-foreground">
            {build?.display ?? '—'}
          </span>
        </SettingsRow>
        <SettingsRow
          title={t('about.dataVersion')}
          description={dataVersion ? undefined : t('about.dataMissing')}
        >
          <span className="text-sm text-muted-foreground">
            {dataVersion ?? '—'}
          </span>
        </SettingsRow>
      </SettingsSection>

      <SettingsSection title={t('settings.section.updates')}>
        <SettingsRow
          title={t('settings.channel')}
          description={t('settings.channelHint')}
        >
          <UpdateChannelSelector />
        </SettingsRow>
        <SettingsRow
          title={t('about.checkUpdates')}
          description={t('about.checkUpdatesHint')}
        >
          <UpdateCheck state={check} />
        </SettingsRow>
      </SettingsSection>
    </>
  );
}
