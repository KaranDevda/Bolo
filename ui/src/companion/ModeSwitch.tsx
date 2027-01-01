import type { Mode } from "../core/generated/Mode";
import { useClient, useView } from "../core/react.tsx";
import { Segments } from "../design/Segments.tsx";

/** Agent treats words as a request. Dictation only writes them down. */
export function ModeSwitch() {
  const { actions } = useClient();
  const { settings } = useView();
  return (
    <Segments<Mode>
      legend="What talking does"
      value={settings.mode}
      options={[["agent", "Agent", "act"], ["dictation", "Dictation", "write"]]}
      onChange={(mode) => actions.changeSettings({ ...settings, mode })}
    />
  );
}
