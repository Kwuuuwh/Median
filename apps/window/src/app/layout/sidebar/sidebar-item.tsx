import { useT } from "@/shared/i18n/provider";
import { Link } from "@tanstack/react-router";

import type { NavItem } from "./nav-config";
import { SidebarFlyout } from "./sidebar-flyout";

interface Props {
  item: NavItem;
  collapsed: boolean;
}

export function SidebarItem({ item, collapsed }: Props) {
  const t = useT();
  const Icon = item.icon;

  return (
    <div className="group/item relative">
      <Link
        to={item.to}
        // group нужен, чтобы дети реагировали на статус active
        className="group flex h-9 w-full items-center overflow-hidden rounded-lg text-[13px] font-medium transition-colors text-muted-foreground hover:bg-surface-hover hover:text-foreground"
      >
        <span className="flex h-9 w-10 shrink-0 items-center justify-center">
          {/* Просто меняем цвет иконки, никаких фоновых квадратов */}
          <Icon className="size-4.5 transition-colors duration-200 group-data-[status=active]:text-primary" />
        </span>

        {!collapsed && (
          <span className="truncate pr-2.5 text-left transition-colors duration-200 group-data-[status=active]:text-foreground group-data-[status=active]:font-semibold">
            {t(item.labelKey)}
          </span>
        )}
      </Link>

      {collapsed && <SidebarFlyout label={t(item.labelKey)} />}
    </div>
  );
}
