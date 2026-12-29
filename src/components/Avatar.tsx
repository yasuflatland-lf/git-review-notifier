import { AvatarFallback, AvatarImage, Avatar as AvatarRoot } from "./ui/avatar";

export function Avatar({ url, login }: { url: string | null; login: string }) {
  return (
    <AvatarRoot aria-hidden size="lg">
      <AvatarImage src={url ?? undefined} alt="" />
      <AvatarFallback>{login.charAt(0).toUpperCase()}</AvatarFallback>
    </AvatarRoot>
  );
}
