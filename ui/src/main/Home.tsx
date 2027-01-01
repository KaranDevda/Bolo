import { useLayoutEffect, useRef, useState } from "react";
import { Steps } from "../companion/Steps.tsx";
import { TalkButton } from "../companion/TalkButton.tsx";
import { canStop, caption, heading } from "../companion/words.ts";
import { useClient, useView } from "../core/react.tsx";
import { Line } from "../line/Line.tsx";

const examples = [
  ["Open Finder", "English"],
  ["Finder kholo", "Hinglish"],
  ["फाइंडर खोलो", "Hindi"],
] as const;

export function Home({ reduced }: { reduced: boolean }) {
  const { actions, shell } = useClient();
  const view = useView();
  const stage = useRef<HTMLElement>(null);
  const [room, setRoom] = useState(680);
  // Drawn to fit rather than scaled, which would squash the strokes.
  useLayoutEffect(() => {
    const element = stage.current!;
    const measure = () => setRoom(element.clientWidth);
    // At once, so the first thing painted already fits.
    measure();
    const fit = new ResizeObserver(measure);
    fit.observe(element);
    return () => fit.disconnect();
  }, []);
  const earlier = view.history.filter((t) => t.turn !== view.turn).reverse();
  const quiet = view.state === "idle" && !view.transcript && !view.notice && view.speech.phase === "ready";
  return (
    <>
      <section ref={stage} className="stage" aria-label="Now">
        <p className="label quiet">{heading(view)}</p>
        <Line hero state={view.state} steps={view.task?.steps} reduced={reduced} width={room} height={104} strokes={37} />
        <h1 className="words">{quiet ? "Say what to open" : caption(view, shell.talkKey)}</h1>
        {view.problem && <p>{view.problem.fix}</p>}
        <div className="row">
          <TalkButton />
          {canStop(view) && <button type="button" className="stop" onClick={actions.stop}>Stop</button>}
          {view.problem?.code === "mic_silent" && (
            <button type="button" onClick={actions.openMicrophoneSettings}>Open microphone settings</button>
          )}
          {view.problem && <button type="button" onClick={actions.dismiss}>Dismiss</button>}
        </div>
        <p className="quiet">
          <kbd>{shell.talkKey}</kbd> held anywhere to talk, <kbd>{shell.stopKey}</kbd> to stop
        </p>
        {shell.unavailableKeys.length > 0 && (
          <p className="problem">
            {shell.unavailableKeys.join(" and ")} is taken by another app, so it won't work here. Quit
            that app and restart, or use the buttons.
          </p>
        )}
      </section>

      {view.transcript && view.settled && (
        <section>
          <h2>This turn</h2>
          <p className="words">“{view.transcript}”</p>
          {view.task && <Steps task={view.task} />}
          {view.reply && <p className="words">{view.reply}</p>}
        </section>
      )}

      {earlier.length > 0 ? (
        <section>
          <h2>Earlier</h2>
          <ul className="turns">
            {earlier.map((t) => (
              <li key={t.turn}>
                <p className="words">“{t.transcript}”</p>
                <p className="words quiet">{t.reply ?? "Stopped before an answer"}</p>
              </li>
            ))}
          </ul>
          <p className="label quiet">Kept until you quit, and never written to disk.</p>
        </section>
      ) : (
        !view.transcript && (
          <section>
            <h2>Try one of these</h2>
            <ul className="turns">
              {examples.map(([say, language]) => (
                <li key={say}>
                  <p>“{say}”</p>
                  <p className="quiet">{language}</p>
                </li>
              ))}
            </ul>
            <p className="quiet">It can only open apps so far, and it asks when a name isn't clear.</p>
          </section>
        )
      )}
    </>
  );
}
