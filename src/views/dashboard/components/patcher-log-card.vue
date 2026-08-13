<script setup>
import { computed } from "vue";
import { nextTick, ref, watch } from "vue";

const props = defineProps({
  running: {
    type: Boolean,
    default: false,
  },
  patchResult: {
    type: Object,
    default: null,
  },
  combinedLogText: {
    type: String,
    required: true,
  },
  logStatusText: {
    type: String,
    required: true,
  },
  logStatusType: {
    type: String,
    required: true,
  },
});

const logOutputRef = ref(null);
const logChipClass = computed(() => {
  if (props.logStatusType === "success") {
    return "app-chip--green";
  }

  if (props.logStatusType === "warning") {
    return "app-chip--amber";
  }

  if (props.logStatusType === "danger") {
    return "app-chip--rose";
  }

  return "app-chip--blue";
});

async function scrollLogToBottom() {
  await nextTick();

  const element = logOutputRef.value;

  if (!element) {
    return;
  }

  element.scrollTop = element.scrollHeight;
}

watch(
  () => props.combinedLogText,
  () => {
    scrollLogToBottom();
  },
);

watch(
  () => props.running,
  () => {
    scrollLogToBottom();
  },
);
</script>

<template>
  <el-card class="workspace-card apple-surface workspace-card--log" shadow="never">
    <template #header>
      <div class="panel-header-row">
        <div>
          <p class="panel-kicker">Execution Log</p>
        </div>

        <el-tag effect="plain" round class="app-chip" :class="logChipClass">
          {{ logStatusText }}
        </el-tag>
      </div>
    </template>

    <el-empty
      v-if="!patchResult && !running"
      description="执行修补后，这里会展示完整执行日志。"
    />

    <pre
      v-else
      ref="logOutputRef"
      class="log-output"
      :class="{ 'log-output--error': patchResult && !patchResult.success && !running }"
    ><code>{{ combinedLogText }}</code></pre>
  </el-card>
</template>

<style scoped>
.apple-surface {
  position: relative;
}

.apple-surface::before {
  content: "";
  position: absolute;
  inset: 0;
  border-radius: inherit;
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.66), rgba(255, 255, 255, 0.12));
  pointer-events: none;
  opacity: 0.72;
}

.workspace-card {
  display: flex;
  flex-direction: column;
  min-height: 0;
  border: 1px solid rgba(200, 208, 226, 0.56);
  border-radius: 15px;
  background: rgba(255, 255, 255, 0.76);
  box-shadow: var(--app-shadow);
  backdrop-filter: blur(18px);
  transition: transform 180ms ease, box-shadow 180ms ease;
}

.workspace-card:hover {
  transform: translateY(-1px);
  box-shadow: 0 22px 54px rgba(88, 104, 139, 0.1);
}

.workspace-card--log {
  height: 100%;
  min-height: 0;
  overflow: hidden;
}

.workspace-card--log :deep(.el-card__body) {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-height: 0;
  overflow: hidden;
  position: relative;
  z-index: 1;
}

.workspace-card--log :deep(.el-empty),
.workspace-card--log :deep(.log-output) {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-height: 0;
}

.panel-header-row {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.panel-kicker {
  margin: 0;
  color: var(--app-text-tertiary);
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.18em;
  text-transform: uppercase;
}

.log-output {
  height: 100%;
  min-height: 0;
  margin: 0;
  padding: 16px 18px;
  overflow: auto;
  border: 1px solid rgba(204, 211, 230, 0.72);
  border-radius: 22px;
  background:
    linear-gradient(180deg, rgba(251, 252, 255, 0.96), rgba(245, 248, 253, 0.9));
  color: #24324c;
  font-size: 13px;
  line-height: 1.75;
  white-space: pre-wrap;
  word-break: break-word;
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.92),
    0 10px 24px rgba(107, 124, 165, 0.06);
}

.log-output--error {
  border-color: rgba(238, 196, 196, 0.72);
  background: linear-gradient(180deg, rgba(255, 251, 251, 0.96), rgba(255, 244, 244, 0.92));
  color: #a13939;
}

@media (max-width: 1100px) {
  .workspace-card--log :deep(.el-card__body) {
    overflow: visible;
  }

  .log-output {
    min-height: 280px;
  }
}

@media (max-width: 768px) {
  .panel-header-row {
    flex-direction: column;
    align-items: stretch;
  }
}
</style>
