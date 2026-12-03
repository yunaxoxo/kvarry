import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@fontsource-variable/jost";
import "@fontsource-variable/spline-sans-mono";
import { App } from "./App";
import "./index.css";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
