<script setup lang="ts">
import { X } from "@lucide/vue";
import BarButton from "./BarButton.vue";
import Logo from "./Logo.vue";

// Title bar of our undecorated windows. The slot is for the buttons before "Close".
defineProps<{ title: string }>();
</script>

<template>
    <header class="flex h-8 shrink-0 items-center border-b border-line bg-[#f3f3f3] text-xs dark:bg-[#202020]">
        <div data-tauri-drag-region class="flex h-full flex-1 items-center gap-2 pl-3 [app-region:drag]"><Logo class="pointer-events-none size-4" />{{ title }}</div>
        <slot />
        <BarButton action="close" label="close" class="hover:bg-[#c42b1c]! hover:text-white"><X :size="14" :stroke-width="1.75" /></BarButton>
    </header>
</template>
