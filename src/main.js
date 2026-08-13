import { createApp } from "vue";
import App from "./App.vue";
import { setupElementPlus } from "@/plugins/element-plus";
import router from "@/router";
import { store } from "@/stores";
import "@/styles/index.css";

const app = createApp(App);

document.addEventListener('contextmenu', (event) => {
  event.preventDefault();
});

app.use(store);
app.use(router);
setupElementPlus(app);

app.mount("#app");
