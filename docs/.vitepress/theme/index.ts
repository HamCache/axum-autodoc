import type { Theme } from "vitepress";
import DefaultTheme from "vitepress/theme";
import { onMounted, watch } from "vue";
import { useRoute } from "vitepress";
import SectionHead from "./components/SectionHead.vue";
import Split from "./components/Split.vue";
import Compare from "./components/Compare.vue";
import RouteChips from "./components/RouteChips.vue";
import AlsoInTheBox from "./components/AlsoInTheBox.vue";
import CallToAction from "./components/CallToAction.vue";
import Faq from "./components/Faq.vue";
import "./style.css";

const markMain = () => {
  const content = document.getElementById("VPContent");
  if (content === null) return;
  if (document.querySelector("main")) content.removeAttribute("role");
  else content.setAttribute("role", "main");
};

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component("SectionHead", SectionHead);
    app.component("Split", Split);
    app.component("Compare", Compare);
    app.component("RouteChips", RouteChips);
    app.component("AlsoInTheBox", AlsoInTheBox);
    app.component("CallToAction", CallToAction);
    app.component("Faq", Faq);
  },
  setup() {
    const route = useRoute();
    onMounted(markMain);
    watch(() => route.path, markMain, { flush: "post" });
  },
} satisfies Theme;
