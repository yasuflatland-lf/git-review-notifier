import { createRoot } from "react-dom/client";
import { Panel } from "@/features/panel/Panel";
import "./tokens/theme.css";

const root = document.getElementById("root");
if (!root) throw new Error("index.html has no #root element");
createRoot(root).render(<Panel />);
