<script setup lang="ts">
const libraries = ["axum-autodoc", "utoipa", "aide"];
const rows: { label: string; values: boolean[] }[] = [
  { label: "No per-handler annotation", values: [true, false, true] },
  { label: "Validation from the same schema", values: [true, false, false] },
  { label: "Every status that can happen", values: [true, false, false] },
  { label: "Typed TypeScript client", values: [true, false, false] },
];
</script>

<template>
  <div class="ad-compare" role="region" aria-labelledby="compare-caption" tabindex="0">
    <table>
      <caption id="compare-caption" class="visually-hidden">What each crate gives you out of the box for an axum handler</caption>
      <thead>
        <tr>
          <td></td>
          <th v-for="(name, index) in libraries" :key="name" scope="col" :class="{ 'is-ours': index === 0 }">{{ name }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="row in rows" :key="row.label">
          <th scope="row">{{ row.label }}</th>
          <td v-for="(value, index) in row.values" :key="index" :class="{ 'is-ours': index === 0 }">
            <svg v-if="value" class="ad-yes" viewBox="0 0 24 24" width="20" height="20" role="img" aria-label="Yes">
              <path d="M5 12.5l4.5 4.5L19 7.5" />
            </svg>
            <svg v-else class="ad-no" viewBox="0 0 24 24" width="20" height="20" role="img" aria-label="No">
              <path d="M7 12h10" />
            </svg>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>
