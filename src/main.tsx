import { createRoot } from "react-dom/client";
import { ErrorBoundary } from "@/components/ErrorBoundary";
import { Panel } from "@/features/panel/Panel";
import { Settings } from "@/features/settings/Settings";
import { IpcProvider } from "@/ipc/IpcProvider";
import "./tokens/theme.css";

const root = document.getElementById("root");
if (!root) throw new Error("index.html has no #root element");
const inSettings = new URLSearchParams(location.search).get("window") === "settings";
if (inSettings) document.documentElement.dataset.window = "settings";
createRoot(root).render(
  <IpcProvider>
    <ErrorBoundary>{inSettings ? <Settings /> : <Panel />}</ErrorBoundary>
  </IpcProvider>,
);
