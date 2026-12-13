import type { ReactNode } from 'react';

interface Props {
  title: string;
  description?: string;
  children: ReactNode;
}

export function SettingsRow({ title, description, children }: Props) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-8 gap-y-3 py-3.5 first:pt-2.5 last:pb-2.5">
      <div className="flex min-w-55 flex-1 flex-col gap-0.5">
        <span className="text-[13px] font-medium text-foreground">{title}</span>
        {description && (
          <span className="text-xs leading-relaxed text-muted-foreground">
            {description}
          </span>
        )}
      </div>
      <div className="flex shrink-0 items-center">{children}</div>
    </div>
  );
}
