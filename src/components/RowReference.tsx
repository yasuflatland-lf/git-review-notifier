import type { JSX } from "react";
import { useT } from "@/i18n";
import type { ReferenceTextDto } from "@/ipc/generated/ReferenceTextDto";
import { cn } from "@/lib/class-names";
import { MarkedText } from "./MarkedText";

export function RowReference(props: {
  reference: ReferenceTextDto;
  viewerAuthored: boolean;
  tone: "secondary" | "tertiary";
}): JSX.Element {
  const t = useT();
  const { repository, number } = props.reference;
  const tertiary = props.tone === "tertiary";
  const color = tertiary ? "text-row-tertiary-text" : "text-row-secondary-text";
  const name = repository && <MarkedText text={repository.name} />;
  return (
    <>
      <span
        className={cn(
          "wrap-anywhere tabular-nums",
          color,
          tertiary && "[&_mark]:text-row-secondary-text",
        )}
      >
        {repository && (
          <>
            <MarkedText text={repository.owner} />
            {tertiary ? <span className="text-row-secondary-text">{name}</span> : name}{" "}
          </>
        )}
        <MarkedText text={number} />
      </span>
      {props.viewerAuthored && (
        <>
          {" "}
          <span className={color} aria-hidden="true">
            ·
          </span>
          <span className={color}>{t("row.yours")}</span>
        </>
      )}
    </>
  );
}
