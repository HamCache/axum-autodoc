<script setup lang="ts">
import { withBase } from "vitepress";

const items = [
  {
    title: "Bearer auth",
    text: "Auth<C> verifies a JWT and documents bearerAuth and the 401. The response never says why a token was refused.",
    link: "/guide/auth",
    icon: "M8 15a4 4 0 1 0 0-.01M11 12l8-8M16 7l2.5 2.5M14 9l2 2",
  },
  {
    title: "Every status",
    text: "axum's own rejections, validation failures and your typed errors all land in the document.",
    link: "/guide/inference",
    icon: "M4 6h16M4 12h16M4 18h10",
  },
  {
    title: "Your own extractors",
    text: "Implement DocInput or DocError once and every route that uses the type is documented.",
    link: "/guide/custom-extractors",
    icon: "M9 4C6 4 6 6 6 8v2c0 1-1 2-2 2 1 0 2 1 2 2v2c0 2 0 4 3 4M15 4c3 0 3 2 3 4v2c0 1 1 2 2 2-1 0-2 1-2 2v2c0 2 0 4-3 4",
  },
  {
    title: "Off at compile time",
    text: "One environment variable leaves the documentation engine out of the binary. Your code compiles unchanged.",
    link: "/guide/compile-time-switch",
    icon: "M12 3v8M6.3 6.8a8 8 0 1 0 11.4 0",
  },
];
</script>

<template>
  <ul class="ad-box">
    <li v-for="item in items" :key="item.title" class="ad-box-item">
      <svg class="ad-box-icon" viewBox="0 0 24 24" width="24" height="24" aria-hidden="true">
        <path :d="item.icon" />
      </svg>
      <h3 class="ad-box-title">
        <a :href="withBase(item.link)">{{ item.title }}</a>
      </h3>
      <p class="ad-box-text">{{ item.text }}</p>
    </li>
  </ul>
</template>
