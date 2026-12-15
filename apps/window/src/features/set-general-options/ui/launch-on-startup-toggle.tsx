import { useSettings, useUpdateSettings } from '@/entities/settings';
import { Switch } from '@/shared/ui/switch';

export function LaunchOnStartupToggle() {
  const { data: snapshot } = useSettings();
  const update = useUpdateSettings();

  return (
    <Switch
      checked={snapshot.settings.launchOnStartup}
      onCheckedChange={(launchOnStartup) => update.mutate({ launchOnStartup })}
    />
  );
}
