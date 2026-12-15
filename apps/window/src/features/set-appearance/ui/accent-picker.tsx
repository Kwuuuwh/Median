import { useSettings, useUpdateSettings } from "@/entities/settings";
import { useT } from "@/shared/i18n/provider";
import type { AccentColor } from "@/shared/ipc/bindings";
import { cn } from "@/shared/lib/cn";

const ACCENTS: { id: AccentColor; hex: string }[] = [
  { id: "amber", hex: "#f59e0b" },
  { id: "gold", hex: "#d4af37" },
  { id: "cyan", hex: "#06b6d4" },
  { id: "emerald", hex: "#10b981" },
  { id: "violet", hex: "#8b5cf6" },
  { id: "rose", hex: "#f43f5e" },
];

export function AccentPicker() {
  const t = useT();
  const { data: snapshot } = useSettings();
  const update = useUpdateSettings();
  const selected = snapshot.settings.accent;

  return (
    <fieldset className="flex items-center gap-2 border-0 p-0" aria-label={t("settings.accent")}>
      {ACCENTS.map((item) => {
        const isSelected = selected === item.id;

        return (
          <label
            key={item.id}
            aria-label={t(`settings.accents.${item.id}`)}
            className={cn(
              "flex size-6 cursor-pointer items-center justify-center rounded-full border transition-transform focus-within:ring-2 focus-within:ring-ring",
              isSelected
                ? "scale-110 border-foreground/80"
                : "border-transparent opacity-50 hover:opacity-100",
            )}
          >
            <input
              type="radio"
              name="accent"
              value={item.id}
              checked={isSelected}
              onChange={() => update.mutate({ accent: item.id })}
              className="sr-only"
            />
            <span className="size-3.5 rounded-full" style={{ backgroundColor: item.hex }} />
          </label>
        );
      })}
    </fieldset>
  );
}
