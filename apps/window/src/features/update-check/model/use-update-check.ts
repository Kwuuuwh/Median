import { useCallback, useEffect, useState } from "react";

import { useSettings } from "@/entities/settings";
import { commands, events, unwrap } from "@/shared/api/ipc";
import type { ReleaseManifest } from "@/shared/ipc/bindings";

export type UpdateCheckPhase =
  "idle" | "checking" | "upToDate" | "available" | "downloading" | "installing" | "failed";

export interface UpdateCheckState {
  phase: UpdateCheckPhase;
  manifest: ReleaseManifest | null;
  received: number;
  total: number;
  error: string | null;
  check: () => void;
  download: () => void;
}

export function useUpdateCheck(): UpdateCheckState {
  const { data: snapshot } = useSettings();
  const channel = snapshot.effectiveChannel;
  const [phase, setPhase] = useState<UpdateCheckPhase>("idle");
  const [manifest, setManifest] = useState<ReleaseManifest | null>(null);
  const [received, setReceived] = useState(0);
  const [total, setTotal] = useState(0);
  const [error, setError] = useState<string | null>(null);

  const fail = useCallback((error: unknown) => {
    setPhase("failed");
    setError(error instanceof Error ? error.message : String(error));
  }, []);

  useEffect(() => {
    const unlisteners: Array<() => void> = [];

    void (async () => {
      unlisteners.push(
        await events.updateProgress.listen((event) => {
          setPhase("downloading");
          setReceived(event.payload.received);
          setTotal(event.payload.total);
        }),
      );
      unlisteners.push(
        await events.updateStaged.listen(() => {
          setPhase("installing");
          void unwrap(commands.applyUpdate()).catch((error) => fail(error));
        }),
      );
      unlisteners.push(
        await events.updateFailed.listen((event) => {
          fail(new Error(event.payload.message));
        }),
      );
    })();

    return () => {
      unlisteners.forEach((unlisten) => void unlisten());
    };
  }, [fail]);

  async function check() {
    setPhase("checking");
    setError(null);
    try {
      const result = await unwrap(commands.checkUpdate(channel));
      if (!result.manifest) {
        setManifest(null);
        setPhase("upToDate");
        return;
      }
      setManifest(result.manifest);
      setPhase("available");
    } catch (error) {
      fail(error);
    }
  }

  async function download() {
    setError(null);
    try {
      // канал выбран пользователем — откат при смене канала разрешён
      await unwrap(commands.beginUpdate(channel, true));
      setPhase("downloading");
    } catch (error) {
      fail(error);
    }
  }

  return {
    phase,
    manifest,
    received,
    total,
    error,
    check: () => void check(),
    download: () => void download(),
  };
}
