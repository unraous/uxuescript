# Task-Specific Engineering Guidance

Read only the sections that apply to the current task. The repository-wide rules are in [`../AGENTS.md`](../AGENTS.md).

## Code Generation and Architecture

- Before changing macros, handlers, or generated code, inspect the existing `uxs_commands` pipeline and relevant helper crates. Extend that pipeline where it already owns the behavior; avoid duplicate scripts, ad-hoc AST string parsers, or scattered initialization.
- For Rust type reflection and TypeScript bindings, prefer compiler-supported mechanisms or established crates such as `tauri_specta` over a custom string-to-type mapper. A local implementation is reasonable only when the existing tools do not meet a demonstrated requirement; explain that requirement.
- Keep related compile-time outputs, such as permission JSON and TypeScript bindings, coordinated within the existing macro traversal when extending it. Keep `src/lib.rs` and `src/main.rs` free of generation/export boilerplate.
- Preserve the primary Tauri handler routing, including unannotated IPC commands, when adding sub-system helpers or macro expansions.

## Proportional Layout

- The project intentionally aligns CSS `vw`, `vh`, `%`, and flex proportions with Rust `LogicalSize` factors in `webview.rs`. Check both sides of a layout change.
- Do not call a proportional factor a "hardcoded hack" solely because it is numeric. Judge whether it maintains the intended alignment across window sizes.

## Data and Code Organization

- Keep `LLMConfig`, `LLMProvider`, and similar config/payload structs as pure data. Put locking and operations in command or service handlers, not getters, setters, callbacks, or mutex methods on DTOs.
- Group templates by directory (for example, `requests/default.json`) without repeating the directory name in filenames.
- Split genuinely monolithic match blocks into focused helpers. Avoid repeating module or protocol prefixes in names already scoped by a submodule.
- In Rust, do not use `ref` when matching `Copy` or reference types such as `Option<&str>`; keep Serde attributes minimal.

## Standalone Script Contract

- Source modules in `injected/` may use imports. Each bundled entry must run independently. Keep `dist/scripts/core.js` directly executable by pasting it into the browser console. Tauri embeds the minified builds from `dist/scripts/embedded/` through `include_script!`. See the [build guide](../docs/development/build.md).
- Preserve progressive enhancement: without Tauri, the script uses defaults and handles supported non-Quiz tasks; with Tauri, it gains configuration, Quiz solving, and status IPC. This dual mode predates the Tauri rewrite and is a product contract inherited from `uXuexitongJS`.
- Chaoxing DOM dependence is inherent to third-party page automation. Assess selector isolation, waits, iframe transitions, and failure boundaries rather than treating DOM dependence itself as a defect.

## WebView Behavior

- Base remote WebView security findings on the effective label, remote-origin scope, capability merging, and exact allowed commands; the presence of Tauri IPC alone does not imply broad access.
- Verify startup and navigation conclusions against actual WebView creation order and logs. WebView2 initial navigation is timing-sensitive; do not add startup `reload` calls without evidence of the state being fixed.

## Review and Reporting

- Check the worktree, normal call paths and runtime logs before relying on history or framework conventions. Use observed event order for lifecycle claims.
- Establish reachability, frequency and impact before calling a finding a normal-use defect. Identify exceptional triggers separately. Distinguish unfinished migrations, intentional constraints and removed experiments from current defects.
- Assess feature completeness separately from code quality, and technical ownership separately from AI-assisted volume. Judge modularity by responsibilities and delivery constraints. Evaluate public documentation against the release stage and historical workflow.
- For project evolution or author assessments, inspect Git history and `../uXuexitongJS` when available. A cross-version capability gap requires repeated absence with no contrary design evidence. A snapshot or large deletion alone cannot establish inability or wasted effort.
- Lead with observed behavior and evidence. Label inferences about intent, historical cost, age, seniority, rarity or growth. Avoid speculative weaknesses added for balance.

## Zed and Agent Environment

- The Zed terminal and Agent command runner may have different sandbox access even on the same Windows machine. If a command works for the user but not the Agent, check `Get-Command <command> | Format-List CommandType,Source,Definition` and `<command> --version` in the user's terminal before concluding it is unavailable.
- Treat `Access is denied` for a known user-level executable as a possible sandbox or permission boundary. Do not tell the user to reinstall pnpm solely from an Agent-runner failure, or change source, lockfiles, or build scripts to work around that boundary. Use the Zed terminal or request access when needed.
- When using ACP file-edit tools in Zed, pass raw multiline text with actual line breaks, never manually double-escaped `\n` literals.
- Prefer `client_*` editing tools for Zed buffer synchronization **when those tools are available**. In other environments, use the available file-edit mechanism.
