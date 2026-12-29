import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { PasswordField } from "./PasswordField";

test("masks input and reports edits without autocomplete or spell checking", async () => {
  const user = userEvent.setup();
  const change = vi.fn();
  render(<PasswordField label="Token" value="a" onChange={change} />);
  const input = screen.getByLabelText("Token");
  expect(input.getAttribute("type")).toBe("password");
  expect(input.getAttribute("autocomplete")).toBe("off");
  expect(input.getAttribute("spellcheck")).toBe("false");
  await user.type(input, "b");
  expect(change).toHaveBeenCalledWith("ab");
});
