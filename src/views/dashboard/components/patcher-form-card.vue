<script setup>
import { computed } from "vue";

const props = defineProps({
  form: {
    type: Object,
    required: true,
  },
  selectedPatcherId: {
    type: String,
    required: true,
  },
  selectedPatcher: {
    type: Object,
    required: true,
  },
  selectedCatalog: {
    type: Object,
    default: null,
  },
  patcherOptions: {
    type: Array,
    required: true,
  },
  resolvedKmiOptions: {
    type: Array,
    required: true,
  },
  loadingKmis: {
    type: Boolean,
    default: false,
  },
  running: {
    type: Boolean,
    default: false,
  },
  hasBootPath: {
    type: Boolean,
    default: false,
  },
  hasOutputPath: {
    type: Boolean,
    default: false,
  },
  canPatch: {
    type: Boolean,
    default: false,
  },
  isKsudPatcher: {
    type: Boolean,
    default: false,
  },
  isMagiskPatcher: {
    type: Boolean,
    default: false,
  },
  catalogAvailableText: {
    type: String,
    required: true,
  },
  catalogUnavailableText: {
    type: String,
    required: true,
  },
  bootPathDisplay: {
    type: String,
    required: true,
  },
  outputPathDisplay: {
    type: String,
    required: true,
  },
});

const emit = defineEmits([
  "update:selectedPatcherId",
  "pick-boot-image",
  "pick-output-image",
  "reveal-output",
  "patch",
]);

const selectedPatcherIdModel = computed({
  get() {
    return props.selectedPatcherId;
  },
  set(value) {
    emit("update:selectedPatcherId", value);
  },
});

const catalogChipClass = computed(() =>
  props.selectedCatalog?.available ? "app-chip--green" : "app-chip--rose",
);
</script>

<template>
  <el-card class="workspace-card apple-surface workspace-card--form" shadow="never">
    <template #header>
      <div class="panel-header-row">
        <div>
          <p class="panel-kicker">Command Builder</p>
        </div>

        <el-space wrap>
          <el-tag effect="plain" round class="app-chip" :class="catalogChipClass">
            {{ selectedCatalog?.available ? catalogAvailableText : catalogUnavailableText }}
          </el-tag>
          <el-button plain round class="app-chip app-chip--blue" @click="emit('reveal-output')">
            打开输出位置
          </el-button>
        </el-space>
      </div>
    </template>

    <el-form label-position="top" class="patch-form">
      <el-row :gutter="18">
        <el-col :span="24">
          <el-form-item label="修补方案">
            <el-select v-model="selectedPatcherIdModel" class="full-width">
              <el-option
                v-for="item in patcherOptions"
                :key="item.value"
                :label="item.label"
                :value="item.value"
              >
                <div class="option-row">
                  <span>{{ item.label }}</span>
                  <el-tag
                    :type="item.available ? 'success' : 'danger'"
                    effect="plain"
                    size="small"
                    round
                  >
                    {{ item.available ? "可用" : "缺失" }}
                  </el-tag>
                </div>
              </el-option>
            </el-select>
          </el-form-item>
        </el-col>

        <el-col :span="24">
          <el-form-item label="输入镜像">
            <div class="full-width">
              <el-input
                :model-value="bootPathDisplay"
                readonly
                placeholder="选择 boot.img 或 init_boot.img"
              />
              <el-button plain @click="emit('pick-boot-image')">
                {{ hasBootPath ? "已选择" : "选择文件" }}
              </el-button>
            </div>
          </el-form-item>
        </el-col>

        <el-col :span="24">
          <el-form-item label="输出文件">
            <div class="full-width">
              <el-input
                :model-value="outputPathDisplay"
                :disabled="!hasBootPath"
                readonly
                placeholder="选择修补后的输出路径"
              />
              <el-button plain :disabled="!hasBootPath" @click="emit('pick-output-image')">
                {{ hasOutputPath ? "已选择" : "选择输出" }}
              </el-button>
            </div>
          </el-form-item>
        </el-col>

        <el-col :span="24" v-if="isKsudPatcher">
          <el-form-item label="KMI">
            <el-select
              v-model="form.kmi"
              class="full-width"
              filterable
              :disabled="!isKsudPatcher"
              :loading="loadingKmis"
              :placeholder="
                isKsudPatcher ? '从 exe 读取支持的 KMI 列表' : '当前方案无需设置 KMI'
              "
            >
              <el-option
                v-for="item in resolvedKmiOptions"
                :key="`${item.label}-${item.value}`"
                :label="item.label"
                :value="item.value"
              />
            </el-select>
          </el-form-item>
        </el-col>

        <el-col v-if="selectedPatcher.supportsSuperkey" :span="24">
          <el-form-item label="SuperKey">
            <el-input v-model="form.superkey" placeholder="默认 su" />
          </el-form-item>
        </el-col>

        <el-col
          v-if="isKsudPatcher"
          :lg="selectedPatcher.supportsSuperkey ? 16 : 24"
          :span="24"
        >
          <el-form-item label="附加 cmdline">
            <el-input v-model="form.cmdline" placeholder="可选，追加到 boot header" />
          </el-form-item>
        </el-col>

        <el-col v-if="selectedPatcher.supportsKptoolsArg" :span="24">
          <el-form-item label="kptools 传参">
            <el-input
              v-model="form.extraKptoolsArg"
              placeholder="可选，原样转发到 kptools unpack / patch"
            />
          </el-form-item>
        </el-col>

        <el-col v-if="isKsudPatcher" :span="24">
          <el-form-item label="ksud 选项">
            <div class="switch-group">
              <div class="switch-tile">
                <span>allow shell</span>
                <el-switch v-model="form.allowShell" />
              </div>
              <div class="switch-tile">
                <span>enable adbd</span>
                <el-switch v-model="form.enableAdbd" />
              </div>
            </div>
          </el-form-item>
        </el-col>

        <template v-if="isMagiskPatcher">
          <el-col :span="24">
            <el-form-item label="Magisk 选项">
              <div class="switch-group switch-group--triple">
                <div class="switch-tile">
                  <span>keep verity</span>
                  <el-switch v-model="form.keepVerity" />
                </div>
                <div class="switch-tile">
                  <span>keep force encrypt</span>
                  <el-switch v-model="form.keepForceEncrypt" />
                </div>
                <div class="switch-tile">
                  <span>patch vbmeta</span>
                  <el-switch v-model="form.patchVbmeta" />
                </div>
                <div class="switch-tile">
                  <span>recovery mode</span>
                  <el-switch v-model="form.recoveryMode" />
                </div>
                <div class="switch-tile">
                  <span>legacy SAR</span>
                  <el-switch v-model="form.legacySar" />
                </div>
              </div>
            </el-form-item>
          </el-col>
        </template>

        <el-col :span="24">
          <div class="action-row">
            <el-button
              type="primary"
              size="large"
              :loading="running"
              :disabled="!canPatch"
              @click="emit('patch')"
            >
              开始本地修补
            </el-button>
          </div>
        </el-col>
      </el-row>
    </el-form>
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

