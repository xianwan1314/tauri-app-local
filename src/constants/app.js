export const APP_TITLE = "Boot Patch Workbench";

export const APP_SUBTITLE =
  "只要还有别的登场人物，就会有别的故事存在。";

export const APP_BADGES = [
  { label: "纯本地修补", tone: "violet" },
  { label: "离线工具链", tone: "blue" },
  { label: "无云端上传", tone: "green" },
  { label: "支持多方案切换", tone: "amber" },
];

export const SAFETY_NOTES = [
  "修补前请自行备份原始 boot.img 或 init_boot.img。",
  "不同方案对内核版本、KMI 和附加参数要求不同，请先确认你的设备环境。",
  "输出文件默认由你手动指定，建议单独放入可追踪的目录，避免覆盖原始镜像。",
];
