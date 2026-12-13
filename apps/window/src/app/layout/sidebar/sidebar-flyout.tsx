export function SidebarFlyout({ label }: { label: string }) {
  return (
    <div className="pointer-events-none absolute top-1/2 left-full z-50 -translate-y-1/2 pl-2 opacity-0 transition-opacity group-hover:opacity-100">
      <div className="whitespace-nowrap rounded-xl border border-border bg-popover/95 px-3 py-1.5 text-xs font-medium text-foreground shadow-xl backdrop-blur-md">
        {label}
      </div>
    </div>
  );
}
