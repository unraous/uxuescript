import { config } from "@injected/chaoxing/runtime.js";
import { confirm } from "@injected/utils/backend.js";
import { SELECTORS } from "@injected/chaoxing/selectors.js";
import { wait, sleep, assert } from "@injected/utils/async.js";

const PDF_READY_TIMEOUT = 15000;
const PDF_BOTTOM_TOLERANCE = 40;

/**
 * 等待 PDF 框架并滚动到底部，完成标记由任务调度等待。
 * @param {Document} taskDoc PDF 任务点文档。
 * @param {Element} [taskContainer] 任务点外层容器。
 * @returns {Promise<void>}
 */
export const handlePDF = async (taskDoc, taskContainer) => {
  console.info("开始处理PDF任务点");
  const pdfDoc = await wait.iframeDoc(
    null,
    SELECTORS.pdf.iframeId,
    taskDoc,
    "获取 PDF 框架文档超时",
    PDF_READY_TIMEOUT,
  );
  const container = pdfDoc.scrollingElement ?? pdfDoc.documentElement;
  const debugging = config.debugTaskTypes.includes("PDF");
  const isFinished = () =>
    !debugging &&
    Boolean(
      taskContainer?.classList.contains(SELECTORS.taskPoint.finishedClass),
    );
  const atBottom = () =>
    container.scrollTop + container.clientHeight >=
    container.scrollHeight - PDF_BOTTOM_TOLERANCE;

  let attempts = 0;
  const isScrolled = await wait.until(
    async () => {
      if (isFinished()) return true;
      attempts += 1;
      // 前两次平滑滚动以触发平台监听；若懒加载持续拉高页面，后续直接跳到底部。
      container.scrollTo({
        top: container.scrollHeight,
        behavior: attempts <= 2 ? "smooth" : "auto",
      });
      await sleep(750);
      if (isFinished() || atBottom()) return true;
      return null;
    },
    PDF_READY_TIMEOUT,
    0,
  );

  if (!isScrolled) throw new Error("多次尝试后 PDF 仍未滚动");
  console.info("PDF任务点处理完成");

  if (debugging) {
    assert(
      await confirm(
        "[DEBUG] PDF 任务点自动滚动完成。点击 [确定] 继续，点击 [取消] 中断。",
      ),
      "调试中断：用户取消了 PDF 任务点",
    );
  }
};
