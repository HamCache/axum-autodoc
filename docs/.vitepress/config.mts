import { defineConfig } from "vitepress";

const repo = "https://github.com/HamCache/axum-autodoc";
const base = "/axum-autodoc/";
const description =
  "Elysia-style automatic OpenAPI for axum. Docs, validation errors, security and a typed TypeScript client, inferred from your handler signatures.";

export default defineConfig({
  title: "axum-autodoc",
  description,
  base,
  lang: "en-US",
  cleanUrls: true,
  lastUpdated: true,
  head: [
    ["link", { rel: "icon", type: "image/svg+xml", href: `${base}logo.svg` }],
    ["meta", { name: "color-scheme", content: "light dark" }],
    ["meta", { name: "theme-color", media: "(prefers-color-scheme: light)", content: "#ffffff" }],
    ["meta", { name: "theme-color", media: "(prefers-color-scheme: dark)", content: "#15100d" }],
    ["meta", { property: "og:type", content: "website" }],
    ["meta", { property: "og:title", content: "axum-autodoc" }],
    ["meta", { property: "og:description", content: description }],
    ["meta", { property: "og:image", content: `https://hamcache.github.io${base}social-preview.png` }],
    ["meta", { name: "twitter:card", content: "summary_large_image" }],
  ],
  markdown: {
    theme: { light: "github-light-high-contrast", dark: "github-dark-dimmed" },
  },
  themeConfig: {
    logo: "/logo.svg",
    siteTitle: "axum-autodoc",
    nav: [
      { text: "Guide", link: "/guide/getting-started", activeMatch: "/guide/" },
      { text: "API reference", link: "https://docs.rs/axum-autodoc" },
      {
        text: "0.2",
        items: [
          { text: "Changelog", link: `${repo}/blob/main/CHANGELOG.md` },
          { text: "crates.io", link: "https://crates.io/crates/axum-autodoc" },
        ],
      },
    ],
    sidebar: {
      "/guide/": [
        {
          text: "Getting started",
          items: [
            { text: "Why axum-autodoc", link: "/guide/why" },
            { text: "Quick start", link: "/guide/getting-started" },
            { text: "Compatibility", link: "/guide/compatibility" },
          ],
        },
        {
          text: "Essentials",
          items: [
            { text: "What gets inferred", link: "/guide/inference" },
            { text: "Route details", link: "/guide/route-details" },
            { text: "Validation", link: "/guide/validation" },
            { text: "Authentication", link: "/guide/auth" },
          ],
        },
        {
          text: "Beyond JSON",
          items: [
            { text: "Uploads", link: "/guide/uploads" },
            { text: "Event streams", link: "/guide/event-streams" },
            { text: "WebSockets", link: "/guide/websockets" },
          ],
        },
        {
          text: "Output",
          items: [
            { text: "Documentation page", link: "/guide/documentation-page" },
            { text: "TypeScript client", link: "/guide/typescript-client" },
            { text: "Testing", link: "/guide/testing" },
          ],
        },
        {
          text: "Advanced",
          items: [
            { text: "Custom extractors", link: "/guide/custom-extractors" },
            { text: "Compile-time switch", link: "/guide/compile-time-switch" },
            { text: "Architecture", link: "/guide/architecture" },
          ],
        },
      ],
    },
    socialLinks: [{ icon: "github", link: repo }],
    editLink: {
      pattern: `${repo}/edit/main/docs/:path`,
      text: "Edit this page on GitHub",
    },
    search: { provider: "local" },
    outline: { level: [2, 3] },
    footer: {
      message: "Released under the MIT or Apache-2.0 license.",
      copyright: "Built for axum, inspired by Elysia.",
    },
  },
});
