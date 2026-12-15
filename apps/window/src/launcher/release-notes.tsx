import { useT } from "@/shared/i18n/provider";

export function ReleaseNotes({ notes }: { notes: string[] }) {
  const t = useT();
  if (notes.length === 0) return null;

  return (
    <div className="rounded-lg border border-border/60 px-4 py-3">
      <p className="text-xs font-medium tracking-wide text-muted-foreground uppercase">
        {t("launcher.whatsNew")}
      </p>
      <ul className="mt-2 space-y-1 text-sm">
        {notes.slice(0, 5).map((note) => (
          <li key={note} className="truncate">
            {note}
          </li>
        ))}
      </ul>
    </div>
  );
}
