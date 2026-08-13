import AppLayout from "@/layouts/app-layout.vue";

export const routes = [
  {
    path: "/",
    component: AppLayout,
    children: [
      {
        path: "",
        name: "dashboard",
        component: () => import("@/views/dashboard/index.vue"),
        meta: {
          title: "Boot Patch Workbench",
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
