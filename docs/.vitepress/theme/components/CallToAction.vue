<script setup lang="ts">
import { ref } from "vue";
import { withBase } from "vitepress";

const command = "cargo add axum-autodoc --features garde,jwt";
const copied = ref(false);

async function copy() {
  try {
    await navigator.clipboard.writeText(command);
    copied.value = true;
    setTimeout(() => (copied.value = false), 2000);
  } catch {
    copied.value = false;
  }
}
</script>

<template>
  <section class="ad-cta" aria-labelledby="cta-title">
    <svg class="ad-cta-brace ad-cta-brace--left" viewBox="0 0 64 160" aria-hidden="true">
      <path d="M50 8C28 8 26 20 26 36v22c0 12-6 18-18 20 12 2 18 8 18 20v22c0 16 2 28 24 28" />
    </svg>
    <svg class="ad-cta-brace ad-cta-brace--right" viewBox="0 0 64 160" aria-hidden="true">
      <path d="M14 8c22 0 24 12 24 28v22c0 12 6 18 18 20-12 2-18 8-18 20v22c0 16-2 28-24 28" />
    </svg>
    <h2 id="cta-title" class="ad-cta-title">Ship docs that cannot drift.</h2>
    <p class="ad-cta-text">One dependency. Plain handlers. A spec, a reference page and a client on the first run.</p>
    <div class="ad-cta-install">
      <code><span class="ad-cta-prompt" aria-hidden="true">$ </span>{{ command }}</code>
      <button type="button" class="ad-copy" @click="copy">
        <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true">
          <path v-if="copied" d="M5 12.5l4.5 4.5L19 7.5" />
          <template v-else>
            <rect x="9" y="9" width="11" height="11" rx="2" />
            <path d="M5 15V6a2 2 0 0 1 2-2h9" />
          </template>
        </svg>
        <span>{{ copied ? "Copied" : "Copy" }}</span>
      </button>
      <span class="visually-hidden" role="status">{{ copied ? "Install command copied" : "" }}</span>
    </div>
    <div class="ad-cta-actions">
      <a class="ad-button ad-button--brand" :href="withBase('/guide/getting-started')">Get started</a>
      <a class="ad-button" href="https://github.com/HamCache/axum-autodoc">View on GitHub</a>
    </div>
  </section>
</template>
