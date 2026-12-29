import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { Button } from "./Button";

test("forwards variants, sizes and explicit types and defaults to a plain button", async () => {
  const user = userEvent.setup();
  const click = vi.fn();
  render(
    <>
      <Button onClick={click}>Default</Button>
      <Button variant="primary" size="sm" type="submit">
        Save
      </Button>
      <Button variant="ghost" size="icon">
        Icon
      </Button>
    </>,
  );
  const [plain, save, icon] = screen.getAllByRole("button");
  expect(plain.getAttribute("type")).toBe("button");
  expect(save.getAttribute("type")).toBe("submit");
  expect(save.dataset.variant).toBe("primary");
  expect(save.dataset.size).toBe("sm");
  expect(icon.dataset.variant).toBe("ghost");
  expect(icon.dataset.size).toBe("icon");
  await user.tab();
  await user.keyboard("{Enter}");
  expect(click).toHaveBeenCalledOnce();
});
