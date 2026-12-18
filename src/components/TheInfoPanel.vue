<script setup lang="ts">
import { openUrl } from "@tauri-apps/plugin-opener";
import { onMounted, onUnmounted, ref, useTemplateRef, watch } from "vue";
import { animateScale, useScaleFeedback } from "@/composables/useScaleFeedback";
import { showError } from "@/services/errors";
import { label } from "@/labels";
import VRollTransition from "@/components/base/VRollTransition.vue";

const chapters = ["快速上手", "答题提交", "常见问题"];
const navigation = useTemplateRef("navigation");
const feedback = useScaleFeedback({ targetSelector: "span", hoverScale: 1.1 });
const content = useTemplateRef("content");
const currentChapter = ref(0);
let sections: NodeListOf<HTMLElement>;

function highlightChapter(index: number, previous?: number) {
  const labels = navigation.value!.querySelectorAll("strong");
  if (previous !== undefined) {
    animateScale(labels[previous], 1, { duration: 0.5, ease: "back.out" });
  }
  animateScale(labels[index], 1.16, { duration: 0.75, ease: "elastic.out" });
}

watch(currentChapter, highlightChapter);

function syncChapter() {
  const panel = content.value!;
  const readingLine = panel.scrollTop + panel.clientHeight / 3;
  const atEnd = panel.scrollTop + panel.clientHeight >= panel.scrollHeight - 1;
  let index = sections.length - 1;
  while (!atEnd && index > 0 && sections[index].offsetTop > readingLine) index--;
  currentChapter.value = index;
}

function jumpToChapter(index: number) {
  const panel = content.value!;
  panel.scrollTo({ top: sections[index].offsetTop });
}

let resizeObserver: ResizeObserver;
onMounted(() => {
  highlightChapter(currentChapter.value);
  const panel = content.value!;
  sections = panel.querySelectorAll("section");
  resizeObserver = new ResizeObserver(syncChapter);
  resizeObserver.observe(panel);
  sections.forEach((section) => resizeObserver.observe(section));
});
onUnmounted(() => resizeObserver.disconnect());

const steps = [
  {
    title: "配置模型",
    description: "只看视频、听音频或阅读 PDF，可跳过这一步。处理章节测验、作业或考试前，在「配置 → 模型」（Configuration → API）选择供应商和模型，按需填写密钥，测试连接后保存。",
  },
  {
    title: "打开学习页面",
    description: "在右侧登录学习通，进入课程章节，或打开作业、考试的答题页。",
  },
  {
    title: "确认启动",
    description: "章节测验填完后会自动提交，提交前不会再次询问。模型答案可能有误。请先阅读提示，倒计时结束后点击 Yes 启动，或点击 No 取消。",
  },
  {
    title: "停止任务",
    description: "点击课程工具栏的刷新按钮或 Home 即可停止。刷新后需重新确认才能启动课程任务。",
  },
];

const openIssues = async () => {
  try {
    await openUrl("https://github.com/unraous/uxuescript/issues");
  } catch (error) {
    await showError("无法打开 GitHub Issues 页面:", error);
  }
};
</script>

<template>
  <article
    class="guide-panel"
    aria-labelledby="guide-title"
  >
    <h1
      id="guide-title"
      class="title"
    >
      <VRollTransition v-slot="{ value }" :value="label('userGuide')" class="title-text">
        {{ value }}
      </VRollTransition>
    </h1>
    <nav ref="navigation" class="chapters" aria-label="指南章节">
      <button
        v-for="(chapter, index) in chapters"
        :key="chapter"
        type="button"
        :aria-current="currentChapter === index ? 'location' : undefined"
        @pointerenter="feedback.handlePointerEnter"
        @pointerleave="feedback.handlePointerLeave"
        @pointerdown="feedback.handlePointerDown"
        @pointerup="feedback.handlePointerUp"
        @pointercancel="feedback.handlePointerLeave"
        @click="jumpToChapter(index)"
      >
        <span><strong>{{ chapter }}</strong></span>
      </button>
    </nav>
    <div ref="content" class="guide-content custom-scrollbar" @scroll="syncChapter">
      <section aria-labelledby="guide-steps-title">
        <h2 id="guide-steps-title">一、快速上手</h2>
        <!-- WebKit 全选时不会反转原生列表编号的文字颜色。 -->
        <ol role="list">
          <li v-for="(step, index) in steps" :key="step.title">
            <span class="step-number" aria-hidden="true">{{ index + 1 }}.</span>
            <div><strong>{{ step.title }}：</strong>{{ step.description }}</div>
          </li>
        </ol>
        <p>
          遇到可识别的视频批注，程序会点击“继续学习”。程序也会尝试回答视频互动题。这两项操作都无需配置模型。
        </p>
      </section>
      <section aria-labelledby="guide-answering-title">
        <h2 id="guide-answering-title">二、答题与提交</h2>
        <h3>章节测验</h3>
        <p>程序填完答案后自动提交。遇到不支持的题型时，程序会停止提交，请自行处理。</p>
        <h3>独立作业</h3>
        <p>程序填写整页并暂存答案。请核对答案后自行提交。</p>
        <h3>可整卷预览的考试</h3>
        <p>程序自动进入预览页。确认启动后，程序填写整卷，文本题逐空暂存。请核对答案、自行保存并交卷。</p>
        <h3>无法整卷预览的考试</h3>
        <p>仅支持能自由回看、答题顺序不限的普通考试。限制回看、单题限时或分组限时的考试均不支持。</p>
        <p>请从第一题启动，运行时不要手动跳题。程序先逐题收集题目，再回到第一题逐题填写并暂存。完成后请核对答案并自行交卷。</p>
        <p>在答题页内刷新同一道题，可继续当前进度。使用工具栏刷新、离开答题页或遇到报错后，需从第一题重新启动。</p>
        <h3>提交前检查</h3>
        <p>作业和考试支持单选、多选、判断、填空、简答和连线题。请按结束提示中的题号，补答不支持的题目。</p>
        <p>程序不会自动交卷。请留意考试倒计时，到时是否自动交卷由平台规则决定。</p>
      </section>
      <section aria-labelledby="guide-issues-title">
        <h2 id="guide-issues-title">三、常见问题与反馈</h2>
        <h3>视频播完了，为什么任务还没完成？</h3>
        <p>部分课程按观看时长解锁任务。若倍速播放后任务未完成或页面没有跳转，请清空「锁定倍速」（Speed Lock），保存后以原速重试。</p>
        <h3>为什么最小化窗口后视频会暂停？</h3>
        <p>部分电脑会冻结最小化的课程页面。请直接切换到其他应用，避免最小化窗口。</p>
        <h3>为什么答题一直没有响应？</h3>
        <p>如果日志中出现 429，说明模型服务限制了请求频率。程序会暂停片刻，再逐个重试请求。若重试失败，可稍后再试，也可换用其他模型或供应商。</p>
        <h3>提示答案格式错误或不完整，怎么办？</h3>
        <p>程序会自动重试出错的批次。如果重试仍然失败，本次不会填写或提交答案。请记下报错原因，检查模型配置后重试。</p>
        <h3>问题反馈</h3>
        <p>
          请先更新到最新版本。如果问题仍然存在，可在
          <a
            href="https://github.com/unraous/uxuescript/issues"
            @click.prevent="openIssues"
            >GitHub Issues</a
          >
          提交反馈，或通过邮件联系作者：
          <a href="mailto:unraous@qq.com">unraous@qq.com</a>。
        </p>
        <h3>使用声明</h3>
        <p>本项目开源、非营利，仅供学习与技术交流。请遵守平台规则，自行承担使用风险和责任。</p>
        <p>当前版本仍在重构和快速迭代，稳定性有限。受测试资源限制，部分课程可能存在兼容性问题。</p>
      </section>
    </div>
  </article>
