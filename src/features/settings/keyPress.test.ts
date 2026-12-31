import * as fc from "fast-check";
import { expect, test } from "vitest";
import { type PressedKey, readKeyPress } from "./keyPress";

const modifierCodes = ["Control", "Alt", "Shift", "Meta"].flatMap((key) =>
  ["", "Left", "Right"].map((side) => ({ key, code: key + side })),
);

const press = fc
  .record({
    ctrlKey: fc.boolean(),
    altKey: fc.boolean(),
    shiftKey: fc.boolean(),
    metaKey: fc.boolean(),
    repeat: fc.boolean(),
    position: fc.oneof(
      fc
        .constantFrom(..."abcdefghijklmnopqrstuvwxyz")
        .map((key) => ({ key, code: `Key${key.toUpperCase()}` })),
      fc.constantFrom(..."0123456789").map((key) => ({ key, code: `Digit${key}` })),
      fc.constantFrom({ key: "?", code: "Slash" }, { key: ".", code: "Period" }),
      fc.constant({ key: "Tab", code: "Tab" }),
      fc.constant({ key: "Escape", code: "Escape" }),
      fc.constantFrom(...modifierCodes),
      fc.constant({ key: "k", code: "" }),
    ),
  })
  .map(({ position, ...flags }) => ({ ...flags, ...position }));

function heldModifiers(event: PressedKey) {
  const held = {
    control: event.ctrlKey,
    alt: event.altKey,
    shift: event.shiftKey,
    meta: event.metaKey,
  };
  return Object.entries(held)
    .filter(([, down]) => down)
    .map(([name]) => name);
}

test("the outcome follows the order of the rules", () => {
  const plain = { ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, repeat: false };
  const escKey = { ...plain, key: "Escape", code: "Escape" };
  return fc.assert(
    fc.property(press, (event) => {
      const modifiers = heldModifiers(event);
      const rules = [
        [event.key === "Tab" && modifiers.every((name) => name === "shift"), "passThrough"],
        [event.key === "Escape", "cancel"],
        [modifiers.length === 0, "ignore"],
        [event.code === "", "ignore"],
        [event.repeat, "ignore"],
        [modifierCodes.some(({ code }) => code === event.code), "ignore"],
        [true, "record"],
      ] as const;
      expect(readKeyPress(event).kind).toBe(rules.find(([matches]) => matches)?.[1]);
    }),
    {
      examples: [[escKey], [{ ...plain, key: "Tab", code: "Tab" }], [{ ...escKey, repeat: true }]],
    },
  );
});

test("a recorded press reports the held modifiers in fixed order and the code unchanged", () => {
  return fc.assert(
    fc.property(press, (event) => {
      const outcome = readKeyPress(event);
      if (outcome.kind === "record") {
        expect(outcome.keys).toEqual({ modifiers: heldModifiers(event), code: event.code });
      }
    }),
  );
});
