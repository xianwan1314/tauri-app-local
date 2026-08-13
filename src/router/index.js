import { createRouter, createWebHashHistory } from "vue-router";
import { APP_TITLE } from "@/constants/app";
import { routes } from "./routes";

const router = createRouter({
  history: createWebHashHistory(),
  routes,
  scrollBehavior() {
    return {
      top: 0,
    };
  },
});

router.afterEach((to) => {
  document.title = to.meta?.title ? `${to.meta.title} | ${APP_TITLE}` : APP_TITLE;
});

export default router;
