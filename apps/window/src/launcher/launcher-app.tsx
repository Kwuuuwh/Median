import "@/style.css";

import { StrictMode } from "react";

import { createRoot } from "react-dom/client";

import { WindowControls } from "@/features/window-controls";
import { I18nProvider } from "@/shared/i18n/provider";

import { StepsView } from "./progress";
import { ReleaseNotes } from "./release-notes";
import { StartFailed } from "./start-failed";
import { type GateState, useUpdateGate } from "./update-gate";

function LauncherShell({ gate }: { gate: GateState }) {
  return (
    <div className="flex h-screen flex-col bg-background text-foreground">
      <header
        data-tauri-drag-region
        className="flex h-10 shrink-0 items-center justify-between px-4"
      >
        <span className="text-sm font-semibold tracking-wide">Median</span>
        <div className="flex items-center gap-3">
          {gate.build ? (
            <span className="text-xs text-muted-foreground">{gate.build.display}</span>
          ) : null}
          <WindowControls variant="close" />
        </div>
      </header>

      <main className="flex flex-1 flex-col justify-center px-6 pb-8">
        {gate.phase === "failed" ? (
          <StartFailed
            message={gate.error ?? ""}
            onRetry={gate.retry}
            onContinue={gate.continueWithoutUpdate}
          />
        ) : (
          <div className="space-y-5">
            <StepsView gate={gate} />
            {gate.manifest && gate.phase !== "checking" ? (
              <ReleaseNotes notes={gate.manifest.notes} />
            ) : null}
          </div>
        )}
      </main>
    </div>
  );
}

function LauncherRoot() {
  const gate = useUpdateGate();

  return (
    <I18nProvider locale={gate.locale}>
      <LauncherShell gate={gate} />
    </I18nProvider>
  );
}

const root = document.getElementById("root");
if (!root) throw new Error("launcher.html has no #root");

createRoot(root).render(
  <StrictMode>
    <LauncherRoot />
  </StrictMode>,
);
