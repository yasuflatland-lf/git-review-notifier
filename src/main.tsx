import { createRoot } from "react-dom/client";
import { Panel } from "@/features/panel/Panel";
import { IpcProvider } from "@/ipc/IpcProvider";
import "./tokens/theme.css";

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <IpcProvider>
      <Panel />
    </IpcProvider>,
  );
}
