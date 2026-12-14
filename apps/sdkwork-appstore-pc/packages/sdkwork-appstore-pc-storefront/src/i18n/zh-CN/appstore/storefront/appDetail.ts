export const appDetail = {
  header: {
    back: '返回',
    get: '获取',
    share: '分享应用',
    wishlist: '收藏应用',
    wishlisted: '取消收藏',
    backToStore: '返回',
    shareApp: '分享应用',
    inAppPurchases: '内购/订阅扩展'
  },
  install: {
    forOs: '安装 {{os}} 版',
    downloadForOs: '下载 {{os}} 版',
    download: '下载',
    downloading: '下载中...',
    choosePlatform: '选择平台',
    unavailableFor: '暂不支持 {{os}}',
    chooseHint: '请选择与当前设备匹配的安装包。',
    moreOptions: '更多下载选项',
    menuTitle: '可选安装包',
    thisDevice: '当前设备',
    recommended: '推荐',
    alsoFor: '另支持 {{platforms}}',
    emulatedHint: '该安装包在当前设备上以兼容模式运行',
    incompatibleHint: '可能无法在当前设备运行',
    incompatibleWarning: '该安装包可能无法在当前设备运行',
    artifactPending: '安装包尚未发布',
    archUnknown: '通用',
    openInstalled: '打开',
    installedHint: '已安装到当前设备',
    buy: '购买'
  },
  downloads: {
    title: '安装包下载',
    subtitle: '按系统与 CPU 架构选择已发布的安装包',
    install: '安装',
    acquire: '获取',
    download: '下载',
    pending: '暂未发布'
  },
  downloadPanel: {
    title: '下载与分发',
    subtitle: '选择 PC、H5、移动端 App 或小程序获取该应用',
    open: '打开链接',
    copyLink: '复制链接',
    copyShareLink: '复制本页链接',
    copied: '已复制',
    copyFailed: '复制失败，请手动复制',
    pc: {
      title: 'PC 版',
      description: 'Windows、macOS、Linux 安装包，以及桌面网页访问地址',
      accessLabel: 'PC 访问地址'
    },
    h5: {
      title: 'H5 版',
      description: '在浏览器中直接使用，也可扫码在手机上打开'
    },
    mobileApp: {
      title: '移动端 App',
      description: '扫码在手机上安装或打开移动端应用'
    },
    miniprogram: {
      title: '小程序',
      description: '扫码在对应平台中打开该应用的小程序',
      platformNames: {
        wechat: '微信小程序',
        alipay: '支付宝小程序',
        douyin: '抖音小程序',
        qq: 'QQ 小程序'
      }
    }
  },
  notFound: '未找到该应用',
  goBack: '返回上页',
  stats: {
    ratings: '评分',
    age: '年龄',
    charts: '排行榜',
    developer: '开发者',
    downloads: '次总下载',
    ageRating: '适合年龄',
    category: '类别分类',
    yearsOld: '岁+'
  },
  description: {
    title: '关于此应用'
  },
  whatsNew: {
    title: '新功能',
    version: '版本 {{version}}'
  },
  specEval: {
    title: 'AI 模型测评',
    subtitle: '《{{name}}》为多规格测评应用：覆盖 {{model}} 个模型与 {{agent}} 个 Agent 候选，每个规格独立评分与评论。',
    kind: {
      all: '全部规格',
      model: '模型',
      agent: 'Agent'
    },
    benchmarkLabel: '官方基准分',
    sampleSize: '样本 {{count}} {{unit}}',
    sampleUnit: {
      votes: '票',
      tasks: '任务',
      questions: '题'
    },
    rankSuffix: '名',
    userRatingLabel: '用户评分 · {{count}} 条',
    communityLabel: '社区实测',
    communityDesc: '已有 {{count}} 位用户为 {{name}} 打分，你的实测可以帮更多人选择。',
    communityHint: '基准分来自官方题组，用户评分来自真实使用反馈',
    reviewsTitle: '{{name}} 的规格评价',
    writeReview: '评价此规格',
    formTitle: '为 {{name}} 打分并写评价',
    commentPlaceholder: '描述 {{name}} 在该测评中的表现、优点与不足...',
    defaultTitle: '{{name}} 规格评价',
    submitBtn: '发布规格评价',
    loading: '正在加载各规格评分...',
    noReviews: '{{name}} 暂无评价，快来给出第一个评分吧！'
  },
  reviews: {
    title: '评分与玩家评价',
    writeReview: '撰写玩家评价',
    cancelReview: '取消评价',
    noReviews: '暂无评价，快来抢先留下第一条精彩评论吧！',
    formTitle: '撰写您的使用心得与打分',
    defaultUser: 'SDKWork 用户',
    defaultTitle: '强烈推荐该应用',
    namePlaceholder: '您的昵称（选填）',
    titlePlaceholder: '评价标题（如：界面流畅，上手简单）',
    commentPlaceholder: '详细描述您的游戏体验、改进建议或喜爱之处...',
    submitSuccess: '提交成功！',
    submitting: '正在提交...',
    submitBtn: '发布评价',
    outOf: '满分 5.0 分',
    totalReviews: '累计 {{count}} 条真实评价',
    userLabel: '用户: {{user}}',
    helpful: '有用',
    submitReview: '发表评价',
    ratingLabel: '我的评分',
    averageRating: '综合评分',
    basedOn: '基于 {{count}} 位用户打分',
    missingAppId: '无法提交评价：缺少应用 ID',
    loginRequired: '请先登录后再评价',
    submitFailed: '提交失败，请稍后重试'
  },
  info: {
    title: '信息',
    provider: '供应商',
    size: '大小',
    category: '分类',
    language: '语言',
    ageRating: '年龄分级',
    compatibility: '兼容性'
  },
  inAppPurchases: {
    title: 'App 内购买'
  },
  privacy: {
    title: 'App 隐私',
    seeDetails: '查看详情',
    developerPractices: '开发者 {{developer}} 表明该 App 的隐私惯例可能包括下述的数据处理方式。',
    linkedTitle: '与您关联的数据',
    linkedDesc: '可能会收集以下数据并与您的身份关联：',
    notLinkedTitle: '未与您关联的数据',
    notLinkedDesc: '可能会收集以下数据，但不会与您的身份关联：',
    subtitle: '开发者已明确声明本软件的数据处理规范，保障您的个人隐私与系统安全。'
  },
  moreByDeveloper: {
    title: '{{developer}} 的更多作品',
    seeAll: '查看全部',
    noOtherApps: '该开发者暂无其他应用。'
  },
  recommendations: {
    boardGameTitle: '相似棋牌游戏推荐',
    similarTitle: '同类热门推荐',
    badge: '智能算法匹配',
    boardGameSubtitle: '根据《{{name}}》的规则与玩法，为您推荐热门棋牌对局应用',
    similarSubtitle: '基于《{{name}}》的功能与分类算法为您精准匹配',
    hall: '棋牌大厅',
    matchPercent: '{{percent}}% 匹配',
    playersTenThousand: '{{count}}万玩家',
    playersExact: '{{count}}玩家',
    open: '打开',
    get: '获取'
  }
};
