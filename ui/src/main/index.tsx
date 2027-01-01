import { mount } from "../core/react.tsx";
import "../design/base.css";
import { App } from "./App.tsx";

void mount(
  <App />,
  // The Playground also runs in a browser, where there is no core to talk to.
  import.meta.env.DEV ? async () => (await import("../playground/standalone.tsx")).standalone() : undefined,
);
