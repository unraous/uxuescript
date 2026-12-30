import { assert } from "@injected/utils/async.js";
import { SELECTORS } from "@injected/chaoxing/selectors.js";

/**
 * @typedef {{label: string, value: string, hasData: boolean, text: string}} MatchingItem
 * @typedef {{mode: "dropdown" | "select", groups: [MatchingItem[], MatchingItem[]]}} MatchingGroups
 */

/** @param {string} raw */
const normalizeMatchingLabel = (raw) =>
  raw
    .trim()
    .replace(/^[（(]+|[.．、。)）]+$/g, "")
    .trim()
    .toUpperCase();

/**
 * 采集连线题容器内的主要结构标签与类名，用于未提取到分组时的日志诊断。
 * @param {Element} node
 */
const describeMatchingDom = (node) => {
  const seen = new Set();
  const summary = [];
  for (const el of node.querySelectorAll("*")) {
    if (el.closest(".Zy_TItle, .mark_name")) continue;
    const tag = el.tagName.toLowerCase();
    const cls =
      typeof el.className === "string"
        ? el.className.trim().split(/\s+/).filter(Boolean).join(".")
        : "";
    if (
      !cls &&
      !["ul", "ol", "select", "table", "strong", "input", "textarea"].includes(
        tag,
      )
    )
      continue;
    const token = cls ? `${tag}.${cls}` : tag;
    if (seen.has(token)) continue;
    seen.add(token);
    summary.push(token);
    if (summary.length >= 16) break;
  }
  return summary.join(", ") || "<none>";
};

/**
 * 读取作业/考试样式（.line_wid_half + .lineCt）的连线分组。
 * @param {Element} node
 * @returns {[MatchingItem[], MatchingItem[]]}
 */
const readDropdownGroups = (node) => {
  const [first, second] = SELECTORS.workExam.matching.groups.map((selector) =>
    Array.from(node.querySelectorAll(selector), (item) => {
      const label = item.querySelector(SELECTORS.workExam.optionLabel);
      const textNode =
        item.querySelector(SELECTORS.workExam.matching.text) ??
        label?.nextElementSibling;
      assert(label && textNode, "连线题选项缺少标识或文本节点");
      const dataValue = label.getAttribute("data");
      const cleanLabel = label.textContent.trim().replace(/[.．、]$/, "");
      return {
        label: cleanLabel,
        value: dataValue ?? cleanLabel,
        hasData: dataValue != null,
        text: textNode.textContent.trim(),
      };
    }),
  );
  return [first, second];
};

/**
 * 读取章节测验美化下拉样式（.firstUlList / .secondUlList）的单个选项。
 * @param {Element} item
 * @returns {MatchingItem}
 */
const readSelectItem = (item) => {
  const labelEl = item.querySelector(SELECTORS.quiz.matching.label);
  if (labelEl) {
    const clone = /** @type {Element} */ (item.cloneNode(true));
    clone.querySelector(SELECTORS.quiz.matching.label)?.remove();
    const label = labelEl.textContent.trim().replace(/[.．、]$/, "");
    const dataValue = labelEl.getAttribute("data") ?? item.getAttribute("data");
    const text = clone.textContent.replace(/\s+/g, " ").trim();
    assert(label, "连线题选项缺少显示标识");
    return {
      label,
      value: dataValue ?? label,
      hasData: dataValue != null,
      text,
    };
  }
  const raw = item.textContent.replace(/\s+/g, " ").trim();
  const match = raw.match(/^([^\s.．、)）]+)[.．、)）\s]+\s*([\s\S]*)$/);
  assert(match, `连线题选项无法解析标识与文本: ${raw}`);
  const dataValue = item.getAttribute("data");
  return {
    label: match[1].trim(),
    value: dataValue ?? match[1].trim(),
    hasData: dataValue != null,
    text: match[2].trim(),
  };
};

/**
 * 读取章节测验（div.matching.beautiSelect）的连线分组。
 * @param {Element} node
 * @returns {[MatchingItem[], MatchingItem[]]}
 */
const readSelectGroups = (node) => {
  const [first, second] = SELECTORS.quiz.matching.groups.map((selector) =>
    Array.from(node.querySelectorAll(selector))
      .filter((item) => item.textContent.trim().length > 0)
      .map(readSelectItem),
  );
  return [first, second];
};

/**
 * 自动识别作业/考试下拉连线与章节测验 Chosen 下拉连线两种 DOM 结构。
 * @param {Element} node
 * @returns {MatchingGroups}
 */
