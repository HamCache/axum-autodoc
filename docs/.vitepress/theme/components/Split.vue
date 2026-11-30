<script setup lang="ts">
defineProps<{ left: string; right: string }>();
</script>

<template>
  <div class="ad-split">
    <figure class="ad-pane">
      <figcaption class="ad-pane-label">{{ left }}</figcaption>
      <slot name="left" />
    </figure>
    <div class="ad-arrow" aria-hidden="true">
      <svg viewBox="0 0 24 24" width="28" height="28">
        <path d="M5 12h14M13 6l6 6-6 6" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </div>
    <figure class="ad-pane ad-pane--out">
      <figcaption class="ad-pane-label">{{ right }}</figcaption>
      <slot name="right" />
    </figure>
    <p v-if="$slots.note" class="ad-split-note">
      <svg class="ad-spark" viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
        <path d="M12 2l2.2 7.8L22 12l-7.8 2.2L12 22l-2.2-7.8L2 12l7.8-2.2z" />
      </svg>
      <span><slot name="note" /></span>
    </p>
  </div>
</template>
