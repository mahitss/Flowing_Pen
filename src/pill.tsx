import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import { StatusPill } from "./components/StatusPill";

createRoot(document.getElementById("pill-root")!).render(
  <StrictMode>
    <StatusPill />
  </StrictMode>,
);
