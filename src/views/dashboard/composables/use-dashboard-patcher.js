import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from "vue";
import { ElLoading, ElMessage, ElMessageBox } from "element-plus";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { PATCHERS } from "@/constants/patchers";
import {
  getSupportedKmis,
  getPatcherCatalog,
  revealInExplorer,
  runBootPatch,
} from "@/services/local-patcher";

function buildDefaultOutputPath(bootPath, outputSuffix) {
  if (!bootPath) {
    return "";
  }

  const normalizedPath = bootPath.replaceAll("/", "\\");
  const parts = normalizedPath.split("\\");
  const fileName = parts.pop() || "patched.img";
  const directory = parts.join("\\");
  const stem = fileName.replace(/\.[^.]+$/, "");
  const nextFileName = `${stem}-${outputSuffix}.img`;

  return directory ? `${directory}\\${nextFileName}` : nextFileName;
}

function normalizeErrorMessage(error) {
  if (typeof error === "string") {
    return error;
  }

  return error?.message || "执行过程中发生未知错误";
}

function appendLogChunk(target, message) {
  if (!message?.length) {
    return;
  }

  target.value = target.value ? `${target.value}\n${message}` : message;
}

export function useDashboardPatcher() {
  const catalog = ref([]);
  const kmiOptions = ref([]);
  const loadingCatalog = ref(false);
  const loadingKmis = ref(false);
  const loadingOutputPath = ref(false);
  const running = ref(false);
  const selectedPatcherId = ref(PATCHERS[0].id);
  const patchResult = ref(null);
  const liveLog = ref("");
  const outputPathAutoFilled = ref(true);
  let outputPathLoadingInstance = null;
  let unlistenBootPatchLog = null;

  const form = reactive({
    bootPath: "",
    outputPath: "",
    superkey: "su",
    kmi: "",
    cmdline: "",
    allowShell: false,
    enableAdbd: false,
    extraKptoolsArg: "",
    keepVerity: false,
    keepForceEncrypt: false,
    patchVbmeta: false,
    recoveryMode: false,
    legacySar: false,
  });

  const selectedPatcher = computed(
    () => PATCHERS.find((item) => item.id === selectedPatcherId.value) || PATCHERS[0],
  );

  const selectedCatalog = computed(
    () => catalog.value.find((item) => item.id === selectedPatcherId.value) || null,
  );

  const hasBootPath = computed(() => Boolean(form.bootPath.trim()));
  const hasOutputPath = computed(() => Boolean(form.outputPath.trim()));
  const isKsudPatcher = computed(() => selectedPatcher.value.family === "ksud");
  const isMagiskPatcher = computed(() => selectedPatcher.value.family === "magisk");
  const canPatch = computed(
    () =>
      Boolean(selectedCatalog.value?.available) && hasBootPath.value && hasOutputPath.value,
  );
  const catalogAvailableText = computed(() =>
    isMagiskPatcher.value ? "本地资源完整" : "本地可执行",
  );
  const catalogUnavailableText = computed(() =>
    isMagiskPatcher.value ? "缺少执行文件或 APK" : "缺少执行文件",
  );

  const patcherOptions = computed(() =>
    PATCHERS.map((item) => {
      const status = catalog.value.find((entry) => entry.id === item.id);

      return {
        label: `${item.name}`,
        value: item.id,
        available: status?.available ?? false,
      };
    }),
  );

  const resolvedKmiOptions = computed(() => [
    {
      label: "自动判断",
      value: "",
    },
    ...kmiOptions.value.map((item) => ({
      label: item,
      value: item,
    })),
  ]);

  const outputPreviewName = computed(() => {
    if (form.outputPath) {
      return form.outputPath;
    }

    if (!form.bootPath) {
      return "尚未选择输出文件";
    }

    return buildDefaultOutputPath(form.bootPath, selectedPatcher.value.outputSuffix);
  });

  const bootPathDisplay = computed(() =>
    hasBootPath.value ? form.bootPath : "选择 boot.img 或 init_boot.img",
  );

  const outputPathDisplay = computed(() => {
    if (!hasBootPath.value) {
      return "请先选择输入镜像";
    }

    return hasOutputPath.value ? form.outputPath : "选择修补后的输出路径";
  });

  async function refreshOutputPath() {
    if (!outputPathAutoFilled.value || !form.bootPath) {
      return;
    }

    outputPathLoadingInstance?.close();
    loadingOutputPath.value = true;
    outputPathLoadingInstance = ElLoading.service({
      lock: true,
      text: "正在计算输出文件...",
      background: "rgba(255, 255, 255, 0.55)",
    });

    try {
      form.outputPath = buildDefaultOutputPath(form.bootPath, selectedPatcher.value.outputSuffix);
    } finally {
      outputPathLoadingInstance?.close();
      outputPathLoadingInstance = null;
      loadingOutputPath.value = false;
    }
  }

  const combinedLogText = computed(() => {
    return liveLog.value || patchResult.value?.log || "命令准备中...";
  });

  const logStatusText = computed(() => {
    if (running.value) {
      return "执行中";
    }

    if (patchResult.value?.success) {
      return "执行成功";
    }

    if (patchResult.value) {
      return "执行失败";
    }

    return "暂无执行记录";
  });

  const logStatusType = computed(() => {
    if (running.value) {
      return "warning";
    }

    if (patchResult.value?.success) {
      return "success";
    }

    if (patchResult.value) {
      return "danger";
    }

    return "info";
  });

  async function refreshCatalog() {
    loadingCatalog.value = true;

    try {
      catalog.value = await getPatcherCatalog();
    } catch (error) {
      ElMessage.error(error?.message || "读取本地修补器状态失败");
    } finally {
      loadingCatalog.value = false;
    }
  }

  async function refreshKmiOptions() {
    if (!isKsudPatcher.value) {
      kmiOptions.value = [];
      form.kmi = "";
      return;
    }

    loadingKmis.value = true;

    try {
      const supportedKmis = await getSupportedKmis(selectedPatcher.value.id);
      kmiOptions.value = supportedKmis;

      if (form.kmi && !supportedKmis.includes(form.kmi)) {
        form.kmi = "";
      }
    } catch (error) {
      kmiOptions.value = [];
      form.kmi = "";
      ElMessage.error(error?.message || "读取 KMI 列表失败");
    } finally {
      loadingKmis.value = false;
    }
  }

  async function pickBootImage() {
    const selected = await open({
      title: "选择 boot.img 或 init_boot.img",
      filters: [
        {
          name: "Boot Image",
          extensions: ["img"],
        },
      ],
    });

    if (typeof selected === "string" && selected) {
      form.bootPath = selected;
      outputPathAutoFilled.value = true;
      void refreshOutputPath();
    }
  }

  async function pickOutputImage() {
    if (!hasBootPath.value) {
      ElMessage.warning("请先选择输入镜像");
      return;
    }

    const selected = await save({
      title: "选择修补后输出文件",
      defaultPath: outputPreviewName.value,
      filters: [
        {
          name: "Boot Image",
          extensions: ["img"],
        },
      ],
    });

    if (selected) {
      outputPathAutoFilled.value = false;
      form.outputPath = selected;
    }
  }

  async function handleRevealOutput() {
    const path = patchResult.value?.outputPath || form.outputPath;

    if (!path) {
      ElMessage.warning("当前还没有可打开的输出路径");
      return;
    }

    try {
      await revealInExplorer(path);
    } catch (error) {
      ElMessage.error(error?.message || "打开输出位置失败");
    }
  }

  function buildRequestPayload() {
    return {
      patcherId: selectedPatcher.value.id,
      bootPath: form.bootPath.trim(),
      outputPath: form.outputPath.trim(),
      superkey: form.superkey.trim(),
      kmi: form.kmi.trim(),
      cmdline: form.cmdline.trim(),
      allowShell: form.allowShell,
      enableAdbd: form.enableAdbd,
      extraKptoolsArg: form.extraKptoolsArg.trim(),
      keepVerity: form.keepVerity,
      keepForceEncrypt: form.keepForceEncrypt,
      patchVbmeta: form.patchVbmeta,
      recoveryMode: form.recoveryMode,
      legacySar: form.legacySar,
    };
  }

  async function showPatchSuccessNotice() {
    await ElMessageBox.alert(
      [
        "修补已完成。",
        "请自行刷入修补后的镜像文件。",
        `同时还需要安装 bin 目录下与当前方案“${selectedPatcher.value.name}”对应的 APK，才能配合正常使用。`,
      ].join("\n"),
      "后续操作提示",
      {
        confirmButtonText: "我知道了",
        type: "success",
      },
    );
  }

  async function handlePatch() {
    if (!selectedCatalog.value?.available) {
      ElMessage.warning("当前方案缺少本地执行文件或 APK，无法执行修补");
      return;
    }

    if (!form.bootPath.trim()) {
      ElMessage.warning("请先选择 boot.img 或 init_boot.img");
      return;
    }

    if (!form.outputPath.trim()) {
      ElMessage.warning("请先选择输出文件");
      return;
    }

    patchResult.value = null;
    running.value = true;
    liveLog.value = "";

    try {
      patchResult.value = await runBootPatch(buildRequestPayload());

      if (patchResult.value?.success) {
        ElMessage.success("本地修补已完成");
        await showPatchSuccessNotice();
      } else {
        ElMessage.error("修补器执行失败，请查看日志输出");
      }
    } catch (error) {
      patchResult.value = {
        success: false,
        exitCode: -1,
        log: normalizeErrorMessage(error),
        outputPath: form.outputPath,
      };
      ElMessage.error(normalizeErrorMessage(error));
    } finally {
      running.value = false;
    }
  }

  onMounted(() => {
    refreshCatalog();
  });

  onMounted(async () => {
    unlistenBootPatchLog = await listen("boot-patch-log", async (event) => {
      const payload = event.payload;

      if (!payload || typeof payload !== "object") {
        return;
      }

      appendLogChunk(liveLog, payload.message || "");
    });
  });

  onBeforeUnmount(() => {
    unlistenBootPatchLog?.();
  });

  watch(
    selectedPatcherId,
    () => {
      refreshKmiOptions();

      void refreshOutputPath();
    },
    { immediate: true },
  );

  watch(
    () => form.bootPath,
    (next, previous) => {
      if (next === previous) {
        return;
      }

      if (!next) {
        form.outputPath = "";
        outputPathAutoFilled.value = true;
        return;
      }

      void refreshOutputPath();
    },
  );

  return {
    form,
    selectedPatcherId,
    selectedPatcher,
    selectedCatalog,
    patcherOptions,
    resolvedKmiOptions,
    loadingKmis,
    loadingOutputPath,
    running,
    patchResult,
    hasBootPath,
    hasOutputPath,
    canPatch,
    isKsudPatcher,
    isMagiskPatcher,
    catalogAvailableText,
    catalogUnavailableText,
    bootPathDisplay,
    outputPathDisplay,
    combinedLogText,
    logStatusText,
    logStatusType,
    pickBootImage,
    pickOutputImage,
    handleRevealOutput,
    handlePatch,
  };
}
