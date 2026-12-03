import "./styles/theme.css";
import "./styles/app.css";
import { mount } from "svelte";
import App from "./App.svelte";

window.addEventListener(
  "contextmenu",
  (event) => {
    event.preventDefault();
  },
  { capture: true, passive: false },
);

const app = mount(App, {
  target: document.getElementById("app")!,
});

export default app;
