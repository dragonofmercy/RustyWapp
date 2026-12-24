<script setup lang="ts">
import type { Component } from "vue";

defineProps<{ icon: Component; title: string; hint?: string }>();
</script>

<template>
    <div class="flex min-h-14 items-center gap-3.5 px-4 py-2">
        <component :is="icon" :size="16" :stroke-width="1.75" class="shrink-0 text-muted" />
        <div class="flex-1">
            <div class="font-medium">{{ title }}</div>
            <div v-if="hint" class="text-xs text-muted">{{ hint }}</div>
        </div>
        <slot />
    </div>
</template>
