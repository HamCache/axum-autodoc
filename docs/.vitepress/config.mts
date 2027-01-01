import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { defineConfig, type HeadConfig, type PageData } from "vitepress";
import { isFaqItem, type FaqItem } from "./theme/faq";

const manifest = await readFile(new URL("../../Cargo.toml", import.meta.url), "utf8");
const crateVersion = /^version = "(.+)"$/m.exec(manifest)?.[1];
if (crateVersion === undefined) throw new Error("Cargo.toml has no version for the navigation bar");

const repo = "https://github.com/HamCache/axum-autodoc";
const siteUrl = "https://axum-autodoc.hamcache.work";
const pirapUrl = "https://pirap.hamcache.work/";
const sponsorUrl = "https://github.com/sponsors/jirapat-su";
const siteName = "axum-autodoc";
const base = "/";
const description =
  "axum-autodoc is a Rust crate that turns plain axum handlers into an OpenAPI 3.2 document, a Scalar or Swagger UI page and a typed TypeScript client, with no per-handler annotations.";
const licenses = ["https://spdx.org/licenses/MIT.html", "https://spdx.org/licenses/Apache-2.0.html"];
const softwareId = `${siteUrl}/#software`;

const sidebar = [
  {
    text: "Getting started",
    items: [
      { text: "Why axum-autodoc", link: "/guide/why" },
      { text: "Quick start", link: "/guide/getting-started" },
      { text: "Add to an existing app", link: "/guide/existing-app" },
      { text: "Compatibility", link: "/guide/compatibility" },
    ],
  },
  {
    text: "Essentials",
    items: [
      { text: "What gets inferred", link: "/guide/inference" },
      { text: "Route details", link: "/guide/route-details" },
      { text: "Error responses", link: "/guide/error-responses" },
      { text: "Error format", link: "/guide/error-format" },
      { text: "Composing routers", link: "/guide/composition" },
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
      { text: "Webhooks", link: "/guide/webhooks" },
    ],
  },
  {
    text: "Output",
    items: [
      { text: "Documentation page", link: "/guide/documentation-page" },
      { text: "TypeScript client", link: "/guide/typescript-client" },
      { text: "Testing", link: "/guide/testing" },
      { text: "Call it from Pirap", link: "/guide/pirap" },
    ],
  },
  {
    text: "Production",
    items: [
      { text: "Production", link: "/guide/production" },
      { text: "Compile-time switch", link: "/guide/compile-time-switch" },
      { text: "Performance", link: "/guide/performance" },
      { text: "Troubleshooting", link: "/guide/troubleshooting" },
    ],
  },
  {
    text: "Switching",
    items: [
      { text: "Migrating from utoipa and aide", link: "/guide/migrating" },
      { text: "Upgrading from 0.3", link: "/guide/upgrading-from-0-3" },
      { text: "Upgrading from 0.2", link: "/guide/upgrading" },
    ],
  },
  {
    text: "Advanced",
    items: [
      { text: "Custom extractors", link: "/guide/custom-extractors" },
      { text: "Architecture", link: "/guide/architecture" },
    ],
  },
  {
    text: "Reference",
    items: [
      { text: "Examples", link: "/guide/examples" },
      { text: "Glossary", link: "/guide/glossary" },
      { text: "Sponsor", link: "/guide/sponsor" },
    ],
  },
];

interface PageInfo {
  title: string;
  description: string;
  faq: FaqItem[];
}

const pages = new Map<string, PageInfo>();

const faqItems = (pageData: PageData): FaqItem[] => {
  const faq: unknown = pageData.frontmatter.faq;
  return Array.isArray(faq) ? faq.filter(isFaqItem) : [];
};

const text = (value: unknown): string | undefined =>
  typeof value === "string" && value.length > 0 ? value : undefined;

const pagePath = (relativePath: string): string =>
  relativePath.replace(/(^|\/)index\.md$/, "$1").replace(/\.md$/, "");

const pageUrl = (relativePath: string): string => `${siteUrl}/${pagePath(relativePath)}`;

const jsonLdScript = (data: unknown): HeadConfig => [
  "script",
  { type: "application/ld+json" },
  JSON.stringify(data).replaceAll("<", "\\u003c"),
];

const pageTitle = (pageData: PageData): string =>
  text(pageData.frontmatter.title) ?? pageData.title;

