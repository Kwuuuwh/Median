import type { ReactNode } from 'react';

import { cn } from '@/shared/lib/cn';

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
  return (
    <div
      className="inline-flex items-center gap-1 rounded-xl border border-border bg-card/60 p-1"
      role="radiogroup"
    >
      {options.map((option) => {
        const optionDisabled = disabled ?? option.disabled;
        const active = option.value === value;
        return (
          <button
            key={String(option.value)}
            type="button"
            role="radio"
            aria-checked={active}
            disabled={optionDisabled}
            onClick={() => onChange(option.value)}
            className={cn(
              "rounded-lg border px-3.5 py-1.5 text-xs font-medium transition-colors",
              active
                ? "border-border bg-muted text-foreground"
                : "border-transparent text-muted-foreground hover:text-foreground",
              optionDisabled && "cursor-not-allowed opacity-40",
            )}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}
