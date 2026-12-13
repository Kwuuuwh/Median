import {
  useSettings,
  useUpdateSettings,
} from '@/entities/settings';
import { Switch } from '@/shared/ui/switch';

export function WhisperSoundToggle() {
  const { data: snapshot } = useSettings();
  const update = useUpdateSettings();

  return (
    <Switch
      checked={snapshot.settings.whisperSound}
      onCheckedChange={(whisperSound) => update.mutate({ whisperSound })}
    />
  );
}
