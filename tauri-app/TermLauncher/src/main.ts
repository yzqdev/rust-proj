import { createApp } from "vue";
import { createPinia } from "pinia";
import ElementPlus from "element-plus";
import "element-plus/dist/index.css";
import "element-plus/theme-chalk/dark/css-vars.css";
import "./style.css";
import App from "./App.vue";
import { initTheme } from "./composables/useTheme";

initTheme();

const app = createApp(App);
app.use(createPinia());
app.use(ElementPlus);
app.mount("#app");
