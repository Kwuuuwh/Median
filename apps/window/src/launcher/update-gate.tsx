import { useCallback, useEffect, useRef, useState } from "react";

import { commands, events, unwrap } from "@/shared/api/ipc";
import type { Locale } from "@/shared/i18n/dict";
import type { BuildInfoSnapshot, ReleaseManifest } from "@/shared/ipc/bindings";

export type GatePhase = "checking" | "downloading" | "installing" | "failed";
export type GateArtifact = "app" | "collector";

export interface GateState {
  phase: GatePhase;
  locale: Locale;
  build: BuildInfoSnapshot | null;
  manifest: ReleaseManifest | null;
  artifact: GateArtifact | null;
  received: number;
  total: number;
  error: string | null;
  retry: () => Promise<void>;
  continueWithoutUpdate: () => void;
}

interface GateInternal {
  phase: GatePhase;
  locale: Locale;
  build: BuildInfoSnapshot | null;
  manifest: ReleaseManifest | null;
  artifact: GateArtifact | null;
  received: number;
  total: number;
  error: string | null;
}

const initialGate: GateInternal = {
  phase: "checking",
  locale: "ru",
  build: null,
  manifest: null,
  artifact: null,
  received: 0,
  total: 0,
  error: null,
};

export function useUpdateGate(): GateState {
  const [gate, setGate] = useState<GateInternal>(initialGate);
  const startedRef = useRef(false);
  const flowDoneRef = useRef(false);
  const finishedRef = useRef(false);
  const mainReadyRef = useRef(false);
  const [handoffSignal, setHandoffSignal] = useState(0);

  const fail = useCallback((error: unknown) => {
    const message = error instanceof Error ? error.message : String(error);
    setGate((previous) => ({
      ...previous,
      phase: "failed",
      error: message,
    }));
  }, []);

  const apply = useCallback(async () => {
    try {
      await unwrap(commands.applyUpdate());
    } catch (error) {
      fail(error);
    }
  }, [fail]);

  const handoff = useCallback(() => {
    flowDoneRef.current = true;
    setHandoffSignal((value) => value + 1);
  }, []);

  const run = useCallback(async () => {
    setGate((previous) => ({
      ...previous,
      phase: "checking",
      error: null,
    }));
    try {
      const snapshot = await commands.getSettings();
      const channel = snapshot.effectiveChannel;
      const build = await commands.getBuildInfo();

      setGate((previous) => ({
        ...previous,
        locale: snapshot.settings.language,
        build,
      }));

      void commands.prepareMain().catch(() => undefined);

      const pending = await unwrap(commands.getPendingUpdate());
      if (pending) {
        setGate((previous) => ({
          ...previous,
          manifest: pending,
          phase: "installing",
        }));
        await apply();
        return;
      }

      const check = await unwrap(commands.checkUpdate(channel));
      if (!check.manifest) {
        handoff();
        return;
      }

      setGate((previous) => ({
        ...previous,
        manifest: check.manifest,
        phase: "downloading",
      }));
      await unwrap(commands.beginUpdate(channel, true));
    } catch (error) {
      fail(error);
    }
  }, [apply, fail, handoff]);

  useEffect(() => {
    if (startedRef.current) return;
    startedRef.current = true;

    const unlisteners: Array<() => void> = [];

    void (async () => {
      unlisteners.push(
        await events.updateProgress.listen((event) => {
          setGate((previous) => ({
            ...previous,
            phase: "downloading",
            artifact: event.payload.artifact,
            received: event.payload.received,
            total: event.payload.total,
          }));
        }),
      );
      unlisteners.push(
        await events.updateStaged.listen((event) => {
          setGate((previous) => ({
            ...previous,
            manifest: event.payload.manifest,
            phase: "installing",
          }));
          void apply();
        }),
      );
      unlisteners.push(
        await events.updateFailed.listen((event) => {
          fail(new Error(event.payload.message));
        }),
      );
      unlisteners.push(
        await events.mainReady.listen(() => {
          mainReadyRef.current = true;
          setHandoffSignal((value) => value + 1);
        }),
      );

      await run();
    })();

    return () => {
      unlisteners.forEach((unlisten) => void unlisten());
    };
  }, [run, apply, fail]);

  useEffect(() => {
    if (!handoffSignal || finishedRef.current) return;

    const finish = () => {
      if (finishedRef.current) return;
      finishedRef.current = true;
      void unwrap(commands.finishLaunch()).catch(() => undefined);
    };

    if (mainReadyRef.current) {
      finish();
      return;
    }
    const timer = setTimeout(finish, 4000);
    return () => clearTimeout(timer);
  }, [handoffSignal]);

  const retry = useCallback(async () => {
    flowDoneRef.current = false;
    finishedRef.current = false;
    try {
      const snapshot = await commands.getSettings();
      setGate((previous) => ({
        ...previous,
        locale: snapshot.settings.language,
      }));
    } catch {}
    await run();
  }, [run]);

  const continueWithoutUpdate = useCallback(() => {
    handoff();
  }, [handoff]);

  return {
    ...gate,
    retry,
    continueWithoutUpdate,
  };
}
