import { useState } from 'react';

import {
  useSettings,
  useUpdateSettings,
} from '@/entities/settings';
import { Slider } from '@/shared/ui/slider';

export function WhisperVolumeSlider() {
  const { data: snapshot } = useSettings();
  const update = useUpdateSettings();
  const [pending, setPending] = useState<number | null>(null);
  const value = pending ?? snapshot.settings.whisperVolume;

  return (
    <div className="flex w-44 items-center gap-3">
      <Slider
        min={0}
        max={100}
        step={1}
        value={[value]}
        disabled={!snapshot.settings.whisperSound}
        onValueChange={([volume]) => setPending(volume)}
        onValueCommit={([volume]) => {
          setPending(null);
          update.mutate({ whisperVolume: volume });
        }}
      />
      <span className="w-9 text-right font-mono text-xs text-muted-foreground">
        {value}%
      </span>
    </div>
  );
}
