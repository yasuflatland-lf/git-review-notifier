import { AvatarFallback, AvatarImage, Avatar as AvatarRoot } from "./ui/avatar";

type Props = { url: string | null; login: string; size?: "default" | "lg" };

export function Avatar({ url, login, size = "default" }: Props) {
  return (
    <AvatarRoot aria-hidden size={size}>
      <AvatarImage src={url ?? undefined} alt="" />
      <AvatarFallback className="in-data-selected:bg-avatar-selected-bg in-data-selected:text-row-selected-text">
        {login.charAt(0).toUpperCase()}
      </AvatarFallback>
    </AvatarRoot>
  );
}
