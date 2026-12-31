import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { SuccessText } from "./SuccessText";

test("the live region exists before the message and shows it with an icon", () => {
  const { rerender } = render(<SuccessText />);
  const region = screen.getByRole("status");
  expect(region.childNodes).toHaveLength(0);
  rerender(<SuccessText>Saved</SuccessText>);
  expect(screen.getByRole("status")).toBe(region);
  expect(region.textContent).toBe("Saved");
  expect(region.querySelector("svg[aria-hidden]")).not.toBeNull();
});