const readGroups = (node) => {
  const dropdownGroups = readDropdownGroups(node);
  if (dropdownGroups[0].length > 0 && dropdownGroups[1].length > 0) {
    return { mode: "dropdown", groups: dropdownGroups };
  }
  const selectGroups = readSelectGroups(node);
  if (selectGroups[0].length > 0 && selectGroups[1].length > 0) {
    return { mode: "select", groups: selectGroups };
  }
  return { mode: "dropdown", groups: dropdownGroups };
};

/**
 * 按两组的显示顺序提取“第N组 标识 文字”，不向后端暴露内部 data 值。
 * @param {Element} node 连线题容器。
 * @returns {string[]}
 */
export const extractMatchingOptions = (node) => {
  const { groups } = readGroups(node);
  assert(
    groups[0].length > 0 && groups[1].length > 0,
    `连线题未提取到选项分组 (第1组=${groups[0].length}, 第2组=${groups[1].length}, dom=${describeMatchingDom(node)})`,
  );
  return groups.flatMap((group, index) =>
    group.map((item) => `第${index + 1}组 ${item.label} ${item.text}`),
  );
};

/**
 * 在 .thirdUlList .lineOption 中定位与第1组目标对应的行。
 * @param {Element[]} rows
 * @param {MatchingItem} target
 * @returns {Element|null}
 */
const findSelectRow = (rows, target) => {
  if (target.hasData) {
    const byAttr = rows.find(
      (row) =>
        row.getAttribute("index") === target.value ||
        row.getAttribute("data") === target.value,
    );
    if (byAttr) return byAttr;
  }
  const targetKey = normalizeMatchingLabel(target.label);
  return (
    rows.find((row) => {
      const numText =
        row.querySelector(SELECTORS.quiz.matching.rowLabel)?.textContent ?? "";
      return normalizeMatchingLabel(numText) === targetKey;
    }) ?? null
  );
};

/**
 * 在原生 select.dept_select 中按内部值或显示标识查找对应 option。
 * @param {HTMLSelectElement} select
 * @param {MatchingItem} target
 * @returns {HTMLOptionElement|null}
 */
const findSelectOption = (select, target) => {
  const options = Array.from(select.options);
  if (target.hasData) {
    const byData = options.find(
      (opt) => opt.value !== "" && opt.value === target.value,
    );
    if (byData) return byData;
  }
  const targetKey = normalizeMatchingLabel(target.label);
  return (
    options.find(
      (opt) =>
        opt.value !== "" &&
        normalizeMatchingLabel(opt.textContent ?? "") === targetKey,
    ) ??
    options.find(
      (opt) =>
        opt.value !== "" && normalizeMatchingLabel(opt.value) === targetKey,
    ) ??
    options.find(
      (opt) =>
        opt.value !== "" &&
        normalizeMatchingLabel(
          (opt.textContent ?? "").trim().split(/\s+/)[0] ?? "",
        ) === targetKey,
    ) ??
    options.find(
      (opt) => normalizeMatchingLabel(opt.textContent ?? "") === targetKey,
    ) ??
    null
  );
};

/**
 * 设置原生 select 选中项并通知平台监听与 jQuery Chosen 刷新显示。
 * @param {HTMLSelectElement} select
 * @param {HTMLOptionElement} option
 */
const applySelectOption = (select, option) => {
  option.selected = true;
  select.value = option.value;
  const win =
    /** @type {(Window & {jQuery?: (el: Element) => {trigger?: (name: string, data?: unknown) => unknown}, $?: (el: Element) => {trigger?: (name: string, data?: unknown) => unknown}})|null} */ (
      select.ownerDocument.defaultView
    );
  const jq = win?.jQuery ?? win?.$;
  const wrapped = typeof jq === "function" ? jq(select) : null;
  if (typeof wrapped?.trigger === "function") {
    wrapped.trigger("chosen:updated");
    wrapped.trigger("change", { selected: option.value });
  } else {
    select.dispatchEvent(new Event("input", { bubbles: true }));
    select.dispatchEvent(new Event("change", { bubbles: true }));
  }
};

/**
 * 填充作业/考试样式（.line_answer_ct + .selectBox）连线题。
 * @param {Element} node
 * @param {[Map<string, MatchingItem>, Map<string, MatchingItem>]} originalGroups
 * @param {[string, string][]} pairs
 */
