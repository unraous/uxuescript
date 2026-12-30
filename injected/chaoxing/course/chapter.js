import { emit, safeRun } from "@injected/chaoxing/course/runtime.js";
import { wait, assert } from "@injected/utils/async.js";
import { SELECTORS } from "@injected/chaoxing/selectors.js";
import { handleTab } from "@injected/chaoxing/course/chapter/tasks.js";
import { studyContext } from "@injected/chaoxing/runtime.js";

/** @returns {HTMLElement[]} */
const queryTabs = () =>
  /** @type {HTMLElement[]} */ (
    Array.from(document.querySelectorAll(SELECTORS.chapter.tabClass))
  );

/**
 * 加载章节页签；切换章节时优先等待页签节点更新，避免拿到上一章节的残留页签列表。
 * @param {HTMLSpanElement} nameSpan
 * @returns {Promise<HTMLElement[]>}
 */
const loadChapterTabs = async (nameSpan) => {
  const previousTabs = new Set(queryTabs());
  const waitFreshTabs = (/** @type {number} */ timeout) =>
    wait.until(() => {
      const list = queryTabs();
      if (!list.length) return null;
      if (previousTabs.size === 0) return list;
      return list.some((tab) => !previousTabs.has(tab)) ? list : null;
    }, timeout);

  nameSpan.click();
  const first = await waitFreshTabs(5000);
  if (first) return first;

  if (nameSpan.isConnected) {
    nameSpan.click();
    const retried = await waitFreshTabs(5000);
    if (retried) return retried;
  }

  return wait.elements(null, SELECTORS.chapter.tabClass, document, "", 8000);
};

/** @returns {Document|null} */
const currentChapterFrameDoc = () => {
  try {
    return (
      /** @type {HTMLIFrameElement|null} */ (
        document.querySelector(SELECTORS.frames.chapterFrameId)
      )?.contentDocument ?? null
    );
  } catch {
    return null;
  }
};

/**
 * 点击指定索引的页签并等待章节主框架就绪；若首次超时但框架已开始切换则继续等待，避免误重击激活页签。
 * @param {number} index
 * @returns {Promise<Document>}
 */
const openTabFrame = async (index) => {
  const initialTab = queryTabs()[index];
  assert(initialTab, `未找到第 ${index + 1} 个章节页签`);
  const beforeDoc = currentChapterFrameDoc();
  try {
    return await wait.iframeDoc(
      () => initialTab.click(),
      SELECTORS.frames.chapterFrameId,
      document,
      "获取章节主框架超时",
      8000,
    );
  } catch (error) {
    const afterDoc = currentChapterFrameDoc();
    // 若框架文档已开始切换或正在加载，直接继续等待就绪而非重复点击。
    if (
      afterDoc &&
      (afterDoc !== beforeDoc || afterDoc.readyState === "loading")
    ) {
      const doc = await wait.until(() => {
        const latest = currentChapterFrameDoc();
        return latest &&
          latest.location?.href !== SELECTORS.frames.blankUrl &&
          latest.readyState !== "loading" &&
          latest.body?.children.length
          ? latest
          : null;
      }, 10000);
      assert(doc, "获取章节主框架超时");
      return doc;
    }
    const liveTab = queryTabs()[index];
    if (!liveTab?.isConnected) throw error;
    return wait.iframeDoc(
      () => liveTab.click(),
      SELECTORS.frames.chapterFrameId,
      document,
      "获取章节主框架超时",
      10000,
    );
  }
};

/**
 * 进入章节并逐个切换页签，在每个页签中处理任务点。
 * @param {Element} node 课程目录中的章节节点。
 * @returns {Promise<void>}
 */
export const handleChapter = async (node) => {
  const nameSpan = /** @type {HTMLSpanElement|null} */ (
    node.querySelector(SELECTORS.courseTree.nameClass)
  );
  assert(nameSpan, "节点获取章节名称失败");
  studyContext.chapter =
    (nameSpan.getAttribute("title") || nameSpan.textContent).trim() || null;
  console.info(`开始进入章节[${nameSpan.getAttribute("title")}]`);

  // 单页章节依然保留了隐藏的 Tab 元素，因此至少有一个 Tab
  await loadChapterTabs(nameSpan);
  for (let index = 0; index < queryTabs().length; index += 1) {
    const total = queryTabs().length;
    await emit.tabProgress(index, total);
    await safeRun(async () => {
      console.info("等待章节主框架加载");
      const chapterDoc = await openTabFrame(index);
      await handleTab(chapterDoc);
    }, "页签处理失败，自动跳过该页签");
  }
  console.info("本章节处理完毕");
};
