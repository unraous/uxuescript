# 开发与构建

## 环境

使用根目录 `.node-version` 指定的 Node.js，以及 [CI](../../.github/workflows/ci.yml) 中指定的 pnpm 版本。Rust 使用 stable，项目尚未声明 MSRV；Tauri 版本以项目依赖和锁文件为准。

Windows 还需安装 Microsoft C++ Build Tools（Desktop development with C++ 工作负载）和 WebView2 Evergreen Runtime。仓库的 [Cargo 配置](../../.cargo/config.toml) 指定 `lld-link.exe` 与 `target-cpu=x86-64-v3`，需确保链接器可用；生成的程序要求处理器支持 x86-64-v3。

在仓库根目录安装依赖并启动桌面端：

```powershell
pnpm install --frozen-lockfile
pnpm tauri dev
```

只调试 Vue 界面可运行 `pnpm dev`。验证 IPC、课程 WebView 和本地配置读写需启动桌面端。Linux 系统依赖见 [CI 的安装步骤](../../.github/workflows/ci.yml)。

## 注入脚本

运行 `pnpm build:scripts` 可单独构建脚本。每个入口打包成可独立执行的 IIFE，输出目录为 `dist/scripts/`。

| 产物 | 用途 |
| --- | --- |
| `embedded/*.js` | 每个入口的压缩版本。Rust 通过 [`include_script!`](../../src-tauri/src/core/script.rs) 在编译时嵌入 |
| `core.js` | 可直接粘贴到浏览器控制台的课程脚本 |
| `uxuescript.user.js` | 同一课程入口，附带油猴元数据和构建配置中的版本号 |

### 修改或新增入口

在 [`injected/entries.json`](../../injected/entries.json) 中登记产物名和模块路径，模块导出 `main`。[构建器](../../scripts/build-scripts.mjs) 生成虚拟入口调用它，由 Vite 和 Rolldown 打包。需要宿主自动注入时，还要核对[页面分类和注入时机](../architecture/overview.md#课程自动化与独立脚本)。

- `chaoxing/` 负责平台业务与 DOM 适配，`utils/` 提供通用工具，`runtime/` 处理 WebView 环境。模块按同名文件和目录组织，如 `course.js` 与 `course/`。
- 同目录用相对路径，跨目录用 `@injected/`。构建与 Vitest 共用[别名配置](../../scripts/script-aliases.mjs)，编辑器映射见 [jsconfig.json](../../jsconfig.json) 和 [tsconfig.json](../../tsconfig.json)。
- 用 JSDoc 声明 JavaScript 类型。脚本、JS 测试和构建工具启用 `checkJs` 与 `noImplicitAny`。运行 `node scripts/typecheck.cjs --noEmit` 同时检查这些文件和 Vue/TypeScript 项目。
- `typescript` 指向 TS 6，供 ESLint 和 Vue 检查器调用编译器 API。`@typescript/native` 保留 TS 7 及其 `tsc` 命令。

### 修改后未生效

`pnpm tauri dev` 启动 `pnpm dev`，先构建脚本再启动界面开发服务器。新增入口或修改监听配置后要重启开发进程。修改已有模块时，按顺序检查两处：

1. Vite 是否重新生成了对应的 `dist/scripts/embedded/` 文件。公开的两份课程脚本也会随课程入口更新。
2. Tauri 是否触发 Rust 重编译和应用重启。检查 `additionalWatchFolders` 与根目录 `.taurignore` 是否允许监听 `dist/scripts/`。

`pnpm build` 先构建界面，再生成脚本，避免界面构建清空 `dist/` 时删除脚本。直接运行 Cargo 前需准备[共享配置和脚本](#共享构建配置)。

## 共享构建配置

版本、应用标识、更新端点和安装器共享数据在 [`config/build.json`](../../config/build.json) 维护，由 [`sync-config.mjs`](../../scripts/sync-config.mjs) 同步到 package.json、Cargo.toml、Tauri 配置和 MSI WXS。

这些目标文件仍是可编辑文件，各自维护依赖和非共享配置；共享字段以 `config/build.json` 为准，同步时会被覆盖。前端 dev、test、build 及 `pnpm tauri` 已包含同步步骤，直接运行 Cargo 前在根目录执行以下两条命令，确保共享字段和内嵌脚本都是最新的。

```powershell
pnpm sync:config
pnpm build:scripts
```

## IPC 绑定与权限

这条管线以 Rust 命令声明为输入，与共享构建配置同步分开。命令使用 `#[uxs_commands::command]`；宏收集命令，注册 handler 并同步应用命令 allowlist，TypeScript 绑定导出到 `src/services/cmds.ts`。

修改命令或 DTO 后，完成[上述准备](#共享构建配置)，再在仓库根目录运行 `cargo sync-bindings`。

开发模式启动应用也会导出绑定。检查生成差异与本次声明是否一致，不手改绑定和 `commands-*.json`；WebView 能力与远程来源范围仍在 capabilities 中维护。

## 验证与打包

与共享 CI 一致的基础检查：

```powershell
pnpm test
pnpm lint:scripts
pnpm fmt:scripts:check
pnpm build
cargo test --workspace --locked
```

`pnpm test` 和 `pnpm build` 会同步构建配置。脚本格式检查失败时，可运行 `pnpm fmt:scripts` 修复后复查。Rust workspace 测试包含命令宏 crate；默认跳过需要外部服务的用例。测试分组与按需联测见[测试说明](../../tests/README.md)。

生成桌面端发行包：

```powershell
pnpm tauri build
# 仅生成 Windows MSI
pnpm tauri build --bundles msi
```

默认安装包在 `target/release/bundle/`，可执行文件在 `target/release/`；设置 `CARGO_TARGET_DIR` 时以该目录为准。`pnpm build:windows` 在构建后从默认输出目录归档便携 EXE。

正式交付的标签、签名、镜像与安装验证见[发布指南](release.md)。
