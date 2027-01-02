import type { JSX } from "react";
import { useT } from "@/i18n";
import type { ReferenceTextDto } from "@/ipc/generated/ReferenceTextDto";
import { MarkedText } from "./MarkedText";

export function RowReference(props: {
  reference: ReferenceTextDto;
  viewerAuthored: boolean;
}): JSX.Element {
  const t = useT();
  const { repository, number } = props.reference;
  return (
    <>
      <span className="wrap-anywhere tabular-nums">
        {repository && (
          <>
            <MarkedText text={repository.owner} />
            <MarkedText text={repository.name} />{" "}
          </>
        )}
        <MarkedText text={number} />
      </span>
      {props.viewerAuthored && (
        <>
          {" "}
          <span aria-hidden="true">·</span>
          <span>{t("row.yours")}</span>
        </>
      )}
    </>
  );
}
