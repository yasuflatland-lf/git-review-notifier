import { createRoot } from "react-dom/client";
import { Panel } from "@/features/panel/Panel";
import "./tokens/theme.css";

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(<Panel />);
}
