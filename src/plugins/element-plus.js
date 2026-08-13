import ElementPlus from "element-plus";
import zhCn from "element-plus/es/locale/lang/zh-cn";
import * as ElementPlusIconsVue from "@element-plus/icons-vue";
import "element-plus/dist/index.css";

export function setupElementPlus(app) {
  Object.entries(ElementPlusIconsVue).forEach(([name, component]) => {
    app.component(name, component);
  });

  app.use(ElementPlus, {
    locale: zhCn,
  });
}
