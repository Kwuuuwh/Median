import { useSettings, useUpdateSettings } from '@/entities/settings';
import { Switch } from '@/shared/ui/switch';

export function CloseToTrayToggle() {
  const { data: snapshot } = useSettings();
  const update = useUpdateSettings();

  return (
    <Switch
      checked={snapshot.settings.closeToTray}
      onCheckedChange={(closeToTray) => update.mutate({ closeToTray })}
    />
  );
}
