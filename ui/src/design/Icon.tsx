const paths = {
  home: "M2.5 7 8 2.5 13.5 7v6H10V9.5H6V13H2.5Z",
  apps: "M2.5 2.5h4v4h-4ZM9.5 2.5h4v4h-4ZM2.5 9.5h4v4h-4ZM9.5 9.5h4v4h-4Z",
  history: "M2.5 8A5.5 5.5 0 1 0 4.2 4M2.5 2.5V5H5M8 5v3.2l2.2 1.3",
  mic: "M8 1.8a2 2 0 0 1 2 2v4a2 2 0 0 1-4 0v-4a2 2 0 0 1 2-2ZM3.5 7.8a4.5 4.5 0 0 0 9 0M8 12.3v2",
  person: "M8 8a2.7 2.7 0 1 0 0-5.4A2.7 2.7 0 0 0 8 8ZM2.8 13.6c.6-2.3 2.6-3.6 5.2-3.6s4.6 1.3 5.2 3.6",
  sliders: "M2.5 4.5H9M12.5 4.5h1M2.5 11.5h1M7 11.5h6.5M10.8 6.2a1.7 1.7 0 1 0 0-3.4 1.7 1.7 0 0 0 0 3.4ZM5.2 13.2a1.7 1.7 0 1 0 0-3.4 1.7 1.7 0 0 0 0 3.4Z",
  flask: "M6 2.5h4M6.8 2.5v4L3 12.4c-.4.7 0 1.1.7 1.1h8.6c.7 0 1.1-.4.7-1.1L9.2 6.5v-4M5 10h6",
  chevron: "M4 6l4 4 4-4",
  stop: "M4.5 4.5h7v7h-7Z",
  pause: "M5.8 4v8M10.2 4v8",
  play: "M5.5 3.5v9l7-4.5Z",
  copy: "M5.5 5.5h8v8h-8ZM10.5 5.5v-3h-8v8h3",
  check: "M3 8.5 6.5 12 13 4.5",
  close: "M4 4l8 8M12 4l-8 8",
  pencil: "M3 13l.6-2.8L10.8 3l2.2 2.2-7.2 7.2ZM9.3 4.5l2.2 2.2",
  unseen: "M1.5 8S4 3.8 8 3.8 14.5 8 14.5 8 12 12.2 8 12.2 1.5 8 1.5 8ZM2.5 13.5l11-11",
  sound: "M2.5 6.2v3.6H5L8.5 13V3L5 6.2ZM11 6a3 3 0 0 1 0 4M12.8 4.2a5.5 5.5 0 0 1 0 7.6",
  muted: "M2.5 6.2v3.6H5L8.5 13V3L5 6.2ZM11 6.3l3.2 3.4M14.2 6.3 11 9.7",
  search: "M7 11.5a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9ZM10.4 10.4l3.1 3.1",
  send: "M8 13V3M4 7l4-4 4 4",
  act: "M8 2l1.5 4.5L14 8 9.5 9.5 8 14 6.50 9.50 2 8l4.50-1.50Z",
  write: "M6 2.50h1.20L8 3.30l.8-.8H10M6 13.50h1.20l.8-.8.8.8H10M8 3.30v9.40",
  file: "M4 2h5l3 3v9H4ZM9 2v3h3",
  mail: "M2 3.50h12v9H2ZM2 4.50l6 4.50 6-4.50",
  chat: "M2.50 3h11v8H7l-3 2.50V11H2.50Z",
  calendar: "M2.50 3.50h11v10h-11ZM2.50 6.50h11M5.50 2v3M10.50 2v3",
  globe: "M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12ZM2 8h12M8 2c2 2 2.50 4 2.50 6S10 12 8 14C6 12 5.50 10 5.50 8S6 4 8 2Z",
  code: "M5.50 4.50 2 8l3.50 3.50M10.50 4.50 14 8l-3.50 3.50",
} as const;

export type IconName = keyof typeof paths;

/** Decoration only: the words beside it, or the button's label, carry the meaning. */
export const Icon = ({ name }: { name: IconName }) => (
  <svg className="icon" viewBox="0 0 16 16" aria-hidden="true"><path d={paths[name]} /></svg>
);
