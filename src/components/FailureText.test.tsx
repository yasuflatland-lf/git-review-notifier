import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { FailureText } from "./FailureText";

test("announces by default and stays silent when told to", () => {
  const { rerender } = render(<FailureText>Failed</FailureText>);
  expect(screen.getByRole("alert").textContent).toBe("Failed");

  rerender(
    <FailureText id="error" announce={false}>
      Failed
    </FailureText>,
  );
  expect(screen.queryByRole("alert")).toBeNull();
  expect(screen.getByText("Failed").id).toBe("error");
});
