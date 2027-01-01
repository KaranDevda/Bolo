import type { AudioDevices } from "./generated/AudioDevices";
import type { CoreEvent } from "./generated/CoreEvent";
import type { LevelSource } from "./generated/LevelSource";
import type { Settings } from "./generated/Settings";
import type { Snapshot } from "./generated/Snapshot";
import { apply, fromSnapshot, initial, type View } from "./store.ts";

export interface Shell {
  talkKey: string;
  stopKey: string;
  modeKey: string;
  unavailableKeys: string[];
  version: string;
}

/** One app from adapters/apps.json, as found on this Mac. */
export interface AppInfo {
  bundleId: string;
  installed: boolean;
  running: boolean;
  icon: string | null;
}

/** What the interface can ask of the core. */
export interface Actions {
  talk(): void;
  release(): void;
  stop(): void;
  dismiss(): void;
  /** A typed request, treated like a spoken one. */
  ask(text: string): void;
  sampleVoice(): void;
  copyText(text: string): Promise<void>;
  apps(): Promise<AppInfo[]>;
  changeSettings(s: Settings): void;
  devices(): Promise<AudioDevices>;
  openMicrophoneSettings(): void;
  showMain(): void;
  resizeCompanion(width: number, height: number): void;
  /** Reports whether the companion is hanging from the menu bar. */
  watchDocked(fn: (docked: boolean) => void): () => void;
}

/** Holds the latest view. Levels bypass it, because they change sixty times a second. */
export class Client {
  private view: View = initial;
  private watchers = new Set<() => void>();
  private meters = new Set<(source: LevelSource, rms: number) => void>();

  constructor(
    readonly actions: Actions,
    readonly shell: Shell,
    /** True only in the Design Playground. */
    readonly simulated: boolean,
  ) {}

  get = () => this.view;
  watch = (fn: () => void) => {
    this.watchers.add(fn);
    return () => void this.watchers.delete(fn);
  };
  onLevel = (fn: (source: LevelSource, rms: number) => void) => {
    this.meters.add(fn);
    return () => void this.meters.delete(fn);
  };
  set(view: View) {
    this.view = view;
    this.watchers.forEach((fn) => fn());
  }
  receive(e: CoreEvent) {
    if (e.type === "level") this.meters.forEach((fn) => fn(e.source, e.value));
    else this.set(apply(this.view, e));
  }
}

export const inApp = "__TAURI_INTERNALS__" in globalThis;

/** Connects to the running core. */
export async function connect(): Promise<Client> {
  const [{ invoke }, { listen }] = await Promise.all([
    import("@tauri-apps/api/core"),
    import("@tauri-apps/api/event"),
  ]);
  const send = (command: string, args?: Record<string, unknown>) => void invoke(command, args);
  const client = new Client(
    {
      talk: () => send("talk"),
      release: () => send("release"),
      stop: () => send("stop"),
      dismiss: () => send("dismiss"),
      ask: (text) => send("ask", { text }),
      sampleVoice: () => send("sample_voice"),
      copyText: (text) => invoke<void>("copy_text", { text }),
      apps: () => invoke<AppInfo[]>("apps"),
      changeSettings: (settings) => send("change_settings", { settings }),
      devices: () => invoke<AudioDevices>("audio_devices"),
      openMicrophoneSettings: () => send("open_microphone_settings"),
      showMain: () => send("show_main"),
      resizeCompanion: (width, height) => send("resize_companion", { width, height }),
      watchDocked: (fn) => {
        const off = listen<boolean>("companion-docked", ({ payload }) => fn(payload));
        return () => void off.then((stop) => stop());
      },
    },
    await invoke<Shell>("shell"),
    false,
  );
  // Events that arrive while the snapshot is on its way are replayed on top of it. Every event
  // carries whole values, so applying one twice is harmless, apart from timings.
  const early: CoreEvent[] = [];
  let ready = false;
  await listen<CoreEvent>("core", ({ payload }) => {
    if (ready) client.receive(payload);
    else early.push(payload);
  });
  client.set(fromSnapshot(await invoke<Snapshot>("snapshot")));
  ready = true;
  early.filter((e) => e.type !== "timing").forEach((e) => client.receive(e));
  return client;
}
