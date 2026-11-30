<script setup lang="ts">
defineProps<{ id: string; title: string }>();
</script>

<template>
  <header class="ad-head">
    <h2 :id="id" class="ad-title">{{ title }}</h2>
    <p v-if="$slots.default" class="ad-lede"><slot /></p>
  </header>
</template>
