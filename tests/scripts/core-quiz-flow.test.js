import { afterEach, describe, expect, it, vi } from "vitest";
import { handleQuiz } from "@injected/chaoxing/course/chapter/tasks/quiz.js";
import { config } from "@injected/chaoxing/runtime.js";
import { wait } from "@injected/utils/async.js";
import { answerPage } from "@injected/chaoxing/questions/page.js";
import { confirm } from "@injected/utils/backend.js";

vi.mock("@injected/chaoxing/questions/page.js", () => ({
  answerPage: vi.fn(),
}));
vi.mock("@injected/utils/backend.js", () => ({ confirm: vi.fn() }));

/** @param {boolean} failed @param {string} selected */
const quizPage = (failed, selected) => {
  const doc = document.implementation.createHTMLDocument();
  doc.body.innerHTML = `${failed ? '<div class="testTit_status">未达到及格线请重做</div>' : ""}
    <div class="singleQuesId"><div class="newZy_TItle">单选题</div>
    <span data="A" class="num_option ${selected === "A" ? "check_answer" : ""}"></span>
    <span data="B" class="num_option ${selected === "B" ? "check_answer" : ""}"></span>
    ${failed ? '<div class="newAnswerBx"><i class="marking_cuo"></i></div>' : ""}</div>
    <a class="btnSubmit"></a>`;
  for (const option of doc.querySelectorAll(".num_option")) {
    option.addEventListener("click", () =>
      option.classList.toggle("check_answer"),
    );
  }
  return doc;
};

/** @param {Document[]} pages @param {boolean} [delayed] */
const setup = (pages, delayed = false) => {
  const container = document.createElement("div");
  const taskDoc = document.implementation.createHTMLDocument();
  taskDoc.body.innerHTML = '<iframe id="frame_content"></iframe>';
  const frame = taskDoc.querySelector("iframe");
  let current = 0;
  Object.defineProperty(frame, "contentDocument", {
    get: () => pages[current],
  });
  document.body.innerHTML =
    '<div id="workpop" style="display:none"><div id="popcontent"></div><a id="popok"></a></div>';
  const modal = document.querySelector("#workpop");
  /** @type {(string|null|undefined)[]} */
  const attempts = [];
  for (const page of pages) {
    page.querySelector(".btnSubmit").addEventListener("click", () => {
      attempts.push(page.querySelector(".check_answer")?.getAttribute("data"));
      modal.setAttribute("style", "display:block");
    });
  }
  document.querySelector("#popok").addEventListener("click", () => {
    modal.setAttribute("style", "display:none");
    if (current === pages.length - 1)
      container.classList.add("ans-job-finished");
    else if (delayed) window.setTimeout(() => current++, 25);
    else current++;
  });
  vi.spyOn(wait, "iframeDoc").mockResolvedValue(pages[0]);
  vi.spyOn(wait, "element").mockImplementation(
    async (_action, selector, root) =>
      /** @type {HTMLElement} */ (root.querySelector(selector)),
  );
  vi.spyOn(wait, "until").mockImplementation(async (getter) => {
    for (let i = 0; i < 10; i++) {
      const value = await getter();
      if (value) return value;
    }
    return null;
  });
  Object.assign(config, {
    debugTaskTypes: [],
    switchingCd: null,
  });
  vi.mocked(answerPage).mockResolvedValue([]);
  return { run: () => handleQuiz(taskDoc, container), attempts, container };
};
const originalCd = config.switchingCd;
afterEach(() => {
  config.switchingCd = originalCd;
  vi.restoreAllMocks();
  vi.useRealTimers();
  vi.clearAllMocks();
  document.body.innerHTML = "";
});

