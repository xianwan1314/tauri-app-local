<script setup>
import { onBeforeUnmount, onMounted, ref } from "vue";
import { APP_BADGES, APP_SUBTITLE } from "@/constants/app";
import { getSaying } from "@/services/modules/saying";

const heroDescription = ref(APP_SUBTITLE);
const badgeToneClasses = {
  violet: "shell-badge--violet",
  blue: "shell-badge--blue",
  green: "shell-badge--green",
  amber: "shell-badge--amber",
};

let sayingTimerId = null;
let sayingAbortController = null;

async function fetchHeroDescription() {
  sayingAbortController?.abort();
  sayingAbortController = new AbortController();

  try {
    const nextSaying = await getSaying(sayingAbortController.signal);

    if (nextSaying) {
      heroDescription.value = nextSaying;
    }
  } catch (error) {
    if (error?.name !== "AbortError") {
      console.error("获取一言文案失败", error);
    }
  }
}

onMounted(() => {
  fetchHeroDescription();
  sayingTimerId = window.setInterval(fetchHeroDescription, 5000);
});

onBeforeUnmount(() => {
  if (sayingTimerId) {
    window.clearInterval(sayingTimerId);
  }

  sayingAbortController?.abort();
});
</script>

<template>
  <div class="app-shell">
    <header class="shell-hero">

      <div class="shell-hero__inner">
        <div class="shell-hero__copy">
          <div class="shell-hero__description-wrap">
            <Transition name="hero-description" mode="out-in">
              <p :key="heroDescription" class="shell-hero__description">
                {{ heroDescription }}
              </p>
            </Transition>
          </div>

          <el-space wrap class="shell-hero__badges">
            <el-tag
              v-for="item in APP_BADGES"
              :key="item.label"
              effect="plain"
              round
              size="large"
              :class="['shell-badge', badgeToneClasses[item.tone]]"
            >
              {{ item.label }}
            </el-tag>
          </el-space>
        </div>
      </div>
    </header>

    <main class="shell-main">
      <router-view />
    </main>
  </div>
</template>

<style scoped>
.app-shell {
  display: flex;
  flex-direction: column;
  height: 100vh;
  overflow: hidden;
  box-sizing: border-box;
  padding: 12px;
}

.shell-hero {
  position: relative;
  overflow: hidden;
  background:
    linear-gradient(180deg, rgba(250, 251, 255, 0.96), rgba(244, 247, 255, 0.94)),
    radial-gradient(circle at 10% 10%, rgba(167, 184, 255, 0.18), transparent 32%),
    radial-gradient(circle at 88% 0%, rgba(175, 224, 217, 0.14), transparent 28%);
    margin-bottom: 20px;
    border-radius: 12px;
}

.shell-hero__inner {
  position: relative;
  z-index: 1;
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  margin: 0 auto;
  padding: 0 12px;
  box-sizing: border-box;
}

.shell-hero__copy {
  animation: hero-rise 520ms ease both;
}

.shell-hero__description {
  width: 100%;
  margin: 0;
  color: #596887;
  font-size: 15px;
  line-height: 1.85;
}

.shell-hero__description-wrap {
  display: grid;
  align-items: start;
  width: 100%;
  min-height: calc(15px * 1.85);
  margin-top: 6px;
}

.shell-hero__description-wrap :deep(.hero-description-enter-active),
.shell-hero__description-wrap :deep(.hero-description-leave-active) {
  transition:
    opacity 240ms ease,
    transform 240ms ease,
    filter 240ms ease;
}

.shell-hero__description-wrap :deep(.hero-description-enter-from),
.shell-hero__description-wrap :deep(.hero-description-leave-to) {
  opacity: 0;
  filter: blur(6px);
}

.shell-hero__description-wrap :deep(.hero-description-enter-from) {
  transform: translateY(8px);
}

.shell-hero__description-wrap :deep(.hero-description-leave-to) {
  transform: translateY(-8px);
}

.shell-hero__description-wrap :deep(.hero-description-enter-to),
.shell-hero__description-wrap :deep(.hero-description-leave-from) {
  opacity: 1;
  transform: translateY(0);
  filter: blur(0);
}

.shell-hero__badges {
  margin-top: 8px;
}

.shell-badge {
  box-shadow: 0 8px 22px rgba(123, 144, 190, 0.08);
  backdrop-filter: blur(10px);
}

.shell-badge--violet {
  border-color: rgba(186, 170, 255, 0.42);
  background: linear-gradient(180deg, rgba(247, 242, 255, 0.95), rgba(235, 224, 255, 0.88));
  color: #7a4fe0;
}

.shell-badge--blue {
  border-color: rgba(157, 201, 255, 0.42);
  background: linear-gradient(180deg, rgba(242, 248, 255, 0.96), rgba(223, 238, 255, 0.9));
  color: #2f73d9;
}

.shell-badge--green {
  border-color: rgba(153, 223, 198, 0.42);
  background: linear-gradient(180deg, rgba(241, 253, 247, 0.96), rgba(223, 246, 236, 0.9));
  color: #1e9b63;
}

.shell-badge--amber {
  border-color: rgba(248, 205, 143, 0.46);
  background: linear-gradient(180deg, rgba(255, 249, 239, 0.97), rgba(255, 236, 206, 0.92));
  color: #c77a11;
}

.shell-hero__blur {
  position: absolute;
  width: 260px;
  height: 260px;
  border-radius: 999px;
  filter: blur(30px);
  opacity: 0.78;
}

.shell-main {
  flex: 1;
  min-height: 0;
  overflow: hidden;
  width: 100%;
  margin: 0 auto;
}

@keyframes hero-rise {
  from {
    opacity: 0;
    transform: translateY(18px);
  }

  to {
    opacity: 1;
    transform: translateY(0);
  }
}

@media (max-width: 980px) {
  .shell-hero__inner {
    grid-template-columns: 1fr;
  }
}

@media (max-width: 768px) {
  .shell-hero {
    padding-top: 26px;
  }

  .shell-main {
    padding: 8px 16px 20px;
  }
}
</style>
