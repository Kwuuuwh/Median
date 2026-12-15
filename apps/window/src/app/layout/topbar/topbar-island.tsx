import { WindowControls } from "@/features/window-controls";

export function TopbarIsland() {
  return (
    <div className="flex items-center gap-1 self-start rounded-bl-xl border-b border-l border-border bg-card/85 px-2 py-1.5 shadow-sm backdrop-blur-md">
      <WindowControls />
    </div>
  );
}
