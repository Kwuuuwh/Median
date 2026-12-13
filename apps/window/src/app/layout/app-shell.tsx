import type { ReactNode } from 'react';

import { Sidebar } from '@/app/layout/sidebar/sidebar';
import { Topbar } from '@/app/layout/topbar/topbar';
import { useApplyAppearance } from '@/app/use-apply-appearance';
import { useSettingsEvents } from '@/entities/settings';

export function AppShell({ children }: { children: ReactNode }) {
  useApplyAppearance();
  useSettingsEvents();

  return (
    <div className="flex h-screen w-screen overflow-hidden border border-border bg-background text-foreground select-none">
      <Sidebar />
      <div className="relative flex flex-1 flex-col overflow-hidden">
        <Topbar />
        <main className="flex-1 overflow-hidden">{children}</main>
      </div>
    </div>
  );
}
