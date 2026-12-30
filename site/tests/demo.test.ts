import assert from "node:assert/strict";
import test from "node:test";
import { setupDemo } from "../src/demo.ts";
import { catalogs } from "../src/locales/index.ts";

function bell(textContent: string) {
  const count = { textContent };
  const tray = {
    seen: false,
    classList: {
      toggle(name: string, value: boolean) {
        assert.equal(name, "seen");
        tray.seen = value;
      },
    },
  };
  return { "[data-count]": count, "[data-tray]": tray };
}

for (const [locale, { demo }] of Object.entries(catalogs)) {
  test(`count demo in ${locale} leaves the hero bell alone`, (t) => {
    const icons = ["pull-request", "pull-request", "reply", "pull-request"];
    const buttons = demo.steps.map(({ heading, message, detail }, index) => ({
      dataset: { src: `/notifications/${icons[index]}.svg`, title: heading, body: message },
      querySelector: (selector: string) =>
        selector === "template"
          ? { content: { cloneNode: (deep: boolean) => deep && detail } }
          : null,
      attributes: new Map<string, string>(),
      setAttribute(name: string, value: string) {
        this.attributes.set(name, value);
      },
      click: () => {},
      addEventListener(type: string, listener: () => void) {
        if (type === "click") this.click = listener;
      },
    }));
    const nodes = {
      ...bell("3"),
      "[data-icon]": { src: "" },
      "[data-heading]": { textContent: "" },
      "[data-message]": { textContent: "" },
      "[data-detail]": {
        textContent: "",
        replaceChildren(text: string) {
          this.textContent = text;
        },
      },
    };
    const hero = bell("6");
    Reflect.set(globalThis, "document", { querySelector: (key: keyof typeof hero) => hero[key] });
    t.after(() => {
      Reflect.deleteProperty(globalThis, "document");
    });
    setupDemo({
      querySelector: (key: keyof typeof nodes) => nodes[key],
      querySelectorAll: (selector: string) => (selector === "button[data-example]" ? buttons : []),
    } as unknown as HTMLElement);

    for (const step of [1, 2, 3, 4, 1, 4, 3, 2]) {
      const index = step - 1;
      const expected = demo.steps[index];
      buttons[index].click();
      assert.deepEqual(
        buttons.map((button) => button.attributes.get("aria-pressed")),
        buttons.map((_, i) => String(i === index)),
      );
      assert.equal(nodes["[data-icon]"].src, `/notifications/${icons[index]}.svg`);
      assert.equal(nodes["[data-heading]"].textContent, expected.heading);
      assert.equal(nodes["[data-message]"].textContent, expected.message);
      assert.equal(nodes["[data-detail]"].textContent, expected.detail);
      assert.equal(nodes["[data-count]"].textContent, ["3", "2", "1", ""][index]);
      assert.equal(nodes["[data-tray]"].seen, step !== 1);
      assert.equal(hero["[data-count]"].textContent, "6");
      assert.equal(hero["[data-tray]"].seen, false);
    }
  });
}
