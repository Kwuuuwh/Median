import { pageTitleKey } from '@/app/layout/sidebar/nav-config';
import { TopbarIsland } from '@/app/layout/topbar/topbar-island';
import { useT } from '@/shared/i18n/provider';
import { useLocation } from '@tanstack/react-router';

export function Topbar() {
  const t = useT();
  const { pathname } = useLocation();
  const titleKey = pageTitleKey(pathname);

  return (
    <header
      data-tauri-drag-region
      className="relative z-20 flex h-14 shrink-0 items-center justify-between bg-background pl-6"
    >
      <h1 className="text-sm font-medium">{titleKey ? t(titleKey) : ""}</h1>
      <TopbarIsland />
    </header>
  );
}
