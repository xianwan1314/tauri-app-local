<script setup>
import PatcherFormCard from "./components/patcher-form-card.vue";
import PatcherLogCard from "./components/patcher-log-card.vue";
import { useDashboardPatcher } from "./composables/use-dashboard-patcher";

const {
  form,
  selectedPatcherId,
  selectedPatcher,
  selectedCatalog,
  patcherOptions,
  resolvedKmiOptions,
  loadingKmis,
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
} = useDashboardPatcher();
</script>

<template>
  <section class="workbench">
    <div class="workspace-grid">
      <patcher-form-card
        v-model:selected-patcher-id="selectedPatcherId"
        :form="form"
        :selected-patcher="selectedPatcher"
        :selected-catalog="selectedCatalog"
        :patcher-options="patcherOptions"
        :resolved-kmi-options="resolvedKmiOptions"
        :loading-kmis="loadingKmis"
        :running="running"
        :has-boot-path="hasBootPath"
        :has-output-path="hasOutputPath"
        :can-patch="canPatch"
        :is-ksud-patcher="isKsudPatcher"
        :is-magisk-patcher="isMagiskPatcher"
        :catalog-available-text="catalogAvailableText"
        :catalog-unavailable-text="catalogUnavailableText"
        :boot-path-display="bootPathDisplay"
        :output-path-display="outputPathDisplay"
        @pick-boot-image="pickBootImage"
        @pick-output-image="pickOutputImage"
        @reveal-output="handleRevealOutput"
        @patch="handlePatch"
      />

      <patcher-log-card
        :running="running"
        :patch-result="patchResult"
        :combined-log-text="combinedLogText"
        :log-status-text="logStatusText"
        :log-status-type="logStatusType"
      />
    </div>
  </section>
</template>

<style scoped>
.workbench {
  display: grid;
  min-height: 0;
  height: calc(100vh - 100px);
  overflow: auto;
}

.workspace-grid {
  display: grid;
  align-items: stretch;
  min-height: 0;
  grid-template-columns: minmax(0, 1.55fr) minmax(390px, 0.95fr);
  gap: 18px;
}

@media (max-width: 1100px) {
  .workspace-grid {
    height: auto;
    grid-template-columns: 1fr;
  }
}
</style>
