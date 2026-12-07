import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/inter";
import "./styles/global.css";
import App from "./App";

const storedTheme = localStorage.getItem("deviceforge.theme");
const storedLanguage = localStorage.getItem("deviceforge.language");
document.documentElement.dataset.theme = storedTheme === "light" ? "light" : "dark";
document.documentElement.lang = storedLanguage === "en" ? "en" : "es";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