describe("chapter quiz submission loop", () => {
  it("stops without submitting when the strict model request fails", async () => {
    const page = quizPage(false, "A");
    const flow = setup([page]);
    vi.mocked(answerPage).mockRejectedValueOnce(new Error("模型求解失败"));
    await expect(flow.run()).rejects.toThrow("模型求解失败");
    expect(answerPage).toHaveBeenCalledWith(page, expect.any(Object), false);
    expect(flow.attempts).toEqual([]);
  });
  it("submits and retries without asking for confirmation", async () => {
    const flow = setup([quizPage(false, "B"), quizPage(true, "B")]);
    await flow.run();
    expect(confirm).not.toHaveBeenCalled();
    expect(answerPage).toHaveBeenCalledOnce();
    expect(flow.attempts).toEqual(["B", "A"]);
  });
  it("waits for an asynchronously loaded failure result", async () => {
    vi.useFakeTimers();
    const flow = setup([quizPage(false, "A"), quizPage(true, "A")], true);
    vi.mocked(wait.until).mockRestore();
    const run = flow.run();
    await vi.advanceTimersByTimeAsync(1000);
    await run;
    expect(flow.attempts).toEqual(["A", "B"]);
  });
  it("stops before submission when debug confirmation is declined", async () => {
    const flow = setup([quizPage(false, "A")]);
    config.debugTaskTypes = ["Quiz"];
    vi.mocked(confirm).mockResolvedValueOnce(false);
    await expect(flow.run()).rejects.toThrow("用户取消了 Quiz 提交");
    expect(flow.attempts).toEqual([]);
  });
  it("runs a completed task once in debug mode", async () => {
    const flow = setup([quizPage(false, "A")]);
    flow.container.classList.add("ans-job-finished");
    config.debugTaskTypes = ["Quiz"];
    vi.mocked(confirm).mockResolvedValue(true);
    await flow.run();
    expect(answerPage).toHaveBeenCalledOnce();
    expect(flow.attempts).toEqual(["A"]);
  });
  it("uses feedback to correct the first question and preserve the second", async () => {
    const page = quizPage(true, "A");
    // Without feedback, trial mode changes the last question first.
    const second = quizPage(true, "A").querySelector(".singleQuesId");
    second.querySelector(".marking_cuo").className = "marking_dui";
    page.querySelector(".btnSubmit").before(second);
    for (const box of page.querySelectorAll(".newAnswerBx")) {
      const answer = page.createElement("div");
      answer.className = "answerCon";
      answer.textContent = "A";
      box.append(answer);
    }
    const flow = setup([page]);
    await flow.run();
    expect(answerPage).not.toHaveBeenCalled();
    expect(flow.attempts).toEqual(["B"]);
    expect(second.querySelector(".check_answer").getAttribute("data")).toBe(
      "A",
    );
  });
  it("starts with retry when the page is already failed", async () => {
    const flow = setup([quizPage(true, "A")]);
    await flow.run();
    expect(answerPage).not.toHaveBeenCalled();
    expect(flow.attempts).toEqual(["B"]);
  });
  it("tracks replaced quiz iframe document until questions render", async () => {
    const initial = document.implementation.createHTMLDocument();
    initial.body.innerHTML = "<div>loading...</div>";
    const ready = quizPage(false, "A");
    const flow = setup([ready]);
    const taskDoc = document.implementation.createHTMLDocument();
    taskDoc.body.innerHTML = '<iframe id="frame_content"></iframe>';
    const frame = taskDoc.querySelector("iframe");
    let polls = 0;
    Object.defineProperty(frame, "contentDocument", {
      get: () => (++polls < 3 ? initial : ready),
    });
    vi.mocked(wait.iframeDoc).mockResolvedValueOnce(initial);
    await handleQuiz(taskDoc, flow.container);
    expect(answerPage).toHaveBeenCalledWith(ready, expect.any(Object), false);
    expect(flow.attempts).toEqual(["A"]);
  });
  it("finishes cleanly when submission completes without opening confirmation modal", async () => {
    const page = quizPage(false, "A");
    const flow = setup([page]);
    const submitBtn = page.querySelector(".btnSubmit");
    const cloned = submitBtn.cloneNode(true);
    submitBtn.replaceWith(cloned);
    cloned.addEventListener("click", () => {
      flow.attempts.push("A");
      flow.container.classList.add("ans-job-finished");
    });
    await flow.run();
    expect(flow.attempts).toEqual(["A"]);
  });
  it("retries clicking submit once when confirmation modal does not open on first click", async () => {
    const page = quizPage(false, "A");
    const flow = setup([page]);
    const modal = document.querySelector("#workpop");
    const submitBtn = page.querySelector(".btnSubmit");
    const cloned = submitBtn.cloneNode(true);
    submitBtn.replaceWith(cloned);
    let clicks = 0;
    cloned.addEventListener("click", () => {
      clicks++;
      flow.attempts.push("A");
      if (clicks === 2) modal.setAttribute("style", "display:block");
    });
    await flow.run();
    expect(clicks).toBe(2);
    expect(flow.attempts).toEqual(["A", "A"]);
  });
  it("runs answerPage once on an already-failed quiz with no retryable choice questions", async () => {
    const makePage = () => {
      const doc = document.implementation.createHTMLDocument();
      doc.body.innerHTML = `
        <div class="testTit_status">未达到及格线请重做</div>
        <div class="singleQuesId"><div class="newZy_TItle">填空题</div><textarea id="answer1"></textarea></div>
        <a class="btnSubmit"></a>`;
      return doc;
    };
    const passFlow = setup([makePage()]);
    await passFlow.run();
    expect(answerPage).toHaveBeenCalledOnce();
    expect(passFlow.attempts).toHaveLength(1);

    vi.mocked(answerPage).mockClear();
    const failTwiceFlow = setup([makePage(), makePage()]);
    await expect(failTwiceFlow.run()).rejects.toThrow("答案组合已用尽");
    expect(answerPage).toHaveBeenCalledOnce();
  });
  it("runs answerPage once on an already-failed mixed quiz when a non-choice question is not marked right", async () => {
    const doc = document.implementation.createHTMLDocument();
    doc.body.innerHTML = `
      <div class="testTit_status">未达到及格线请重做</div>
      <div class="singleQuesId">
        <div class="newZy_TItle">单选题</div>
        <span data="A" class="num_option check_answer"></span>
        <span data="B" class="num_option"></span>
      </div>
      <div class="singleQuesId"><div class="newZy_TItle">填空题</div><textarea id="answer1"></textarea></div>
      <a class="btnSubmit"></a>`;
    const flow = setup([doc]);
    await flow.run();
    expect(answerPage).toHaveBeenCalledOnce();
  });
});
