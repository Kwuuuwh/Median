import {
  useSettings,
  useUpdateSettings,
} from '@/entities/settings';
import type { Language } from '@/shared/ipc/bindings';
import { Segmented } from '@/shared/ui/segmented';

const OPTIONS: { value: Language; label: string }[] = [
  { value: "ru", label: "Русский" },
  { value: "en", label: "English" },
];

export function LocaleSelector() {
  const { data: snapshot } = useSettings();
  const update = useUpdateSettings();

  return (
    <Segmented
      value={snapshot.settings.language}
      onChange={(language) => update.mutate({ language })}
      options={OPTIONS}
    />
  );
}
