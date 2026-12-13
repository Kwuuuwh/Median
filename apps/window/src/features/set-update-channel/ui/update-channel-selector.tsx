import {
  useSettings,
  useUpdateSettings,
} from '@/entities/settings';
import type { ReleaseChannel } from '@/shared/ipc/bindings';
import { Segmented } from '@/shared/ui/segmented';

export function UpdateChannelSelector() {
  const { data: snapshot } = useSettings();
  const update = useUpdateSettings();

  const options: { value: ReleaseChannel; label: string }[] = [
    { value: "stable", label: "Stable" },
    { value: "preview", label: "Preview" },
    ...(snapshot.isDev
      ? [{ value: "dev" as ReleaseChannel, label: "Dev" }]
      : []),
  ];

  return (
    <Segmented
      value={snapshot.effectiveChannel}
      onChange={(channel) => update.mutate({ channel })}
      options={options}
      disabled={snapshot.isDev}
    />
  );
}
