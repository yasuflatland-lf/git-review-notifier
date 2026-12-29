import { BellOff, BookMarked } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { EmptyState } from "@/components/EmptyState";
import { tintRanges } from "@/components/PatternField";
import { SearchField, type SearchFieldHandle } from "@/components/SearchField";
import { SettingsPage } from "@/components/SettingsPage";
import { ToggleRow } from "@/components/ToggleRow";
import { useT } from "@/i18n";
import { Card } from "../Card";
import { useRepositories } from "./useRepositories";

function isEditing(target: EventTarget | null) {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable ||
      target.closest('input, textarea, select, [contenteditable]:not([contenteditable="false"])'))
  );
}

export function MutedPage() {
  const t = useT();
  const field = useRef<SearchFieldHandle>(null);
  const [open, setOpen] = useState(false);
  const { query, setQuery, result, setMuted } = useRepositories();
  const matchCount = result?.query === query ? result.entries.length : null;

  const close = useCallback(() => {
    setOpen(false);
    setQuery("");
  }, [setQuery]);

  useEffect(() => {
    function handleKey(event: KeyboardEvent) {
      if (event.defaultPrevented || event.isComposing || event.keyCode === 229) return;
      const { key, ctrlKey, metaKey, altKey } = event;
      if ((ctrlKey || metaKey) && key.toLowerCase() === "f") {
        event.preventDefault();
        field.current?.openWith(query);
      } else if (open && key === "Escape") {
        event.preventDefault();
        close();
      } else if (
        !open &&
        !ctrlKey &&
        !metaKey &&
        !altKey &&
        key !== " " &&
        [...key].length === 1 &&
        !isEditing(event.target)
      ) {
        event.preventDefault();
        field.current?.openWith(key);
      }
    }
    window.addEventListener("keydown", handleKey);
    return () => window.removeEventListener("keydown", handleKey);
  }, [open, query, close]);

  return (
    <SettingsPage
      title={t("settings.page.muted")}
      description={t("settings.muted.description")}
      tools={
        <SearchField
          ref={field}
          open={open}
          query={query}
          matchCount={matchCount}
          onOpenChange={setOpen}
          onQueryChange={setQuery}
          placeholderKey="settings.muted.search.placeholder"
        />
      }
    >
      {result && result.entries.length > 0 && (
        <Card>
          {result.entries.map(({ repository, name, openPullRequests, muted }) => (
            <ToggleRow
              key={`${repository.owner}/${repository.name}`}
              icon={muted ? <BellOff /> : <BookMarked />}
              name={
                <span className={muted ? "text-row-secondary-text" : undefined}>
                  {tintRanges(name.text, name.ranges, "bg-search-highlight-bg")}
                </span>
              }
              secondLine={
                openPullRequests === 0
                  ? t("settings.muted.no_open")
                  : t("settings.muted.open", { count: openPullRequests })
              }
              value={muted}
              onChange={(value) => setMuted(repository, value)}
            />
          ))}
        </Card>
      )}
      {matchCount === 0 &&
        (query.trim() === "" ? (
          <EmptyState text={t("settings.muted.empty")} />
        ) : (
          <EmptyState
            text={t("settings.muted.no_match", { query })}
            button={{ label: t("settings.muted.search.close"), onClick: close }}
          />
        ))}
    </SettingsPage>
  );
}
