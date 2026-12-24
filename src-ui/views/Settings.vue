<script setup lang="ts">
import { Bell, ExternalLink, Inbox, Info, Languages, Package, PanelBottom, Power, Scale, Shapes, SlidersHorizontal, SunMoon, ZoomIn } from "@lucide/vue";
import { ref } from "vue";
import Card from "../components/Card.vue";
import Choice from "../components/Choice.vue";
import Logo from "../components/Logo.vue";
import Row from "../components/Row.vue";
import Toggle from "../components/Toggle.vue";
import WindowHeader from "../components/WindowHeader.vue";
import { go, state, t } from "../state";

const pages = [
    { id: "general", icon: SlidersHorizontal },
    { id: "about", icon: Info },
] as const;
const page = ref<(typeof pages)[number]["id"]>("general");
const settings = state.settings;
const zooms = Object.fromEntries([75, 80, 90, 100, 110, 125, 150, 175, 200].map((percent) => [percent, `${percent}%`]));

addEventListener("keydown", (e) => {
    if (e.key === "Escape") go("close");
});
</script>

<template>
    <div class="flex h-full flex-col bg-bg">
        <WindowHeader :title="`${t('settings')} - RustyWapp`" />
        <div class="flex min-h-0 flex-1">
            <nav class="flex w-[190px] shrink-0 flex-col gap-0.5 border-r border-line bg-panel p-2.5">
                <template v-for="{ id, icon } in pages" :key="id">
                    <hr v-if="id === 'about'" class="my-2 border-line" />
                    <button :aria-current="page === id ? 'page' : undefined" class="flex items-center gap-2.5 rounded-[5px] px-2.5 py-[7px] text-left" :class="page === id ? 'bg-active font-semibold' : 'hover:bg-hover'" @click="page = id">
                        <component :is="icon" />{{ t(id) }}
                    </button>
                </template>
            </nav>
            <main class="flex-1 overflow-auto p-5">
                <h1 class="mb-4 text-[17px] font-semibold">{{ t(page) }}</h1>
                <Card v-if="page === 'general'">
                    <Row :icon="Languages" :title="t('language')">
                        <Choice action="language" :label="t('language')" :value="settings.language" :options="{ system: t('system'), en: 'English', fr: 'Français' }" />
                    </Row>
                    <Row :icon="SunMoon" :title="t('theme')">
                        <Choice action="theme" :label="t('theme')" :value="settings.theme" :options="{ system: t('system'), light: t('light'), dark: t('dark') }" />
                    </Row>
                    <Row :icon="ZoomIn" :title="t('zoom')" :hint="t('zoom_hint')">
                        <Choice action="zoom" :label="t('zoom')" :value="String(settings.zoom)" :options="zooms" />
                    </Row>
                    <Row :icon="Bell" :title="t('pause')" :hint="t('pause_hint')">
                        <Choice action="pause" :label="t('pause')" :value="String(settings.pause)" :options="{ 0: t('off'), 5: '5 min', 10: '10 min', 30: '30 min', 60: '60 min' }" />
                    </Row>
                    <Row :icon="Power" :title="t('autostart')" :hint="t('autostart_hint')">
                        <Toggle action="autostart" :label="t('autostart')" :on="settings.autostart" :disabled="!settings.canAutostart" />
                    </Row>
                    <Row :icon="PanelBottom" :title="t('minimized')" :hint="t('minimized_hint')">
                        <Toggle action="minimized" :label="t('minimized')" :on="settings.minimized" />
                    </Row>
                    <Row :icon="Inbox" :title="t('tray')" :hint="t('tray_hint')">
                        <Toggle action="tray" :label="t('tray')" :on="settings.tray" />
                    </Row>
                </Card>
                <template v-else>
                    <div class="mb-4 flex items-center gap-3 text-[22px] font-semibold"><Logo class="size-11" />RustyWapp</div>
                    <Card>
                        <Row :icon="Info" :title="`${t('version')} ${settings.version}`" :hint="t('unofficial')" />
                        <Row :icon="Scale" :title="t('license')" hint="MIT" />
                    </Card>
                    <div class="mt-4 flex gap-5 text-link">
                        <button role="link" class="flex items-center gap-1.5 hover:underline" @click="go('github')">GitHub<ExternalLink :size="14" :stroke-width="2" /></button>
                        <button role="link" class="flex items-center gap-1.5 hover:underline" @click="go('releases')">{{ t("release_notes") }}<ExternalLink :size="14" :stroke-width="2" /></button>
                    </div>
                    <h2 class="mt-5 mb-2 text-[13px] font-semibold text-muted">{{ t("components") }}</h2>
                    <Card>
                        <Row :icon="Package" title="Tauri" :hint="`${settings.tauri} - Apache-2.0 / MIT - Tauri Programme`" />
                        <Row :icon="Shapes" title="Lucide" :hint="`${t('icons')} - ISC - Lucide Icons and Contributors`" />
                    </Card>
                </template>
            </main>
        </div>
    </div>
</template>
