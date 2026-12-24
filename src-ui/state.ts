import { reactive, watchEffect } from "vue";
import type en from "../src-tauri/locales/en.json";

export type TextKey = keyof typeof en;

/** Sent by Rust (ui.rs), each window gets only what it shows. */
export const state = reactive({
    locale: "en",
    texts: {} as Partial<Record<TextKey, string>>,
    titlebar: { maximized: false, update: false },
    settings: { language: "system", theme: "system", pause: 0, autostart: false, canAutostart: false, minimized: false, tray: true, version: "", tauri: "" },
    overlay: { text: "", progress: null as number | null, actions: false, closes: false },
});

type State = typeof state;
type Partials = { [K in keyof State]?: State[K] extends string ? State[K] : Partial<State[K]> };

declare global {
    interface Window {
        setState: (changes: Partials) => void;
        initialState?: Partials;
    }
}

window.setState = ({ locale, texts, titlebar, settings, overlay }) => {
    if (locale) state.locale = locale;
    Object.assign(state.texts, texts);
    Object.assign(state.titlebar, titlebar);
    Object.assign(state.settings, settings);
    // Replaced even when equal: the same message again must restart the closing timer.
    if (overlay) state.overlay = { ...state.overlay, ...overlay };
};
if (window.initialState) window.setState(window.initialState);

watchEffect(() => (document.documentElement.lang = state.locale));

export const t = (key: TextKey) => state.texts[key] ?? "";

/** The pages have no access to the app: Rust catches this navigation, cancels it, and sends the new state. */
export const go = (action: string) => (location.href = "/" + action);
