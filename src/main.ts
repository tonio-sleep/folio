import { mount } from "svelte";
import "./base.css";
import "./glass.css";
import "./app.css";
import App from "./App.svelte";

const target = document.getElementById("app");
if (!target) {
  throw new Error("Root element #app not found");
}

mount(App, { target });
