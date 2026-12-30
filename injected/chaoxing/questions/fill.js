import { cooldown } from "@injected/chaoxing/runtime.js";
import { wait, assert } from "@injected/utils/async.js";
import { fillEditor } from "./editor.js";
import { classifyQuestion } from "./extract.js";
import { QuestionType } from "./types.js";
/**
 * @param {Element} node
 * @param {string} selector
 */
const cleanup = (node, selector) => {
  const selectedList = /** @type {NodeListOf<HTMLSpanElement>} */ (
    node.querySelectorAll(selector)
  );
  for (const el of selectedList) el.click();
};

/** @param {string} content */
const normalizeChoice = (content) =>
  String(content)
    .trim()
    .replace(/^[（(]+|[.．、。)）]+$/g, "")
    .trim();

/**
 * @param {Element} quizDiv
 * @param {string} content
 * @param {string} selector
 * @param {string} attribute
 */
const fillSingle = (quizDiv, content, selector, attribute) => {
  const rawContent = normalizeChoice(content);
  assert(rawContent, "单选题 AI 返回答案为空，拒绝提交");

  const opt = Array.from(
    /** @type {NodeListOf<HTMLSpanElement>} */ (
      quizDiv.querySelectorAll(selector)
    ),
  ).find(
    (item) =>
      item.getAttribute(attribute)?.trim().toUpperCase() ===
      rawContent.toUpperCase(),
  );
  assert(opt, `单选题未找到对应选项 [${rawContent}]，拒绝提交`);
  opt.click();
};

/**
 * @param {Element} quizDiv
 * @param {string} content
 * @param {string} selector
 * @param {string} attribute
 */
const fillMulti = (quizDiv, content, selector, attribute) => {
  const ansArr = String(content).match(/[A-Z0-9]/gi);
  assert(
    ansArr?.length,
    `多选题 AI 答案无法解析为有效选项 [${content}]，拒绝提交`,
  );

  // 去重避免重复点击同一选项导致取消选中；先完整解析全部目标再点击，避免出错时留下半选状态。
  const unique = [...new Set(ansArr.map((ch) => ch.toUpperCase()))];
  const candidates = Array.from(
    /** @type {NodeListOf<HTMLSpanElement>} */ (
      quizDiv.querySelectorAll(selector)
    ),
  );
  const targets = unique.map((ch) => {
    const opt = candidates.find(
      (item) => item.getAttribute(attribute)?.trim().toUpperCase() === ch,
    );
    assert(opt, `多选题未找到选项 [${ch}]，拒绝提交`);
    return opt;
  });
  for (const opt of targets) opt.click();
};

/**
 * @param {Element} quizDiv
 * @param {string} content
 * @param {string} selector
 */
const fillJudge = (quizDiv, content, selector) => {
  const normalized = normalizeChoice(content).toUpperCase();
  assert(
    normalized === "A" || normalized === "B",
    `判断题 AI 答案无效 [${content}]，拒绝提交`,
  );
  // 提取时按页面顺序给判断选项编号 A/B，填写时使用同一顺序。
  const labels = /** @type {NodeListOf<HTMLSpanElement>} */ (
    quizDiv.querySelectorAll(selector)
  );
  const opt = labels[normalized === "A" ? 0 : 1];

  assert(opt, `判断题未找到对应选项 [${normalized}]，拒绝提交`);
  opt.click();
};

/**
 * @param {HTMLInputElement | HTMLTextAreaElement} input
 * @param {string} text
 * @param {import("./folio.js").FillingSelectors["textSave"]} save
 */
const setTextContent = async (input, text, save) => {
  if (input.tagName === "TEXTAREA") {
    await fillEditor(/** @type {HTMLTextAreaElement} */ (input), text, save);
  } else {
    input.value = text;
    input.dispatchEvent(new Event("input", { bubbles: true }));
    input.dispatchEvent(new Event("change", { bubbles: true }));
  }
};

/**
 * @param {Element} quizDiv
 * @param {string} content
 * @param {string} selector
 * @param {import("./folio.js").FillingSelectors["textSave"]} save
 */
const fillCompletion = async (quizDiv, content, selector, save) => {
  const ansArr = String(content)
    .split(";")
    .map((s) => s.trim());
  const inputs = /** @type {(HTMLInputElement | HTMLTextAreaElement)[]} */ (
    await wait.elements(null, selector, quizDiv)
  );
  assert(
    ansArr.length === inputs.length && ansArr.every(Boolean),
    `填空题需要 ${inputs.length} 个非空答案，收到 ${ansArr.length} 项，拒绝填写`,
  );
  for (const [index, input] of inputs.entries()) {
    await setTextContent(input, ansArr[index], save);
  }
};

/**
 * @param {Element} quizDiv
 * @param {string} content
 * @param {string} selector
 * @param {import("./folio.js").FillingSelectors["textSave"]} save
 */
const fillShort = async (quizDiv, content, selector, save) => {
  const val = String(content).trim();
  assert(val, "简答题 AI 返回答案为空，拒绝提交");
  const input = /** @type {HTMLInputElement | HTMLTextAreaElement} */ (
    await wait.element(null, selector, quizDiv)
  );
  await setTextContent(input, val, save);
};

/**
 * 清空旧选项后按题型填写答案。
 * @param {Element} node 当前题目容器。
 * @param {string} content 模型返回的答案。
 * @param {import("./folio.js").FillingSelectors} selectors 页面选择器。
 * @returns {Promise<void>}
 */
export const fillAnswer = async (node, content, selectors) => {
  await cooldown();
  const kind = classifyQuestion(
    selectors.kindName ?? node.querySelector(selectors.kind).textContent,
  );
  cleanup(node, selectors.clearSelectedClass);
  switch (kind) {
    case QuestionType.SingleChoice:
      return fillSingle(
        node,
        content,
        selectors.choice.single,
        selectors.choice.attribute,
      );
    case QuestionType.MultipleChoice:
      return fillMulti(
        node,
        content,
        selectors.choice.multiple,
        selectors.choice.attribute,
      );
    case QuestionType.Judgment:
      return fillJudge(node, content, selectors.choice.single);
    case QuestionType.Completion:
      return fillCompletion(
        node,
        content,
        selectors.textInputs,
        selectors.textSave,
      );
    case QuestionType.ShortAnswer:
    case QuestionType.Translation:
      return fillShort(node, content, selectors.textInputs, selectors.textSave);
    default:
      throw new Error(`未支持的题目类型: ${kind}`);
  }
};
