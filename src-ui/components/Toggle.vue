<script setup lang="ts">
import { go } from "../state";

// Shows the real state: only Rust changes it, once the option is saved.
defineProps<{ action: string; label: string; on: boolean }>();
</script>

<template>
    <button role="switch" :aria-checked="on" :aria-label="label" class="flex h-5 w-10 shrink-0 items-center rounded-full border px-[3px] transition-colors disabled:opacity-45" :class="on ? 'border-accent bg-accent' : 'border-off'" @click="go(action)">
        <span class="size-3 rounded-full transition-transform" :class="on ? 'translate-x-5 bg-knob' : 'bg-off'"></span>
    </button>
</template>
