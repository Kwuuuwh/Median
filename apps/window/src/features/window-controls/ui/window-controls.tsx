import {
  Minus,
  Square,
  X,
} from 'lucide-react';

import { getCurrentWindow } from '@tauri-apps/api/window';

export function WindowControls() {
  const appWindow = getCurrentWindow();

  return (
    <div className="flex items-center gap-0.5">
      <button
        type="button"
        aria-label="Minimize"
        onClick={() => void appWindow.minimize()}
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
