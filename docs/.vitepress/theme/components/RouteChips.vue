<script setup lang="ts">
const routes = [
  { path: "/openapi", serves: "Scalar API reference, or Swagger UI" },
  { path: "/openapi/json", serves: "OpenAPI 3.2 document" },
  { path: "/client.ts", serves: "Typed TypeScript client" },
];
</script>

<template>
  <ul class="ad-routes">
    <li v-for="route in routes" :key="route.path" class="ad-route">
      <span class="ad-brace" aria-hidden="true">{</span>
      <span class="ad-route-body">
        <span class="ad-route-line">
          <span class="ad-route-method">GET</span>
          <code class="ad-route-path">{{ route.path }}</code>
        </span>
        <span class="ad-route-serves">{{ route.serves }}</span>
      </span>
      <span class="ad-brace" aria-hidden="true">}</span>
    </li>
  </ul>
</template>
