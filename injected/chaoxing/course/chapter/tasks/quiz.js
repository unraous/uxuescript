import { config } from "@injected/chaoxing/runtime.js";
import { wait, assert } from "@injected/utils/async.js";
import { confirm } from "@injected/utils/backend.js";
import { answerPage } from "@injected/chaoxing/questions/page.js";
import {
  createRetryState,
  fillRetry,
  needsModelAttempt,
  recordSubmission,
} from "@injected/chaoxing/course/chapter/tasks/quiz/retry.js";
import { SELECTORS } from "@injected/chaoxing/selectors.js";

const QUIZ_LOAD_TIMEOUT = 15000;

/** @param {Document} quizDoc */
const quizStage = (quizDoc) => {
  const failed = quizDoc
    .querySelector(SELECTORS.quiz.status)
    ?.textContent.includes("未达到及格线");
  if (!failed) return "model";
  return quizDoc.querySelector(
    `${SELECTORS.quiz.answerBox} ${SELECTORS.quiz.answerContent}`,
  )
    ? "feedback"
    : "trial";
};

/**
 * 安全读取答题子框架当前文档；导航切换或跨域瞬态时返回 null。
 * @param {Document} taskDoc
 * @returns {Document|null}
 */
const readFrameDoc = (taskDoc) => {
  try {
    const frame = /** @type {HTMLIFrameElement|null} */ (
      taskDoc.querySelector(SELECTORS.quiz.frameContentId)
    );
    return frame?.contentDocument ?? null;
  } catch (error) {
    console.warn("读取答题子框架文档异常，继续等待", error);
    return null;
  }
};

/**
 * 等待测验题目渲染完成，期间持续读取当前 iframe 文档以应对加载中途的重定向或文档替换。
 * @param {Document} taskDoc
 * @param {Document} initialDoc
 * @returns {Promise<Document>}
 */
const waitForQuizDoc = async (taskDoc, initialDoc) => {
  const ready = await wait.until(() => {
    const frame = taskDoc.querySelector(SELECTORS.quiz.frameContentId);
    const doc = frame ? readFrameDoc(taskDoc) : initialDoc;
    if (!doc) return null;
    try {
      if (
        doc.location?.href === SELECTORS.frames.blankUrl ||
        doc.readyState === "loading"
      )
        return null;
      return doc.querySelector(SELECTORS.quiz.question) ? doc : null;
    } catch {
      return null;
    }
  }, QUIZ_LOAD_TIMEOUT);
  if (ready) return ready;
  const current = readFrameDoc(taskDoc) ?? initialDoc;
  const state = current?.readyState ?? "unknown";
  let href;
  try {
    href = current?.location?.href ?? "";
  } catch {
    href = "<inaccessible>";
  }
  throw new Error(
    `等待测验题目 [${SELECTORS.quiz.question}] 超时 (readyState=${state}, url=${href})`,
  );
};

/**
 * 采集提交弹窗未打开时的页面状态，便于从日志区分网络卡顿、校验提示或验证码弹窗。
 * @param {HTMLElement} modal
 * @param {Document} quizDoc
 */
const describeSubmitState = (modal, quizDoc) => {
  const modalDisplay = getComputedStyle(modal).display;
  const popText = (
    modal.querySelector(SELECTORS.quiz.modalContentId)?.textContent ?? ""
  )
    .replace(/\s+/g, " ")
    .trim()
    .slice(0, 80);
  const submitConnected = Boolean(
    quizDoc.querySelector(SELECTORS.quiz.btnSubmitClass),
  );
  return `display=${modalDisplay}, submitBtn=${submitConnected}, popText=${popText || "<empty>"}`;
};

/**
 * @param {Document} taskDoc
 * @param {Element} container
 * @param {boolean} debugging
 * @param {Document} quizDoc
 * @param {() => void} retryClick
 */
const confirmSubmission = async (
  taskDoc,
  container,
  debugging,
  quizDoc,
  retryClick,
) => {
  const isFinished = () =>
    !debugging &&
    container.classList.contains(SELECTORS.taskPoint.finishedClass);
  const isFrameReplaced = () => {
    const current = readFrameDoc(taskDoc);
    return Boolean(current && current !== quizDoc);
  };
  const modal = await wait.element(
    null,
    SELECTORS.quiz.modalId,
    document,
    "未找到提交确认弹窗",
    QUIZ_LOAD_TIMEOUT,
  );
  const popOkBtn = await wait.element(
    null,
    SELECTORS.quiz.modalOkBtnId,
    modal,
    "未找到弹窗确认按钮",
    QUIZ_LOAD_TIMEOUT,
  );
  /** @param {number} timeout */
  const waitModalOpen = (timeout) =>
    wait.until(() => {
      if (isFinished()) return "finished";
      if (isFrameReplaced()) return "submitted";
      return getComputedStyle(modal).display !== "none" ? "modal" : null;
    }, timeout);
  let opened = await waitModalOpen(6000);
  if (
    !opened &&
    !isFinished() &&
    !isFrameReplaced() &&
    getComputedStyle(modal).display === "none" &&
    readFrameDoc(taskDoc) === quizDoc
  ) {
    retryClick();
    opened = await waitModalOpen(10000);
  }
  assert(
    opened,
    `等待提交确认弹窗超时 (${describeSubmitState(modal, quizDoc)})`,
  );
  if (opened === "finished" || opened === "submitted") return;
  popOkBtn.click();
  const closed = await wait.until(() => {
    if (isFinished() || isFrameReplaced()) return true;
    if (getComputedStyle(modal).display === "none") return true;
    const content = modal.querySelector(SELECTORS.quiz.modalContentId);
    return content?.textContent.includes("未达到及格线") ? true : null;
  }, QUIZ_LOAD_TIMEOUT);
  assert(closed, "等待提交确认弹窗关闭超时");
};

