import { BellOff, BookMarked } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { Card } from "@/components/Card";
import { EmptyState } from "@/components/EmptyState";
import { MarkedText } from "@/components/MarkedText";
import { SearchField, type SearchFieldHandle } from "@/components/SearchField";
import { SettingsPage } from "@/components/SettingsPage";
import { SettingsSection } from "@/components/SettingsSection";
import { ToggleRow } from "@/components/ToggleRow";
import { useT } from "@/i18n";
import { isBlankQuery } from "@/lib/search-query";
import { useRepositories } from "./useRepositories";

function isEditing(target: EventTarget | null) {
  return (
    target instanceof HTMLElement &&
    target.closest('input, textarea, select, [contenteditable]:not([contenteditable="false"])') !==
      null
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
    function handleMouseDown(event: MouseEvent) {
      if (open && event.target instanceof Element && event.target.closest('[role="switch"]')) {
        event.preventDefault();
      }
    }
    window.addEventListener("keydown", handleKey);
    window.addEventListener("mousedown", handleMouseDown);
    return () => {
      window.removeEventListener("keydown", handleKey);
      window.removeEventListener("mousedown", handleMouseDown);
    };
  }, [open, query, close]);

  return (
    <SettingsPage
      title={t("settings.page.muted")}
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
      {result && (
        <SettingsSection
          heading={t("settings.muted.repositories")}
          note={t("settings.muted.description")}
        >
          {result.entries.length > 0 && (
            <Card>
              {result.entries.map(({ repository, name, openPullRequests, muted }) => (
                <ToggleRow
                  key={`${repository.owner}/${repository.name}`}
                  icon={muted ? <BellOff /> : <BookMarked />}
                  name={
                    <span className={muted ? "text-row-secondary-text" : undefined}>
                      <MarkedText text={name} />
                    </span>
                  }
                  secondLine={
                    openPullRequests === 0
                      ? t("settings.muted.no_open")
                      : t("settings.muted.open", { count: openPullRequests })
                  }
                  switchLabel={t("settings.muted.switch")}
                  value={muted}
                  onChange={(value) => setMuted(repository, value)}
                />
              ))}
            </Card>
          )}
          {matchCount === 0 &&
            (isBlankQuery(query) ? (
              <EmptyState text={t("settings.muted.empty")} />
            ) : (
              <EmptyState
                text={t("settings.muted.no_match", { query })}
                button={{ label: t("settings.muted.search.close"), onClick: close }}
              />
            ))}
        </SettingsSection>
      )}
    </SettingsPage>
  );
}
