import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import en from "../../locales/en.json";
import { MutedMark } from "./MutedMark";

test("labels the mark for screen readers", () => {
  render(<MutedMark />);
  expect(screen.getByRole("img", { name: en["row.muted"] })).toBeTruthy();
});
