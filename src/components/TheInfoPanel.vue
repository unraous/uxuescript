<script setup lang="ts">
import { openUrl } from "@tauri-apps/plugin-opener";
import { onMounted, onUnmounted, ref, useTemplateRef, watch } from "vue";
import { animateScale, useScaleFeedback } from "@/composables/useScaleFeedback";
import { showError } from "@/services/errors";
import { label } from "@/labels";
import { chapters } from "./TheInfoPanel/chapters";
import VRollTransition from "@/components/base/VRollTransition.vue";

const chapterNumber = new Intl.NumberFormat("zh-CN-u-nu-hanidec");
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
  let index = sections.length - 1;
  while (index > 0 && sections[index].offsetTop > readingLine) index--;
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

async function followLink(event: MouseEvent, href: string) {
  if (href.startsWith("mailto:")) return;
  event.preventDefault();
  try {
    await openUrl(href);
  } catch (error) {
    await showError(`无法打开链接 ${href}`, error);
  }
}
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
        :key="chapter.title"
        type="button"
        :aria-current="currentChapter === index ? 'location' : undefined"
        @pointerenter="feedback.handlePointerEnter"
        @pointerleave="feedback.handlePointerLeave"
        @pointerdown="feedback.handlePointerDown"
        @pointerup="feedback.handlePointerUp"
        @pointercancel="feedback.handlePointerLeave"
        @click="jumpToChapter(index)"
      >
        <span><strong>{{ chapter.shortTitle ?? chapter.title }}</strong></span>
      </button>
    </nav>
    <div ref="content" class="guide-content custom-scrollbar" @scroll="syncChapter">
      <section
        v-for="(chapter, index) in chapters"
        :key="chapter.title"
        :aria-labelledby="`guide-chapter-${index}`"
      >
        <h2 :id="`guide-chapter-${index}`">{{ chapterNumber.format(index + 1) }}、{{ chapter.title }}</h2>
        <!-- WebKit 全选时不会反转原生列表编号的文字颜色。 -->
        <ol v-if="chapter.steps" role="list">
          <li v-for="(step, stepIndex) in chapter.steps" :key="step.title">
            <span class="step-number" aria-hidden="true">{{ stepIndex + 1 }}.</span>
            <div><strong>{{ step.title }}：</strong>{{ step.description }}</div>
          </li>
        </ol>
        <template v-for="(topic, topicIndex) in chapter.topics" :key="topicIndex">
          <h3 v-if="topic.heading">{{ topic.heading }}</h3>
          <p v-for="paragraph in topic.paragraphs" :key="paragraph">{{ paragraph }}</p>
          <p v-if="topic.links">
            <template v-for="(link, linkIndex) in topic.links" :key="link.href">
              <span v-if="linkIndex"> · </span>
              <a :href="link.href" @click="followLink($event, link.href)">{{ link.text }}</a>
            </template>
          </p>
        </template>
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
  grid-auto-flow: column;
  grid-auto-columns: 1fr;
  width: 80%;
  height: min(2.2rem, 3.6vw);
  margin-bottom: 0.75rem;
}

.chapters button {
  border: none;
  background: transparent;
  padding: 0;
  color: var(--theme-brand);
  font-size: min(1.5rem, 2.35vw, calc(7.2vw / v-bind("chapters.length")));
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

/* 短章跳转后要覆盖阅读线，末章还需留足滚到顶部的空间。 */
.guide-content section {
  min-height: calc(100% / 3);
}

.guide-content section:last-child {
  min-height: 100%;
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
