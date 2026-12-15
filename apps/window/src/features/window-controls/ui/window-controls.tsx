import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";

// "full" — minimize, maximize, close; "close" — только close (для небольших окон вроде лончера)
export function WindowControls({ variant = "full" }: { variant?: "full" | "close" }) {
  const appWindow = getCurrentWindow();

  const run = (action: Promise<void>) => {
    action.catch((error: unknown) => console.error("window control failed:", error));
  };

  return (
    <div className="flex items-center gap-0.5">
      {variant === "full" ? (
        <>
          <button
            type="button"
            aria-label="Minimize"
            onClick={() => run(appWindow.minimize())}
            className="flex size-6 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-surface-hover hover:text-foreground"
          >
            <Minus className="size-3.5" />
          </button>

          <button
            type="button"
            aria-label="Maximize"
            onClick={() => void appWindow.toggleMaximize()}
            className="flex size-6 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-surface-hover hover:text-foreground"
          >
            <Square className="size-3" />
          </button>
        </>
      ) : null}

      <button
        type="button"
        aria-label="Close"
        onClick={() => void appWindow.close()}
        className="flex size-6 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-destructive/15 hover:text-destructive"
      >
        <X className="size-3.5" />
      </button>
    </div>
  );
}
