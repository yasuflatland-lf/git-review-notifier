import type { ComponentProps } from "react";
import { Button as ButtonPart } from "./ui/button";

export function Button({ type = "button", ...props }: ComponentProps<typeof ButtonPart>) {
  return <ButtonPart type={type} {...props} />;
}
