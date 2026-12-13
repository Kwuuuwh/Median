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
    <div
      className="flex items-center gap-2"
      role="radiogroup"
      aria-label={t("settings.accent")}
    >
      {ACCENTS.map((item) => (
        <button
          key={item.id}
          type="button"
          role="radio"
          aria-checked={selected === item.id}
          aria-label={t(`settings.accents.${item.id}`)}
          onClick={() => update.mutate({ accent: item.id })}
          className={cn(
            "flex size-6 items-center justify-center rounded-full border transition-transform",
            selected === item.id
              ? "scale-110 border-foreground/80"
              : "border-transparent opacity-50 hover:opacity-100",
          )}
        >
          <span
            className="size-3.5 rounded-full"
            style={{ backgroundColor: item.hex }}
          />
        </button>
      ))}
    </div>
  );
}
