import { cn } from '@/shared/lib/cn';
import { useUiStore } from '@/shared/store/ui-store';

import {
  footerNav,
  mainNav,
} from './nav-config';
import { SidebarHeader } from './sidebar-header';
import { SidebarItem } from './sidebar-item';

export function Sidebar() {
  const collapsed = useUiStore((state) => state.sidebarCollapsed);

  return (
    <aside
      className={cn(
        "relative z-30 flex shrink-0 flex-col justify-between border-r border-border bg-background transition-[width] duration-200 ease-out",
        collapsed ? "w-14" : "w-55",
      )}
    >
      <SidebarHeader />

      <nav className="flex flex-1 flex-col gap-1 px-2 py-3">
        {mainNav.map((item) => (
          <SidebarItem key={item.to} item={item} collapsed={collapsed} />
        ))}
      </nav>

      <div className="flex flex-col gap-1.5 px-2 pb-2.5">
        <div className="mx-1 border-t border-border" />
        {footerNav.map((item) => (
          <SidebarItem key={item.to} item={item} collapsed={collapsed} />
        ))}
      </div>
    </aside>
  );
}
