import { useT } from "@/shared/i18n/provider";
import { formatBytes } from "@/shared/lib/format";
import { Button } from "@/shared/ui/button";

import type { UpdateCheckState } from "../model/use-update-check";

export function UpdateCheck({ state }: { state: UpdateCheckState }) {
  const t = useT();
  const { phase, manifest, received, total, error } = state;
  const percent = total > 0 ? Math.min(100, Math.round((received / total) * 100)) : 0;

  const status: Partial<Record<UpdateCheckState["phase"], string>> = {
    checking: t("about.checking"),
    upToDate: t("about.upToDate"),
    downloading: t("about.downloading"),
    installing: t("about.installing"),
    failed: t("about.failed"),
  };

  return (
    <div className="flex flex-col items-start gap-2">
      <div className="flex items-center gap-3">
        <Button
          size="sm"
          variant="outline"
          onClick={state.check}
          disabled={phase === "checking" || phase === "downloading" || phase === "installing"}
        >
          {t("about.checkUpdates")}
        </Button>
        {status[phase] ? (
          <span className="text-xs text-muted-foreground">{status[phase]}</span>
        ) : null}
        {phase === "available" && manifest ? (
          <Button size="sm" onClick={state.download}>
            {t("about.download")} — r{manifest.r}
          </Button>
        ) : null}
      </div>

      {phase === "downloading" && total > 0 ? (
        <div className="w-64">
          <div className="h-1 overflow-hidden rounded-full bg-surface-hover">
            <div
              className="h-full bg-primary transition-[width] duration-200"
              style={{ width: `${percent}%` }}
            />
          </div>
          <p className="mt-1 text-xs text-muted-foreground">
            {formatBytes(received)} / {formatBytes(total)} · {percent}%
          </p>
        </div>
      ) : null}

      {phase === "failed" && error ? (
        <p className="max-w-md text-xs break-words text-destructive">{error}</p>
      ) : null}
    </div>
  );
}
