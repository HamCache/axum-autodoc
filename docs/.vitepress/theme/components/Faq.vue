<script setup lang="ts">
import { computed } from "vue";
import { useData } from "vitepress";
import { isFaqItem, type FaqItem } from "../faq";

const { frontmatter } = useData();
const items = computed<FaqItem[]>(() => {
  const faq: unknown = frontmatter.value.faq;
  return Array.isArray(faq) ? faq.filter(isFaqItem) : [];
});
</script>

<template>
  <dl class="ad-faq">
    <div v-for="item in items" :key="item.q" class="ad-faq-item">
      <dt>{{ item.q }}</dt>
      <dd>{{ item.a }}</dd>
    </div>
  </dl>
</template>

<style scoped>
.ad-faq-item {
  margin-block: 1.25rem;
}

.ad-faq dt {
  font-weight: 600;
}

.ad-faq dd {
  margin: 0.25rem 0 0;
  color: var(--vp-c-text-2);
}
</style>
