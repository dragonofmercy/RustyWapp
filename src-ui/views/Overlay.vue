<script setup lang="ts">
import { watch } from "vue";
import { go, state, t } from "../state";

let timer: number | undefined;
watch(
    () => state.overlay,
    ({ closes }) => {
        clearTimeout(timer);
        if (closes) timer = setTimeout(() => go("close"), 4000);
    },
    { immediate: true },
);
</script>

<template>
    <!-- The margin is for the shadow: the window itself is transparent. -->
    <div class="h-full p-3">
        <main class="flex h-full flex-col justify-center gap-3 rounded-[10px] border border-line bg-bg dark:bg-panel px-5 shadow-[0_2px_10px_rgb(0_0_0/30%)]">
            <span role="status">{{ state.overlay.text }}</span>
            <progress v-if="state.overlay.progress !== null" max="100" :value="state.overlay.progress" class="w-full accent-accent"></progress>
            <div v-if="state.overlay.actions" class="flex justify-end gap-2">
                <button class="rounded-[5px] border border-line px-4 py-1 hover:bg-hover" @click="go('close')">{{ t("later") }}</button>
                <button class="rounded-[5px] border border-[#0f766e] bg-[#0f766e] px-4 py-1 text-white hover:brightness-110" @click="go('install')">{{ t("install") }}</button>
            </div>
        </main>
    </div>
</template>