const shareTitle = (pageData: PageData): string =>
  pageData.relativePath === "index.md" ? pageTitle(pageData) : `${pageTitle(pageData)} | ${siteName}`;

const pageDescription = (pageData: PageData): string =>
  text(pageData.frontmatter.description) ?? description;

const softwareNode = {
  "@type": "SoftwareSourceCode",
  "@id": softwareId,
  name: siteName,
  description,
  url: `${siteUrl}/`,
  programmingLanguage: "Rust",
  codeRepository: repo,
  license: licenses,
  keywords: "axum, openapi, swagger, scalar, typescript, rust",
};

const publisherNode = { "@type": "Organization", name: "HamCache", url: "https://github.com/HamCache" };

const structuredData = (pageData: PageData, url: string): unknown => {
  if (pageData.relativePath === "index.md") {
    return {
      "@context": "https://schema.org",
      "@graph": [
        softwareNode,
        {
          "@type": "WebSite",
          "@id": `${siteUrl}/#website`,
          name: siteName,
          url: `${siteUrl}/`,
          inLanguage: "en-US",
          publisher: publisherNode,
        },
      ],
    };
  }

  const questions = faqItems(pageData).map(({ q, a }) => ({
    "@type": "Question",
    name: q,
    acceptedAnswer: { "@type": "Answer", text: a },
  }));
  const modified = pageData.lastUpdated === undefined ? {} : { dateModified: new Date(pageData.lastUpdated).toISOString() };

  return {
    "@context": "https://schema.org",
    "@graph": [
      { "@type": "SoftwareSourceCode", "@id": softwareId, name: siteName },
      { "@type": "WebSite", "@id": `${siteUrl}/#website`, name: siteName },
      {
        "@type": "TechArticle",
        headline: shareTitle(pageData),
        description: pageDescription(pageData),
        url,
        mainEntityOfPage: url,
        inLanguage: "en-US",
        ...modified,
        author: publisherNode,
        publisher: publisherNode,
        about: { "@id": softwareId },
        isPartOf: { "@id": `${siteUrl}/#website` },
      },
      ...(questions.length > 0 ? [{ "@type": "FAQPage", mainEntity: questions }] : []),
    ],
  };
};

const absoluteLinks = (markdown: string, pageUrlValue: string): string =>
  markdown.replace(/(\]\()([^)\s]+)(\))/g, (match, open: string, target: string, close: string) =>
    /^https?:/.test(target) ? match : `${open}${new URL(target, pageUrlValue).href}${close}`,
  );

