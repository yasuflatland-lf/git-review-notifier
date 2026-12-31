import { useState } from "react";
import { useIpc } from "@/ipc/IpcProvider";
import { send } from "@/ipc/send";

export function usePanelSearch(initialQuery: string): {
  open: boolean;
  setOpen: (open: boolean) => void;
  /** The text in the field. An echo from Rust can lag behind the next keystroke. */
  query: string;
  /** Sets the text and sends it with `setSearchQuery`. */
  change: (text: string) => void;
  /** Closes the field and clears the query. */
  close: () => void;
} {
  const ipc = useIpc();
  const [searchOpen, setSearchOpen] = useState(Boolean(initialQuery));
  // IPC echoes may lag behind the next keystroke.
  const [query, setQuery] = useState(initialQuery);

  function changeQuery(text: string) {
    setQuery(text);
    send(ipc.setSearchQuery(text));
  }
  function closeSearch() {
    setSearchOpen(false);
    changeQuery("");
  }
  return {
    open: searchOpen,
    setOpen: setSearchOpen,
    query,
    change: changeQuery,
    close: closeSearch,
  };
}
