import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { Onboarding } from "./Onboarding";

test("Onboarding renders an empty placeholder", () => {
  render(<Onboarding />);
  expect(screen.getByTestId("onboarding").hasChildNodes()).toBe(false);
});
