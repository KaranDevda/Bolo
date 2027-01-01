import type { SessionState } from "../core/generated/SessionState";
import { Core } from "../core/react.tsx";
import { App } from "../main/App.tsx";
import { simulatedClient } from "./simulated.ts";

/** For a browser during development: ?page=Home&state=listening&theme=dark&motion=reduced&mode=dictation */
export function standalone() {
  const ask = new URLSearchParams(location.search);
  const client = simulatedClient((ask.get("state") ?? "idle") as SessionState);
  const { settings } = client.get();
  client.receive({
    type: "settings",
    settings: {
      ...settings,
      theme: ask.get("theme") === "dark" ? "dark" : "light",
      motion: ask.get("motion") === "reduced" ? "reduced" : "full",
      mode: ask.get("mode") === "dictation" ? "dictation" : "agent",
      welcomed: ask.get("welcome") === null,
    },
  });
  return <Core value={client}><App start={ask.get("page") ?? "Playground"} /></Core>;
}