</template>

<style scoped>
.guide-panel {
  display: flex;
  justify-content: center;
  align-items: center;
  flex-direction: column;
  min-height: 0;
  min-width: 0;
  text-align: left;
  -webkit-text-stroke: 0;
  /* 全局字体仅提供常规字重，此处允许合成粗体以呈现标题和步骤层级。 */
  font-synthesis: weight;
}

.title {
  height: 20%;
  width: 100%;
  font-size: 2rem;
  font-weight: 700;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--theme-brand);
}

.title-text {
  width: 100%;
  height: 1.5em;
}

.title-text :deep(.roll-item) {
  justify-content: center;
}

.chapters {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  width: 80%;
  height: min(2.2rem, 3.6vw);
  margin-bottom: 0.75rem;
}

.chapters button {
  border: none;
  background: transparent;
  padding: 0;
  color: var(--theme-brand);
  font-size: min(1.5rem, 2.35vw);
  line-height: 1.25;
  cursor: pointer;
  opacity: 0.78;
  transition: opacity 180ms ease;
}

/* 指针反馈和章节切换各自缩放，移开指针时保留当前章的放大效果。 */
.chapters span,
.chapters strong {
  display: inline-block;
}

.chapters strong {
  position: relative;
  font-weight: inherit;
}

.chapters button:hover,
.chapters button:focus-visible,
.chapters button[aria-current] {
  opacity: 1;
}

.chapters button[aria-current] {
  font-weight: 700;
}

.chapters strong::after {
  content: "";
  position: absolute;
  inset: auto 0 -0.1em;
  height: 0.12em;
  border-radius: 1em;
  background: currentColor;
  transform: scaleX(0);
  transition: transform 180ms ease;
}

.chapters button[aria-current] strong::after {
  transform: scaleX(1);
}

.guide-content {
  position: relative;
  height: 60%;
  width: 90%;
  min-height: 0;
  padding: 0 10%;
  color: var(--theme-brand);
  font-size: 1.25rem;
  line-height: 1.5;
  overflow-y: auto;
  overscroll-behavior-y: contain;
  overflow-wrap: anywhere;
  user-select: text;
}

.guide-content section + section {
  margin-top: 2rem;
}

@media (prefers-reduced-motion: no-preference) {
  .guide-content {
    scroll-behavior: smooth;
  }
}

@media (prefers-reduced-motion: reduce) {
  .chapters span,
  .chapters strong {
    transform: none !important;
  }

  .chapters button[aria-current] strong {
    transform: scale(1.16) !important;
  }

  .chapters button,
  .chapters strong::after {
    transition: none;
  }
}

.guide-content h2 {
  margin: 0 0 0.5rem;
  color: var(--theme-brand);
  font-size: 1.5625rem;
  font-weight: 700;
  line-height: 1.5;
}

.guide-content h3 {
  margin: 0.75rem 0 0.25rem;
  font-size: inherit;
  font-weight: 700;
}

.guide-content h2 + h3 {
  margin-top: 0;
}

.guide-content ol + p {
  margin-top: 0.5rem;
}

.guide-content strong {
  font-weight: 700;
}

.guide-content ol {
  margin: 0;
  padding: 0;
  list-style: none;
}

.guide-content li {
  display: flex;
}

.step-number {
  flex: 0 0 1.5em;
  text-align: right;
  box-sizing: border-box;
  padding-right: 0.25em;
}

.guide-content li + li,
.guide-content p + p {
  margin-top: 0.5rem;
}

.guide-content p {
  margin: 0;
}

.guide-content a {
  color: var(--theme-brand);
  text-underline-offset: 0.15em;
}
</style>