/**
 * @param {Document} taskDoc
 * @param {Document} quizDoc
 * @param {import("@injected/chaoxing/course/chapter/tasks/quiz/retry.js").RetryState} state
 * @param {Element} container
 * @param {boolean} debugging
 */
const submitQuiz = async (taskDoc, quizDoc, state, container, debugging) => {
  if (debugging) {
    assert(
      await confirm(
        "[DEBUG] 答案已自动填充完成。点击[确定]继续提交，点击[取消]中断提交。",
      ),
      "调试中断：用户取消了 Quiz 提交",
    );
  }
  const submitBtn = await wait.element(
    null,
    SELECTORS.quiz.btnSubmitClass,
    quizDoc,
    "未找到题目提交按钮",
    QUIZ_LOAD_TIMEOUT,
  );
  recordSubmission(quizDoc, state);
  submitBtn.click();

  await confirmSubmission(taskDoc, container, debugging, quizDoc, () => {
    if (readFrameDoc(taskDoc) === quizDoc && submitBtn.isConnected)
      submitBtn.click();
  });
  console.info("已确认提交测验答案");
};

const dismissFailurePrompt = () => {
  const modal = document.querySelector(SELECTORS.quiz.modalId);
  const content = document.querySelector(SELECTORS.quiz.modalContentId);
  if (
    !modal ||
    getComputedStyle(modal).display === "none" ||
    !content?.textContent.includes("未达到及格线")
  )
    return false;
  const button = /** @type {HTMLElement|null} */ (
    modal.querySelector(SELECTORS.quiz.modalOkBtnId)
  );
  assert(button, "未找到未及格提示确认按钮");
  button.click();
  return true;
};

/**
 * @param {Document} taskDoc
 * @param {Document} oldDoc
 * @param {Element} container
 * @returns {Promise<Document>}
 */
const waitForResult = async (taskDoc, oldDoc, container) => {
  let dismissedFailure = false;
  const next = await wait.until(() => {
    if (container.classList.contains(SELECTORS.taskPoint.finishedClass))
      return oldDoc;
    if (!dismissedFailure && dismissFailurePrompt()) dismissedFailure = true;
    const doc = readFrameDoc(taskDoc);
    if (
      doc &&
      doc !== oldDoc &&
      doc.readyState !== "loading" &&
      doc.body?.children.length &&
      doc
        .querySelector(SELECTORS.quiz.status)
        ?.textContent.includes("未达到及格线")
    )
      return doc;
    return null;
  }, 30000);
  assert(next, "等待测验结果或任务点完成超时");
  return next;
};

/**
 * 提取章节测验题目与字体交给后端求解，填写后自动提交。
 * @param {Document} taskDoc 包含答题框架的测验任务点文档。
 * @param {Element} container 任务点外层容器。
 * @returns {Promise<void>}
 */
export const handleQuiz = async (taskDoc, container) => {
  console.info("开始处理Quiz任务点");
  let quizDoc = await wait.iframeDoc(
    null,
    SELECTORS.quiz.frameContentId,
    taskDoc,
    "获取答题框架文档超时",
    QUIZ_LOAD_TIMEOUT,
  );
  const state = createRetryState();
  const debugging = config.debugTaskTypes.includes("Quiz");
  let modelAttempted = false;
  while (
    debugging ||
    !container.classList.contains(SELECTORS.taskPoint.finishedClass)
  ) {
    quizDoc = await waitForQuizDoc(taskDoc, quizDoc);
    const stage = quizStage(quizDoc);
    if (stage === "model" || (!modelAttempted && needsModelAttempt(quizDoc))) {
      modelAttempted = true;
      const skipped = await answerPage(quizDoc, SELECTORS.quiz, false);
      assert(
        skipped.length === 0,
        `存在未支持题型，停止提交：${skipped.join("、")}`,
      );
    } else {
      console.info(
        stage === "feedback"
          ? "按判分反馈修补答案"
          : "无判分反馈，尝试其他答案",
      );
      if (!state.combinations.size) recordSubmission(quizDoc, state);
      await fillRetry(quizDoc, state, stage === "feedback");
    }
    await submitQuiz(taskDoc, quizDoc, state, container, debugging);
    if (debugging) return;
    quizDoc = await waitForResult(taskDoc, quizDoc, container);
  }
  console.info("测验任务点已完成");
};
