import { lazy, Suspense, useState } from "react";
import brand from "../../../brand.json";
import { useAppearance, useClient, useView } from "../core/react.tsx";
import { Home } from "./Home.tsx";
import { SettingsPage } from "./SettingsPage.tsx";
import { Voice } from "./Voice.tsx";
import "./main.css";

const Playground = import.meta.env.DEV ? lazy(() => import("../playground/Playground.tsx")) : null;
const pages = ["Home", "Voice", "Settings", ...(Playground ? ["Playground"] : [])] as const;

export function App({ start = "Home" }: { start?: string }) {
  const [page, setPage] = useState<string>(start);
  const view = useView();
  const { simulated } = useClient();
  const { reduced } = useAppearance(view.settings);
  return (
    <div className="app">
      <nav aria-label="Main">
        <p className="wordmark">{brand.wordmark}</p>
        {pages.map((p) => (
          <button
            key={p}
            type="button"
            aria-current={p === page ? "page" : undefined}
            onClick={() => setPage(p)}
          >
            {p}
          </button>
        ))}
      </nav>
      <main key={page}>
        {simulated && <p className="banner" role="note">Simulated. Nothing here is connected.</p>}
        {page === "Home" && <Home reduced={reduced} />}
        {page === "Voice" && <Voice reduced={reduced} />}
        {page === "Settings" && <SettingsPage />}
        {page === "Playground" && Playground && (
          <Suspense><Playground reduced={reduced} /></Suspense>
        )}
      </main>
    </div>
  );
}
