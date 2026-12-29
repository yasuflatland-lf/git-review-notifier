import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import en from "../../locales/en.json";
import { NewDot } from "./NewDot";

test("labels the mark for screen readers", () => {
  render(<NewDot />);
  expect(screen.getByRole("img", { name: en["row.new_activity"] })).toBeTruthy();
});
