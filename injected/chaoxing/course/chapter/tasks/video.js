import { config } from "@injected/chaoxing/runtime.js";
import { confirm } from "@injected/utils/backend.js";
import { SELECTORS } from "@injected/chaoxing/selectors.js";
import { handleInteractiveQuiz } from "./interactive.js";
import { handleVideoAnnotations } from "./annotation.js";
import { getVideoTimelineData } from "./timeline.js";
import { muteVideo, applySpeed } from "./media.js";
import { wait, sleep, assert } from "@injected/utils/async.js";

const VIDEO_READY_TIMEOUT = 15000;
const PLAY_RETRY_INTERVAL = 1000;

/**
 * 启动视频，应用音量和倍速配置，独立处理视频互动题与批注。
 * @param {Document} taskDoc 视频任务点文档。
 * @param {Element} [container] 任务点外层容器。
 * @returns {Promise<void>}
 */
export const handleVideo = async (taskDoc, container) => {
  console.info("开始处理Video任务点");
  const launchBtn = await wait.element(
    null,
    SELECTORS.video.launchBtnClass,
    taskDoc,
    "未找到视频播放按钮",
    VIDEO_READY_TIMEOUT,
  );
  const videoEl = /** @type {HTMLVideoElement} */ (
    await wait.element(
      null,
      SELECTORS.video.tag,
      taskDoc,
      "未找到视频播放控件",
      VIDEO_READY_TIMEOUT,
    )
  );
  if (config.muteVideo) muteVideo(videoEl);

  const debugging = config.debugTaskTypes.includes("Video");
  const isFinished = () =>
    !debugging &&
    Boolean(container?.classList.contains(SELECTORS.taskPoint.finishedClass));
  let lastAttempt = -Infinity;
  let playAttempts = 0;
  const isStarted = await wait.until(() => {
    if (isFinished()) return true;
    if (videoEl.ended || (videoEl.currentTime > 0 && !videoEl.paused))
      return true;
    // 缓冲期间播放器已处于非暂停状态，不再高频重复点击播放按钮以免打断起播。
    const now = performance.now();
    if (videoEl.paused && now - lastAttempt >= PLAY_RETRY_INTERVAL) {
      lastAttempt = now;
      if (
        playAttempts === 0 ||
        getComputedStyle(launchBtn).display !== "none"
      ) {
        launchBtn.click();
      }
      // 首轮仅通过播放器按钮触发初始化，避免同帧与异步 click 处理抢占；后续重试若仍暂停再直接调用 play()。
      if (playAttempts > 0 && videoEl.paused) {
        Promise.resolve(videoEl.play?.()).catch(() => {});
      }
      playAttempts += 1;
    }
    return null;
  }, VIDEO_READY_TIMEOUT);
  if (!isStarted) {
    throw new Error(
      `视频多次尝试无法启动播放 (paused=${videoEl.paused}, currentTime=${videoEl.currentTime}, readyState=${videoEl.readyState}, networkState=${videoEl.networkState})`,
    );
  }
  if (isFinished()) {
    console.info("Video任务点已完成，跳过后续监听");
    return;
  }

  if (config.lockSpeed != null) applySpeed(videoEl, config.lockSpeed);
  const { timeline, quizDatas, annotationDatas, validationUrl2 } =
    await getVideoTimelineData(taskDoc);
  await Promise.all([
    handleInteractiveQuiz(timeline, videoEl, quizDatas, validationUrl2),
    handleVideoAnnotations(timeline, videoEl, annotationDatas),
  ]);
  console.info("Video任务点处理完成");

  if (debugging) {
    await sleep(5000);
    assert(
      await confirm(
        "[DEBUG] Video 任务点处理完成。点击 [确定] 继续，点击 [取消] 中断。",
      ),
      "调试中断：用户取消了 Video 任务点",
    );
  }
};
