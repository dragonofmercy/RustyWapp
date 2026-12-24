<script setup lang="ts">
import { go, t, type TextKey } from "../state";

defineProps<{ action: string; label: TextKey }>();
</script>

<template>
    <button :title="t(label)" :aria-label="t(label)" class="grid h-full w-[46px] place-items-center hover:bg-hover focus-visible:-outline-offset-3" @click="go(action)"><slot /></button>
</template>
