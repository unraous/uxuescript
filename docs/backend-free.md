# 独立脚本

浏览器中可用油猴自动加载，也可在控制台单次运行。两种方式使用同一套课程脚本，无需 API Key。请选择其中一种，避免在同一页面重复启动。

支持视频、音频和 PDF，能处理可识别的视频互动题和「继续学习」批注。默认静音、不锁定倍速，操作等待时间为 1 秒，上下浮动 25%。**课堂回看和章节测验会跳过**，请自行核对任务点。需要处理这些任务或使用作业、考试辅助答题时，请使用[桌面端](usage/desktop.md)。

## 油猴安装

用装有 Tampermonkey 的浏览器打开 [uxuescript.user.js](https://github.com/unraous/uxuescript/releases/latest/download/uxuescript.user.js)，按扩展提示安装。脚本随正式版本发布。

进入学习通课程播放页后确认启动。油猴只在顶层页面地址匹配 `*://mooc1.chaoxing.com/mycourse/studentstudy*` 时自动加载。在课程列表或概览页看不到提示时，请先打开具体章节。

## 控制台运行

下载发行附件 [core.js](https://github.com/unraous/uxuescript/releases/latest/download/core.js)。自行构建时，运行 [`pnpm build:scripts`](development/build.md#注入脚本) 后使用 `dist/scripts/core.js`。

### 操作步骤

1. 登录学习通网页版，进入课程播放页面。

   ![学习通课程播放页面](assets/backend-free/1748434809500.jpg)

2. 按 F12 打开开发者工具，切换到 **Console（控制台）**。

   ![打开开发者工具](assets/backend-free/1748434330109.jpg)

3. 复制完整 `core.js` 并粘贴到控制台。截图中的旧文件名 `main.js` 应替换为当前的 `core.js`。

   ![将脚本粘贴到控制台](assets/backend-free/1748434420451.jpg)

4. 按 Enter 执行，再按页面提示确认启动。

   ![脚本启动后的提示](assets/backend-free/1748434648962.jpg)

## 停止与排障

- 选择「取消」可放弃启动。运行中按 F5 刷新即可停止。油猴会在匹配页面再次询问，控制台方式需重新粘贴。
- 只运行已核对来源和内容的脚本。浏览器阻止粘贴时，可改用上面的油猴安装方式。
- 使用中文浏览器界面。页面结构或语言变化可能影响识别。更新脚本后仍有问题，请提供[复现步骤和脱敏日志](troubleshooting.md#获取日志与提交反馈)。
