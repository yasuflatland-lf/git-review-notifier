import { formatFullTime, formatRowTime, useLocale, useT } from "@/i18n";

export function RowTime({ time, now, id }: { time: number; now: number; id?: string }) {
  const t = useT();
  const locale = useLocale();
  return (
    <time
      id={id}
      dateTime={new Date(time).toISOString()}
      title={formatFullTime(time, locale)}
      className="shrink-0 whitespace-nowrap text-11 text-row-secondary-text tabular-nums"
    >
      {formatRowTime(time, now, t, locale)}
    </time>
  );
}
