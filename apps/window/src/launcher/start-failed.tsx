import { AlertTriangle } from "lucide-react";

import { useT } from "@/shared/i18n/provider";
import { Button } from "@/shared/ui/button";

export function StartFailed({
  message,
  onRetry,
  onContinue,
}: {
  message: string;
  onRetry: () => void;
  onContinue: () => void;
}) {
  const t = useT();

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-2 text-sm font-medium text-destructive">
        <AlertTriangle className="size-4" />
        <span>{t("launcher.failed.title")}</span>
      </div>
      <p className="text-sm break-words-word text-muted-foreground">
        {message}
      </p>
      <div className="flex gap-2">
        <Button size="sm" onClick={onRetry}>
          {t("launcher.failed.retry")}
        </Button>
        <Button size="sm" variant="outline" onClick={onContinue}>
          {t("launcher.failed.continue")}
        </Button>
      </div>
    </div>
  );
}
