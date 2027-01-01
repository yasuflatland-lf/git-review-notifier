import { useT } from "@/i18n";

const colors = {
  merged: "text-progress-pie-merged",
  reviewed: "text-progress-pie-reviewed",
};

function wedge(done: number, total: number) {
  if (done >= total) {
    return <circle data-slot="wedge" r="4.5" fill="currentColor" stroke="none" />;
  }
  if (!Number.isFinite(total)) return null;

  const angle = (done / total) * 2 * Math.PI;
  const x = 4.5 * Math.sin(angle);
  const y = -4.5 * Math.cos(angle);
  return (
    <path
      data-slot="wedge"
      d={`M 0 0 L 0 -4.5 A 4.5 4.5 0 ${angle > Math.PI ? 1 : 0} 1 ${x} ${y} Z`}
      fill="currentColor"
      stroke="none"
    />
  );
}

export function ProgressPie(props: {
  kind: "merged" | "reviewed";
  done: number;
  total: number;
  id?: string;
}) {
  const t = useT();
  const { done, total } = props;
  const label = t(`row.progress_${props.kind}`, { done, total });

  return (
    <svg
      id={props.id}
      role="img"
      aria-label={label}
      className={`size-13 shrink-0 ${colors[props.kind]}`}
      viewBox="-6.5 -6.5 13 13"
      fill="none"
      stroke="currentColor"
    >
      <title>{label}</title>
      <circle r="6" />
      {done > 0 && wedge(done, total)}
    </svg>
  );
}
