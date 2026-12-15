import { createApp } from "vue";
import { createPinia } from "pinia";
import "@fontsource-variable/inter/index.css";
import "element-plus/es/components/base/style/css";
import "element-plus/es/components/select/style/css";
import "element-plus/es/components/message/style/css";
import "element-plus/es/components/dialog/style/css";
import "./styles.scss";
import App from "./App.vue";
import router from "./router";
import { useSettingStore } from "./store/setting";
import { i18n } from "./locales";

const app = createApp(App);
app.use(createPinia()).use(i18n).use(router);

async function start() {
  await useSettingStore().load();
  await router.isReady();
  app.mount("#app");
}

start();
