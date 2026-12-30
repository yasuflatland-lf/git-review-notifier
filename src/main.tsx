import { createRoot } from "react-dom/client";
import { ErrorBoundary } from "@/components/ErrorBoundary";
import { Panel } from "@/features/panel/Panel";
import { Settings } from "@/features/settings/Settings";
import { IpcProvider } from "@/ipc/IpcProvider";
import "./tokens/theme.css";

const root = document.getElementById("root");
if (!root) throw new Error("index.html has no #root element");
const params = new URLSearchParams(location.search);
createRoot(root).render(
  <IpcProvider>
    <ErrorBoundary>{params.get("window") === "settings" ? <Settings /> : <Panel />}</ErrorBoundary>
  </IpcProvider>,
);