.workspace-card--form {
  min-height: 0;
}

.workspace-card--form :deep(.el-card__body) {
  overflow: auto;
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

.patch-form {
  position: relative;
  z-index: 1;
}

.patch-form :deep(.el-form-item) {
  margin-bottom: 16px;
}

.patch-form :deep(.el-form-item__label) {
  color: var(--app-text-secondary);
  font-weight: 600;
}

.patch-form :deep(.el-input__wrapper),
.patch-form :deep(.el-select__wrapper) {
  width: 100%;
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.82);
  box-shadow:
    0 0 0 1px rgba(193, 203, 226, 0.62) inset,
    0 4px 14px rgba(123, 140, 183, 0.05);
}

.patch-form :deep(.el-input__wrapper:hover),
.patch-form :deep(.el-select__wrapper:hover) {
  box-shadow:
    0 0 0 1px rgba(119, 138, 245, 0.42) inset,
    0 4px 14px rgba(123, 140, 183, 0.08);
}

.patch-form :deep(.el-input.is-disabled .el-input__wrapper) {
  background: rgba(247, 249, 253, 0.9);
}

.patch-form :deep(.el-input.is-disabled .el-input__inner) {
  color: var(--app-text-tertiary);
  -webkit-text-fill-color: var(--app-text-tertiary);
  cursor: not-allowed;
}

.patch-form :deep(.el-input__inner[readonly]) {
  cursor: default;
}

.full-width {
  width: 100%;
  display: flex;
  flex-shrink: 0;
}

.full-width > button {
  margin-left: 12px;
}

.option-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.switch-group {
  width: 100%;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 12px;
}

.switch-group--triple {
  grid-template-columns: repeat(3, minmax(0, 1fr));
}

.switch-tile {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 56px;
  padding: 0 16px;
  border: 1px solid rgba(197, 205, 225, 0.58);
  border-radius: 18px;
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.82), rgba(247, 249, 253, 0.76));
  color: var(--app-text-secondary);
}

.action-row {
  display: flex;
  justify-content: center;
}

@media (max-width: 768px) {
  .switch-group,
  .switch-group--triple {
    grid-template-columns: 1fr;
  }

  .panel-header-row {
    flex-direction: column;
    align-items: stretch;
  }
}
</style>
