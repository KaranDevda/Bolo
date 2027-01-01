import { createContext, type ReactNode, useContext, useEffect, useSyncExternalStore } from "react";
import { createRoot } from "react-dom/client";
import brand from "../../../brand.json";
import { type Client, connect, inApp } from "./client.ts";
import type { Settings } from "./generated/Settings";

const Context = createContext<Client | null>(null);

export function useClient(): Client {
  const client = useContext(Context);
  if (!client) throw new Error("no core client");
  return client;
}
export function useView() {
  const client = useClient();
  return useSyncExternalStore(client.watch, client.get);
}
export const Core = Context.Provider;

function useMedia(query: string) {
  const list = matchMedia(query);
  return useSyncExternalStore(
    (fn) => {
      list.addEventListener("change", fn);
      return () => list.removeEventListener("change", fn);
    },
    () => list.matches,
  );
}

/** Applies theme and motion to the page. Returns whether motion is reduced. */
export function useAppearance({ theme, motion }: Settings) {
  const systemDark = useMedia("(prefers-color-scheme: dark)");
  const systemReduced = useMedia("(prefers-reduced-motion: reduce)");
  const dark = theme === "dark" || (theme === "system" && systemDark);
  const reduced = motion === "reduced" || (motion === "system" && systemReduced);
  useEffect(() => {
    document.documentElement.dataset.theme = dark ? "dark" : "light";
    document.documentElement.dataset.motion = reduced ? "reduced" : "full";
  }, [dark, reduced]);
  return { dark, reduced };
}

/** Starts a window. Outside the app there is no core, so nothing pretends to be live. */
export async function mount(app: ReactNode, outsideApp?: () => Promise<ReactNode>) {
  document.title = brand.displayName;
  const root = createRoot(document.getElementById("root")!);
  if (inApp) {
    const client = await connect();
    root.render(<Core value={client}>{app}</Core>);
  } else {
    root.render((await outsideApp?.()) ?? <p>Open this from the {brand.displayName} app.</p>);
  }
}
