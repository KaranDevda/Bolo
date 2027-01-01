import { lazy, Suspense, useState } from "react";
import brand from "../../../brand.json";
import { useAppearance, useClient, useView } from "../core/react.tsx";
import { busy } from "../core/store.ts";
import { Icon, type IconName } from "../design/Icon.tsx";
import { Apps } from "./Apps.tsx";
import { History } from "./History.tsx";
import { Home } from "./Home.tsx";
import { Personal } from "./Personal.tsx";
import { SettingsPage } from "./SettingsPage.tsx";
import { Voice } from "./Voice.tsx";
import "./main.css";

const Playground = import.meta.env.DEV ? lazy(() => import("../playground/Playground.tsx")) : null;
const pages: [name: string, icon: IconName][] = [
  ["Home", "home"],
  ["Apps", "apps"],
  ["History", "history"],
  ["Voice Studio", "mic"],
  ["Personal", "person"],
  ["Settings", "sliders"],
  ...(Playground ? [["Playground", "flask"] as [string, IconName]] : []),
];

export function App({ start = "Home" }: { start?: string }) {
  const [page, setPage] = useState<string>(start);
  const view = useView();
  const { simulated } = useClient();
  const { reduced } = useAppearance(view.settings);
  return (
    <div className="app">
      {/* The sky moves only while something is happening. */}
      <div className="sky" data-busy={busy(view.state)} aria-hidden="true"><i /><i /><i /></div>
      <nav aria-label="Main">
        <p className="wordmark">{brand.wordmark}</p>
        {pages.map(([name, icon]) => (
          <button
            key={name}
            type="button"
            className="plain"
            aria-current={name === page ? "page" : undefined}
            onClick={() => setPage(name)}
          >
            <Icon name={icon} />{name}
          </button>
        ))}
      </nav>
      <main key={page} data-page={page}>
        {simulated && <p className="tag simulated" role="note">Simulated. Nothing here is connected.</p>}
        {page === "Home" && <Home reduced={reduced} go={setPage} />}
        {page === "Apps" && <Apps />}
        {page === "History" && <History />}
        {page === "Voice Studio" && <Voice reduced={reduced} />}
        {page === "Personal" && <Personal />}
        {page === "Settings" && <SettingsPage />}
        {page === "Playground" && Playground && (
          <Suspense><Playground reduced={reduced} /></Suspense>
        )}
      </main>
    </div>
  );
}
