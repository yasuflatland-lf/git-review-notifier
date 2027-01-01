import { expect, test } from "vitest";
import { allClosed, closeRow, openRow, settle, step, toggleRow } from "./rowDisclosure";

function s(ids: string[], following: boolean) {
  return { open: new Set(ids), following };
}

test("only Right starts following when opening a row", () => {
  expect(openRow(allClosed, "a")).toEqual(s(["a"], true));
  expect(closeRow(s(["a", "b"], true), "a")).toEqual(s(["b"], false));
  expect(toggleRow(allClosed, "a")).toEqual(s(["a"], false));
  expect(toggleRow(s(["a"], true), "a")).toEqual(s([], false));
  expect(settle(s(["a"], true))).toEqual(s(["a"], false));
});

test("following moves the open row along, across a heading too", () => {
  expect(step(s(["a"], true), "a", "b")).toEqual(s(["b"], true));
  expect(step(s(["a"], true), "a", null)).toEqual(s([], true));
  expect(step(s([], true), null, "b")).toEqual(s(["b"], true));
});

test("leaving a row the pointer opened starts following and keeps other rows open", () => {
  expect(step(s(["a", "c"], false), "a", "b")).toEqual(s(["c", "b"], true));
});

test("a closed row or the end of the list changes nothing", () => {
  expect(step(s(["c"], false), "a", "b")).toEqual(s(["c"], false));
  expect(step(s(["a"], true), "a", "a")).toEqual(s(["a"], true));
});
