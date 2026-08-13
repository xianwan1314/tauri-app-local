import AppLayout from "@/layouts/app-layout.vue";

export const routes = [
  {
    path: "/",
    component: AppLayout,
    redirect: "/dashboard",
    children: [
      {
        path: "dashboard",
        name: "dashboard",
        component: () => import("@/views/dashboard/index.vue"),
        meta: {
          title: "控制台",
        },
      },
      {
        path: "examples",
        name: "examples",
        component: () => import("@/views/examples/index.vue"),
        meta: {
          title: "基础配置",
        },
      },
    ],
  },
  {
    path: "/:pathMatch(.*)*",
    name: "not-found",
    component: () => import("@/views/not-found/index.vue"),
    meta: {
      title: "页面不存在",
    },
  },
];
