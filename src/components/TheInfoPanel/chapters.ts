interface Topic {
  heading?: string;
  paragraphs: string[];
  links?: { text: string; href: string }[];
}

interface GuideChapter {
  title: string;
  shortTitle?: string;
  steps?: { title: string; description: string }[];
  topics: Topic[];
}

export const chapters: GuideChapter[] = [
  {
    title: "快速上手",
    steps: [
      {
        title: "配置模型",
        description: "只看视频、听音频或阅读 PDF，可跳过这一步。处理章节测验、作业或考试前，在「配置 → 模型」（Configuration → API）选择供应商和模型，按需填写密钥，测试连接后保存。",
      },
      {
        title: "打开学习页面",
        description: "在右侧登录学习通，进入课程章节，或打开作业、考试的答题页。",
      },
      {
        title: "确认启动",
        description: "章节测验填完后会自动提交，提交前不会再次询问。模型答案可能有误。请先阅读提示，点击 Yes 启动或 No 取消。默认需等倒计时结束才能启动，可在通用设置中开启「跳过读秒」。",
      },
      {
        title: "停止任务",
        description: "点击课程工具栏的刷新按钮或 Home 即可停止。刷新后需重新确认才能启动课程任务。",
      },
    ],
    topics: [
      {
        paragraphs: [
          "遇到可识别的视频批注，程序会点击“继续学习”。程序也会尝试回答视频互动题。这两项操作都无需配置模型。",
        ],
      },
    ],
  },
  {
    title: "答题与提交",
    shortTitle: "答题提交",
    topics: [
      {
        heading: "章节测验",
        paragraphs: [
          "程序填完答案后自动提交。遇到不支持的题型时，程序会停止提交，请自行处理。",
        ],
      },
      {
        heading: "独立作业",
        paragraphs: [
          "程序填写整页并暂存答案。请核对答案后自行提交。",
        ],
      },
      {
        heading: "可整卷预览的考试",
        paragraphs: [
          "程序自动进入预览页。确认启动后，程序填写整卷，文本题逐空暂存。请核对答案、自行保存并交卷。",
        ],
      },
      {
        heading: "无法整卷预览的考试",
        paragraphs: [
          "仅支持能自由回看、答题顺序不限的普通考试。限制回看、单题限时或分组限时的考试均不支持。",
          "请从第一题启动，运行时不要手动跳题。程序先逐题收集题目，再回到第一题逐题填写并暂存。完成后请核对答案并自行交卷。",
          "在答题页内刷新同一道题，可继续当前进度。使用工具栏刷新、离开答题页或遇到报错后，需从第一题重新启动。",
        ],
      },
      {
        heading: "提交前检查",
        paragraphs: [
          "作业和考试支持单选、多选、判断、填空、简答和连线题。请按结束提示中的题号，补答不支持的题目。",
          "程序不会自动交卷。请留意考试倒计时，到时是否自动交卷由平台规则决定。",
        ],
      },
    ],
  },
  {
    title: "常见问题与反馈",
    shortTitle: "常见问题",
    topics: [
      {
        heading: "视频播完了，为什么任务还没完成？",
        paragraphs: [
          "部分课程按观看时长解锁任务。若倍速播放后任务未完成或页面没有跳转，请清空「锁定倍速」（Speed Lock），保存后以原速重试。",
        ],
      },
      {
        heading: "为什么最小化窗口后视频会暂停？",
        paragraphs: [
          "部分电脑会冻结最小化的课程页面。请直接切换到其他应用，避免最小化窗口。",
        ],
      },
      {
        heading: "为什么答题一直没有响应？",
        paragraphs: [
          "如果日志中出现 429，说明模型服务限制了请求频率。程序会暂停片刻，再逐个重试请求。若重试失败，可稍后再试，也可换用其他模型或供应商。",
        ],
      },
      {
        heading: "提示答案格式错误或不完整，怎么办？",
        paragraphs: [
          "程序会自动重试出错的批次。如果重试仍然失败，本次不会填写或提交答案。请记下报错原因，检查模型配置后重试。",
        ],
      },
      {
        heading: "问题反馈",
        paragraphs: ["请先更新到最新版本。如果问题仍然存在，可通过以下方式反馈。"],
        links: [
          { text: "GitHub Issues", href: "https://github.com/unraous/uxuescript/issues" },
          { text: "unraous@qq.com", href: "mailto:unraous@qq.com" },
        ],
      },
      {
        heading: "使用声明",
        paragraphs: [
          "本项目开源、非营利，仅供学习与技术交流。请遵守平台规则，自行承担使用风险和责任。",
          "当前版本仍在重构和快速迭代，稳定性有限。受测试资源限制，部分课程可能存在兼容性问题。",
        ],
      },
    ],
  },
];
