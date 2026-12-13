import { useEffect } from 'react';

import { useT } from '@/shared/i18n/provider';
import { Button } from '@/shared/ui/button';
import {
  type ErrorComponentProps,
  useRouter,
} from '@tanstack/react-router';

export function RootErrorComponent({ error, reset }: ErrorComponentProps) {
  const t = useT();
  const router = useRouter();

  useEffect(() => {
    console.error(error);
  }, [error]);

  // Безопасно извлекаем сообщение об ошибке
  const errorMessage = error instanceof Error ? error.message : String(error);

  return (
    <div className="flex h-screen flex-col items-center justify-center gap-4 p-8 text-center">
      <h1 className="text-lg font-semibold">{t("errors.title")}</h1>
      <pre className="max-w-lg overflow-auto rounded-lg bg-card p-4 text-left text-xs text-muted-foreground">
        {errorMessage}
      </pre>
      <div className="flex gap-2">
        <Button
          onClick={() => {
            void router.invalidate();
            reset();
          }}
        >
          {t("errors.retry")}
        </Button>
        <Button
          variant="ghost"
          onClick={() => void router.navigate({ to: "/" })}
        >
          {t("errors.backHome")}
        </Button>
      </div>
    </div>
  );
}
