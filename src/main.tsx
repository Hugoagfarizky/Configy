import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./styles.css";

// `npm run dev` in a plain browser has no Rust side; stand-in data makes the
// screens workable there. Left out of real builds.
if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
  (await import("./dev/mock")).install();
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
