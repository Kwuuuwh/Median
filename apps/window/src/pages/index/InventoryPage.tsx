import { useT } from "@/shared/i18n/provider";

export function InventoryPage() {
  const t = useT();

  return (
    <div className="flex h-full w-full flex-col items-center justify-center gap-1 p-8">
      <h1 className="text-lg font-semibold">{t("nav.inventory")}</h1>
      <div className="max-w-md text-center text-sm text-muted-foreground">
        <h1>Hello inventory page!</h1>
      </div>
    </div>
  );
}
