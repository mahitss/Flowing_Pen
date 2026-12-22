import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import { DockPill } from "./components/DockPill";

createRoot(document.getElementById("dock-root")!).render(
  <StrictMode>
    <DockPill />
  </StrictMode>,
);
