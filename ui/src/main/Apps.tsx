import { useEffect, useState } from "react";
import listed from "../../../adapters/apps.json";
import type { AppInfo } from "../core/client.ts";
import { useClient, useView } from "../core/react.tsx";
import { busy } from "../core/store.ts";
import { Icon } from "../design/Icon.tsx";
import { Switch } from "./Switch.tsx";

export function Apps() {
  const { actions } = useClient();
  const view = useView();
  const { settings } = view;
  const [found, setFound] = useState<AppInfo[] | null>(null);
  const [tried, setTried] = useState<string | null>(null);
  // Looks again after each turn, because a turn may have started an app.
  const working = busy(view.state);
  useEffect(() => {
    if (!working) void actions.apps().then(setFound);
  }, [actions, working]);

  const allow = (id: string, on: boolean) => {
    const others = settings.blocked_apps.filter((b) => b !== id);
    actions.changeSettings({ ...settings, blocked_apps: on ? others : [...others, id] });
  };

  return (
    <>
      <header>
        <h1>Apps</h1>
        <p className="quiet">Any installed app can be opened by voice, except password managers. These are the ones it will learn to work inside.</p>
      </header>
      <ul className="tiles">
        {listed.map(({ bundleId, name, later }) => {
          const app = found?.find((a) => a.bundleId === bundleId);
          const allowed = !settings.blocked_apps.includes(bundleId);
          return (
            <li key={bundleId} className="sheet tile">
              <div className="heading">
                {app?.icon ? <img src={app.icon} alt="" width={48} height={48} /> : <span className="letter" aria-hidden="true">{name[0]}</span>}
                <span className="tag" data-tone={app?.running ? "good" : undefined}>
                  {!app ? "Looking" : !app.installed ? "Not installed" : app.running ? "Running" : "Installed"}
                </span>
              </div>
              <h2>{name}</h2>
              <dl>
                <dt>Works now</dt><dd>Open it and check that it's in front</dd>
                <dt>Not yet</dt><dd className="quiet">{later}</dd>
              </dl>
              <Switch label="Allowed to open" on={allowed} disabled={!app?.installed} onChange={(on) => allow(bundleId, on)} />
              <button
                type="button"
                disabled={!app?.installed || working}
                onClick={() => {
                  setTried(bundleId);
                  actions.ask(`Open ${name}`);
                }}
              >
                Test it
              </button>
              <p className="label result" role="status">{tried === bundleId && !working && view.reply}</p>
            </li>
          );
        })}
      </ul>
      <p className="quiet note"><Icon name="unseen" />It can't read or click inside any app yet, so there is nothing to connect or disconnect.</p>
    </>
  );
}