const markdownBody = (source: string, faq: FaqItem[], pageUrlValue: string): string =>
  absoluteLinks(source, pageUrlValue)
    .replace(/^---\n[\s\S]*?\n---\n+/, "")
    .replace("<Faq />", faq.map(({ q, a }) => `### ${q}\n\n${a}`).join("\n\n"))
    .trim();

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
    ["meta", { property: "og:site_name", content: siteName }],
    ["meta", { property: "og:locale", content: "en_US" }],
    ["meta", { property: "og:image", content: `${siteUrl}${base}social-preview.png` }],
    ["meta", { property: "og:image:alt", content: "axum-autodoc: OpenAPI inferred from axum handlers" }],
    ["meta", { name: "twitter:card", content: "summary_large_image" }],
    ["meta", { name: "twitter:image", content: `${siteUrl}${base}social-preview.png` }],
  ],
  sitemap: { hostname: siteUrl },
  titleTemplate: ":title | axum-autodoc",
  transformPageData(pageData) {
    pages.set(pageData.relativePath, { title: pageTitle(pageData), description: pageDescription(pageData), faq: faqItems(pageData) });
  },
  transformHead({ pageData, page }) {
    if (page === "404.md") return [["meta", { name: "robots", content: "noindex" }]];

    const url = pageUrl(pageData.relativePath);
    const title = shareTitle(pageData);
    const pageDesc = pageDescription(pageData);

    return [
      ["link", { rel: "canonical", href: url }],
      ["meta", { property: "og:type", content: pageData.relativePath === "index.md" ? "website" : "article" }],
      ["meta", { property: "og:title", content: title }],
      ["meta", { property: "og:description", content: pageDesc }],
      ["meta", { property: "og:url", content: url }],
      ["meta", { name: "twitter:title", content: title }],
      ["meta", { name: "twitter:description", content: pageDesc }],
      jsonLdScript(structuredData(pageData, url)),
    ];
  },
  async buildEnd(siteConfig) {
    const { srcDir, outDir } = siteConfig;
    const groups = sidebar.map((group) => {
      const links = group.items.map((item) => {
        const relativePath = `${item.link.slice(1)}.md`;
        return { name: item.text, relativePath, info: pages.get(relativePath) };
      });
      return { text: group.text, links };
    });

    const summary = [
      `# ${siteName}`,
      "",
      `> ${description}`,
      "",
      "axum-autodoc is a Rust crate for axum 0.8.4 or later. Handlers stay plain async functions: the OpenAPI document, request validation errors, security requirements and a typed TypeScript client are inferred from their signatures. It serves a Scalar or Swagger UI reference page, an OpenAPI 3.2 document (3.1 and 3.0 on request) and the client from the router itself. It is dual licensed MIT or Apache-2.0.",
      "",
    ];

    const sections = groups.flatMap((group) => [
      `## ${group.text}`,
      "",
      ...group.links.map(({ name, relativePath, info }) => {
        const note = info === undefined ? "" : `: ${info.description}`;
        return `- [${name}](${siteUrl}/${pagePath(relativePath)}.md)${note}`;
      }),
      "",
    ]);

    const links = [
      "## Links",
      "",
      `- [Documentation home](${siteUrl}/): the full site`,
      `- [Source code](${repo}): GitHub repository`,
      "- [crates.io](https://crates.io/crates/axum-autodoc): the published crate",
      "- [API reference](https://docs.rs/axum-autodoc): Rust API documentation on docs.rs",
      `- [Changelog](${repo}/blob/main/CHANGELOG.md): release notes`,
      `- [Sponsor](${sponsorUrl}): support the work through GitHub Sponsors`,
      `- [Pirap](${pirapUrl}): the sister project, an API client for macOS that is in development`,
      "",
    ];

    await writeFile(path.join(outDir, "llms.txt"), [...summary, ...sections, ...links].join("\n"));

    const full: string[] = [...summary];
    for (const { links: groupLinks } of groups) {
      for (const { relativePath } of groupLinks) {
        const source = await readFile(path.join(srcDir, relativePath), "utf8");
        const body = markdownBody(source, pages.get(relativePath)?.faq ?? [], pageUrl(relativePath));
        full.push(`Source: ${siteUrl}/${pagePath(relativePath)}`, "", body, "");
        const target = path.join(outDir, relativePath);
        await mkdir(path.dirname(target), { recursive: true });
        await writeFile(target, `${body}\n`);
      }
    }
    await writeFile(path.join(outDir, "llms-full.txt"), full.join("\n"));
  },
  markdown: {
    theme: { light: "github-light-high-contrast", dark: "github-dark-dimmed" },
  },
  themeConfig: {
    logo: "/logo.svg",
    siteTitle: "axum-autodoc",
    nav: [
      { text: "Guide", link: "/guide/getting-started", activeMatch: "/guide/" },
      { text: "Examples", link: "/guide/examples" },
      { text: "Troubleshooting", link: "/guide/troubleshooting" },
      { text: "API reference", link: "https://docs.rs/axum-autodoc" },
      { text: "Pirap", link: pirapUrl },
      {
        text: crateVersion,
        items: [
          { text: "Changelog", link: `${repo}/blob/main/CHANGELOG.md` },
          { text: "crates.io", link: "https://crates.io/crates/axum-autodoc" },
          { text: "Sponsor", link: "/guide/sponsor" },
        ],
      },
    ],
    sidebar: { "/guide/": sidebar },
    socialLinks: [{ icon: "github", link: repo }],
    editLink: {
      pattern: `${repo}/edit/main/docs/:path`,
      text: "Edit this page on GitHub",
    },
    search: { provider: "local" },
    outline: { level: [2, 3] },
    footer: {
      message: `Released under the MIT or Apache-2.0 license. Sister project: <a href="${pirapUrl}">Pirap</a>. <a href="${sponsorUrl}">Sponsor the work</a>.`,
      copyright: "Built for axum, inspired by Elysia.",
    },
  },
});
