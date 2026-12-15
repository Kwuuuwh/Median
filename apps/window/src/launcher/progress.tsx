import { Check, Loader2 } from "lucide-react";

import { useT } from "@/shared/i18n/provider";
import { formatBytes } from "@/shared/lib/format";

import type { GateState } from "./update-gate";

function StepIcon({ state }: { state: "done" | "active" | "idle" }) {
  if (state === "done") {
    return <Check className="size-4 shrink-0 text-primary" />;
  }
  if (state === "active") {
    return (
      <Loader2 className="size-4 shrink-0 animate-spin text-muted-foreground" />
    );
  }
  return (
    <span className="size-4 shrink-0 rounded-full border border-muted-foreground/30" />
  );
}

export function StepsView({ gate }: { gate: GateState }) {
  const t = useT();

  const current =
    gate.phase === "checking" ? 0 : gate.phase === "downloading" ? 1 : 2;
  const labels = [
    t("launcher.step.check"),
    gate.manifest
      ? `${t("launcher.step.download")} — r${gate.manifest.r}`
      : t("launcher.step.download"),
    t("launcher.step.install"),
  ];
  const states = labels.map((_, index) =>
    index < current ? "done" : index === current ? "active" : "idle",
  );

  const percent =
    gate.total > 0
      ? Math.min(100, Math.round((gate.received / gate.total) * 100))
      : 0;

  return (
    <ul className="space-y-3">
      {labels.map((label, index) => (
        <li key={label} className="flex items-center gap-3 text-sm">
          <StepIcon state={states[index]} />
          <span
            className={
              states[index] === "idle" ? "text-muted-foreground" : undefined
            }
          >
            {label}
          </span>
        </li>
      ))}

      {gate.phase === "downloading" && gate.total > 0 ? (
        <li className="pl-7">
          <div className="h-1 overflow-hidden rounded-full bg-surface-hover">
            <div
              className="h-full bg-primary transition-[width] duration-200"
              style={{ width: `${percent}%` }}
            />
          </div>
          <p className="mt-1.5 text-xs text-muted-foreground">
            {formatBytes(gate.received)} / {formatBytes(gate.total)} · {percent}
            %
          </p>
        </li>
      ) : null}
    </ul>
  );
}
