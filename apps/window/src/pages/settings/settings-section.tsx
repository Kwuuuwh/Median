import type { ReactNode } from "react";

interface Props {
  title: string;
  children: ReactNode;
}

export function SettingsSection({ title, children }: Props) {
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-[11px] font-semibold tracking-wider uppercase text-muted-foreground">
        {title}
      </h2>
      <div className="flex flex-col divide-y divide-border rounded-xl border border-border bg-card/30 px-5 py-1">
        {children}
      </div>
    </section>
  );
}