const fillDropdownMatching = (node, originalGroups, pairs) => {
  /** @type {{dropdown: HTMLElement, option: HTMLAnchorElement}[]} */
  const actions = [];
  for (const [left, right] of pairs) {
    const leftItem = originalGroups[0].get(normalizeMatchingLabel(left));
    const rightItem = originalGroups[1].get(normalizeMatchingLabel(right));
    const row = leftItem
      ? /** @type {HTMLElement|null} */ (
          node.querySelector(SELECTORS.workExam.matching.row(leftItem.value))
        )
      : null;
    const option = rightItem
      ? /** @type {HTMLAnchorElement|null} */ (
          row?.querySelector(
            SELECTORS.workExam.matching.option(rightItem.value),
          )
        )
      : null;
    const dropdown = /** @type {HTMLElement|null} */ (
      row?.querySelector(SELECTORS.workExam.matching.dropdown) ?? null
    );
    assert(option && dropdown, `连线题未找到配对 ${left}:${right} 对应的选项`);
    actions.push({ dropdown, option });
  }
  for (const { dropdown, option } of actions) {
    dropdown.click();
    option.click();
  }
};

/**
 * 填充章节测验美化下拉样式（.thirdUlList .lineOption + select.dept_select）连线题。
 * @param {Element} node
 * @param {[Map<string, MatchingItem>, Map<string, MatchingItem>]} originalGroups
 * @param {[string, string][]} pairs
 */
const fillSelectMatching = (node, originalGroups, pairs) => {
  const rows = Array.from(node.querySelectorAll(SELECTORS.quiz.matching.rows));
  /** @type {{select: HTMLSelectElement, option: HTMLOptionElement}[]} */
  const actions = [];
  for (const [left, right] of pairs) {
    const leftItem = originalGroups[0].get(normalizeMatchingLabel(left));
    const rightItem = originalGroups[1].get(normalizeMatchingLabel(right));
    const row = leftItem ? findSelectRow(rows, leftItem) : null;
    const select = /** @type {HTMLSelectElement|null} */ (
      row?.querySelector(SELECTORS.quiz.matching.select) ?? null
    );
    const option =
      select && rightItem ? findSelectOption(select, rightItem) : null;
    assert(
      select && option,
      `连线题未找到配对 ${left}:${right} 对应的下拉选项 (rows=${rows.length}, options=${select ? Array.from(select.options, (opt) => `${opt.value}=${opt.textContent?.trim()}`).join("/") : "<none>"})`,
    );
    actions.push({ select, option });
  }
  for (const { select, option } of actions) {
    applySelectOption(select, option);
  }
};

/**
 * 将采集时的显示配对映射到当前 DOM 并选择对应选项；支持两遍之间重新排序及两种超星连线布局。
 * @param {Element} node 当前连线题容器。
 * @param {string[]} options 采集时的选项文字与显示标识。
 * @param {string} content `1:G;2:A` 格式的配对。
 * @returns {void}
 */
export const fillMatching = (node, options, content) => {
  const { mode, groups: currentGroups } = readGroups(node);
  /** @type {[Map<string, MatchingItem>, Map<string, MatchingItem>]} */
  const originalGroups = [new Map(), new Map()];
  const used = [new Set(), new Set()];
  for (const option of options) {
    const match = option.match(/^第([12])组 (\S+) ([\s\S]*)$/);
    assert(match, `连线题选项格式异常: ${option}`);
    const [, group, label, text] = match;
    const groupIndex = Number(group) - 1;
    const candidates = currentGroups[groupIndex];
    // 第二遍可能重新排列选项，用采集时的文字找到当前页面的内部标识；同名文本优先按原标识消歧并去重。
    const exactIndex = candidates.findIndex(
      (entry, idx) =>
        !used[groupIndex].has(idx) &&
        entry.text === text &&
        normalizeMatchingLabel(entry.label) === normalizeMatchingLabel(label),
    );
    const fallbackIndex =
      exactIndex >= 0
        ? exactIndex
        : candidates.findIndex(
            (entry, idx) => !used[groupIndex].has(idx) && entry.text === text,
          );
    const item = fallbackIndex >= 0 ? candidates[fallbackIndex] : null;
    assert(item, `连线题未在当前页面找到选项: ${option}`);
    used[groupIndex].add(fallbackIndex);
    originalGroups[groupIndex].set(normalizeMatchingLabel(label), item);
  }

  const rawPairs = content
    .replace(/；/g, ";")
    .replace(/：/g, ":")
    .split(";")
    .map((pair) => pair.trim())
    .filter(Boolean);
  assert(rawPairs.length > 0, `连线题答案为空或格式无效: ${content}`);

  /** @type {[string, string][]} */
  const pairs = rawPairs.map((pair) => {
    const parts = pair.split(":").map((part) => part.trim());
    assert(parts.length === 2, `连线题配对格式异常: ${pair}`);
    return [parts[0], parts[1]];
  });

  if (mode === "select") {
    fillSelectMatching(node, originalGroups, pairs);
  } else {
    fillDropdownMatching(node, originalGroups, pairs);
  }
};
