import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { mount, useAppearance, useClient, useView } from "../core/react.tsx";
import "../design/base.css";
import { Companion } from "./Companion.tsx";

/** Room for the shadow and the ends of the headline. */
const MARGIN = 12;
/** The window shrinks only after the plate has finished shrinking. */
const SETTLE = 360;

function CompanionWindow() {
  const { actions } = useClient();
  const { reduced } = useAppearance(useView().settings);
  const [docked, setDocked] = useState(true);
  const frame = useRef<HTMLDivElement>(null);
  useEffect(() => actions.watchDocked(setDocked), [actions]);
  // The window is exactly as big as what it shows, so it never blocks clicks beside it.
  useLayoutEffect(() => {
    let [width, height, timer] = [0, 0, 0];
    const fit = new ResizeObserver(([entry]) => {
      const box = entry?.borderBoxSize[0];
      if (!box) return;
      const [w, h] = [Math.ceil(box.inlineSize), Math.ceil(box.blockSize)];
      clearTimeout(timer);
      // Grows at once in both directions, so nothing is ever cut off.
      actions.resizeCompanion(Math.max(w, width), Math.max(h, height));
      if (w < width || h < height) timer = window.setTimeout(() => actions.resizeCompanion(w, h), SETTLE);
      [width, height] = [w, h];
    });
    fit.observe(frame.current!);
    return () => {
      clearTimeout(timer);
      fit.disconnect();
    };
  }, [actions]);
  return (
    <div
      ref={frame}
      style={{ width: "max-content", margin: "0 auto", padding: MARGIN, paddingTop: docked ? 0 : MARGIN }}
    >
      <Companion reduced={reduced} docked={docked} />
    </div>
  );
}

void mount(<CompanionWindow />);
