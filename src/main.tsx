import { createRoot } from "react-dom/client";
import { Panel } from "@/features/panel/Panel";
import { Settings } from "@/features/settings/Settings";
import type { SettingsPageDto } from "@/ipc/generated/SettingsPageDto";
import { IpcProvider } from "@/ipc/IpcProvider";
import "./tokens/theme.css";

const root = document.getElementById("root");
if (!root) throw new Error("index.html has no #root element");
const params = new URLSearchParams(location.search);
const page = (params.get("page") ?? undefined) as SettingsPageDto | undefined;
createRoot(root).render(
  <IpcProvider>
    {params.get("window") === "settings" ? <Settings initialPage={page} /> : <Panel />}
  </IpcProvider>,
);
