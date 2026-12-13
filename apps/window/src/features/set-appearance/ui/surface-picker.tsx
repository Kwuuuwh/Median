import {
  useSettings,
  useUpdateSettings,
} from '@/entities/settings';
import { useT } from '@/shared/i18n/provider';
import { Segmented } from '@/shared/ui/segmented';

export function SurfacePicker() {
  const t = useT();
  const { data: snapshot } = useSettings();
  const update = useUpdateSettings();

  return (
    <Segmented
      value={snapshot.settings.surface}
      onChange={(surface) => update.mutate({ surface })}
      options={[
        { value: "zinc", label: t("settings.surfaces.zinc") },
        { value: "slate", label: t("settings.surfaces.slate") },
        { value: "void", label: t("settings.surfaces.void") },
      ]}
    />
  );
}
