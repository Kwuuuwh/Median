import { ArrowLeftToLine, ArrowRightToLine } from "lucide-react";

import { cn } from "@/shared/lib/cn";
import { useUiStore } from "@/shared/store/ui-store";

export function SidebarHeader() {
  const collapsed = useUiStore((state) => state.sidebarCollapsed);
  const toggleSidebar = useUiStore((state) => state.toggleSidebar);

  return (
    <div className="relative flex h-14 shrink-0 items-center border-b border-border px-2">
      <div className="pointer-events-none flex items-center overflow-hidden">
        <div className="flex size-9 shrink-0 items-center justify-center">
          <img
            src="/logo.svg"
            alt="Median"
            width={24}
            height={24}
            draggable={false}
            className="size-6 shrink-0 rounded-[5px] select-none"
          />
        </div>
        <span
          className={cn(
            "truncate pl-0.5 text-xs font-semibold tracking-wider uppercase transition-opacity duration-150",
            collapsed ? "w-0 opacity-0" : "opacity-100",
          )}
        >
          Median
        </span>
      </div>

      <button
        type="button"
        onClick={toggleSidebar}
        aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"}
        className="absolute top-1/2 -right-3.5 z-40 flex size-7 -translate-y-1/2 items-center justify-center rounded-lg border border-border bg-card text-muted-foreground shadow-md transition-colors hover:border-border hover:text-foreground"
      >
        {collapsed ? (
          <ArrowRightToLine className="size-3.5" />
        ) : (
          <ArrowLeftToLine className="size-3.5" />
        )}
      </button>
    </div>
  );
}
