import { type ReactNode, useId } from "react";

import { cn } from "@/shared/lib/cn";

export interface SegmentedOption<T> {
  value: T;
  label: ReactNode;
  disabled?: boolean;
}

interface Props<T> {
  value: T;
  onChange: (value: T) => void;
  options: SegmentedOption<T>[];
  disabled?: boolean;
}

export function Segmented<T extends string | number>({
  value,
  onChange,
  options,
  disabled,
}: Props<T>) {
  const groupName = useId();

  return (
    <fieldset
      disabled={disabled}
      className="inline-flex items-center gap-1 rounded-xl border border-border bg-card/60 p-1"
    >
      {options.map((option) => {
        const optionDisabled = Boolean(disabled || option.disabled);
        const active = option.value === value;

        return (
          <label
            key={String(option.value)}
            className={cn(
              "cursor-pointer select-none rounded-lg border px-3.5 py-1.5 text-xs font-medium transition-colors focus-within:ring-2 focus-within:ring-ring",
              active
                ? "border-border bg-muted text-foreground"
                : "border-transparent text-muted-foreground hover:text-foreground",
              optionDisabled && "cursor-not-allowed opacity-40",
            )}
          >
            <input
              type="radio"
              name={groupName}
              value={String(option.value)}
              checked={active}
              disabled={optionDisabled}
              onChange={() => onChange(option.value)}
              className="sr-only"
            />
            {option.label}
          </label>
        );
      })}
    </fieldset>
  );
}
