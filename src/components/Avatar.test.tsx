import { render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { Avatar } from "./Avatar";

test("the decorative avatar uses the login initial for missing or failed images", ({
  onTestFinished,
}) => {
  vi.stubGlobal(
    "Image",
    class extends EventTarget {
      complete = true;
      src = "";
      get naturalWidth() {
        return this.src === "/avatar.png" ? 34 : 0;
      }
    },
  );
  onTestFinished(() => {
    vi.unstubAllGlobals();
  });
  const { rerender } = render(<Avatar url={null} login="mira" />);
  const avatar = screen.getByText("M").parentElement;
  expect(avatar?.getAttribute("aria-hidden")).toBe("true");
  expect(avatar?.getAttribute("data-size")).toBe("lg");
  rerender(<Avatar url="/avatar.png" login="mira" />);
  expect(screen.getByAltText("").getAttribute("src")).toBe("/avatar.png");
  expect(screen.queryByText("M")).toBeNull();
  rerender(<Avatar url="/missing.png" login="mira" />);
  screen.getByText("M");
  expect(screen.queryByAltText("")).toBeNull();
});
