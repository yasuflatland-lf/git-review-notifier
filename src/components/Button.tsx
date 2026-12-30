import type { ComponentProps } from "react";
import { Button as ButtonPart } from "./ui/button";

type Props = Omit<ComponentProps<typeof ButtonPart>, "className">;

export function Button({ type = "button", ...props }: Props) {
  return <ButtonPart type={type} {...props} />;
}
