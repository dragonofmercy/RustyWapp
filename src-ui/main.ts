import "./app.css";
import { createApp } from "vue";
import Overlay from "./views/Overlay.vue";
import Settings from "./views/Settings.vue";
import TitleBar from "./views/TitleBar.vue";

// One page for all the windows: Rust picks the view with the hash.
const views: Record<string, typeof TitleBar> = { "#titlebar": TitleBar, "#settings": Settings, "#overlay": Overlay };

addEventListener("contextmenu", (e) => e.preventDefault());
createApp(views[location.hash]!).mount("#app");
