<script setup lang="ts">
import { ArrowDownToLine, Copy, Minus, Moon, RotateCw, Settings, Square, Sun } from "@lucide/vue";
import BarButton from "../components/BarButton.vue";
import WindowHeader from "../components/WindowHeader.vue";
import { state } from "../state";
</script>

<template>
    <WindowHeader title="RustyWapp">
        <BarButton v-if="state.titlebar.update" action="update" label="update_tooltip" class="text-accent"><ArrowDownToLine /></BarButton>
        <BarButton action="reload" label="reload"><RotateCw /></BarButton>
        <!-- The icon is the theme the button switches to. -->
        <BarButton action="theme" label="switch_theme">
            <Moon class="dark:hidden" />
            <Sun class="hidden dark:block" />
        </BarButton>
        <BarButton action="settings" label="settings"><Settings /></BarButton>
        <span class="mx-1 h-4 w-px bg-black/18 dark:bg-white/18"></span>
        <BarButton action="minimize" label="minimize"><Minus :size="14" /></BarButton>
        <BarButton action="maximize" :label="state.titlebar.maximized ? 'restore' : 'maximize'">
            <!-- Mirrored: Windows puts the back window on the right. -->
            <Copy v-if="state.titlebar.maximized" :size="14" class="-scale-x-100" />
            <Square v-else :size="14" />
        </BarButton>
    </WindowHeader>
</template>
