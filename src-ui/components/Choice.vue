<script setup lang="ts">
import { go } from "../state";

defineProps<{ action: string; label: string; value: string; options: Record<string, string> }>();
</script>

<template>
    <select :value="value" :aria-label="label" class="w-[150px] rounded-[5px] border border-line bg-bg px-2 py-1" @change="go(`${action}-${($event.target as HTMLSelectElement).value}`)">
        <option v-for="(text, key) in options" :key="key" :value="key">{{ text }}</option>
    </select>
</template>
