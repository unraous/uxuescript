# Repository Agent Instructions

## Task and completion

- Derive the deliverable and observable success criteria from the user's request. Work autonomously within scope until each criterion is verified or genuinely blocked.
- Resolve routine implementation choices from project evidence. Ask when a missing decision changes the requested outcome or requires authorization.
- Preserve existing changes, including untracked files, unless the user explicitly authorizes changing them.
- Ground decisions in current code and normal call paths. Revisit dependent conclusions when evidence changes.
- Match verification to the affected behavior. Start with focused checks for local edits and expand coverage when shared behavior changes. Fix in-scope failures and recheck.
- Verify the current state before claiming success, especially after interruptions. Distinguish local changes, passing checks, commits, pushes and published releases. Report outstanding checks and concrete blockers.
- Lead with the best-supported conclusion. State material uncertainties and tradeoffs directly. When challenged, reassess the evidence and correct specific mistakes. Skip praise and generic preambles.

## Code and documentation

- Follow [design principles](CODE_OF_CONDUCT.md) when writing or reviewing code. Inspect nearby patterns before adding helpers or pipelines. Define functions and methods above their callers within each file.
- Add guards, fallbacks and lifecycle checks only for actual flows or realistic failures. Comment on non-obvious triggers and reasons.
- Reserve silent `null` or empty returns for expected absence. Propagate or raise unexpected errors. If continuing with a sentinel, log a warning with diagnostic context.
- Update the owning document. Keep contracts, rationale and operations locally complete. Link to related subjects instead of duplicating details or recording task history.

## Commits

- Use `git cz` for every commit. Its configuration governs messages.
- If unavailable in the sandbox, check the normal user shell and user-level installation paths. Use an existing installation through authorized access. If missing, pause and ask before installing. Never substitute a manual commit.

## Releases

Treat requested versions as `v`-prefixed release tags unless specified otherwise. Keep package and build versions unprefixed.

## Task guidance

Before code changes, commit preparation or releases, read relevant [lessons](LESSONS.md). Record newly verified recurring risks there after corrections.

Consult the [architecture overview](docs/architecture/overview.md) for boundaries, [build guide](docs/development/build.md) for builds and generation, [test guide](tests/README.md) for validation and [release guide](docs/development/release.md) for delivery.

Before working in these areas, read only the matching sections of the task-specific guidance.

- [Rust macros, handler registration and generated bindings](.agents/AGENTS.md#code-generation-and-architecture)
- [CSS, Vue layout, native window sizing and alignment](.agents/AGENTS.md#proportional-layout)
- [Config DTOs, templates and Rust naming](.agents/AGENTS.md#data-and-code-organization)
- [`injected/`, script builds and injection](.agents/AGENTS.md#standalone-script-contract)
- [Tauri WebView security, startup and navigation](.agents/AGENTS.md#webview-behavior)
- [Repository review, diagnosis and project or author assessment](.agents/AGENTS.md#review-and-reporting)
- [Zed terminal, Agent runner, pnpm access and ACP tools](.agents/AGENTS.md#zed-and-agent-environment)
