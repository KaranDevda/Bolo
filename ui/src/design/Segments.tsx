import { type CSSProperties, useId } from "react";
import { Icon, type IconName } from "./Icon.tsx";

interface Props<T extends string> {
  legend: string;
  value: T;
  options: readonly (readonly [value: T, text: string, icon?: IconName])[];
  onChange(value: T): void;
}

/** A few choices of which exactly one holds. */
export function Segments<T extends string>({ legend, value, options, onChange }: Props<T>) {
  const name = useId();
  const at = options.findIndex(([id]) => id === value);
  return (
    <fieldset className="segments" style={{ "--count": options.length, "--at": at } as CSSProperties}>
      <legend>{legend}</legend>
      {options.map(([id, text, icon]) => (
        <label key={id}>
          <input type="radio" name={name} checked={id === value} onChange={() => onChange(id)} />
          <span>{icon && <Icon name={icon} />}{text}</span>
        </label>
      ))}
    </fieldset>
  );
}
