-- zh-CN release notes for storefront releases (tenant 100001).

INSERT INTO appstore_application_release_note_localization
    (id, tenant_id, organization_id, release_id, locale, release_notes, created_at, updated_at)
VALUES
    ('note-app-qwen-320', '100001', '0', 'rel-app-qwen-320', 'zh-CN', '• 新增 AI 深度思考推理模式
• 支持拖拽解析 PDF/Word/Excel 大型文档与代码库
• 性能优化与侧边栏快捷唤醒', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-deepseek-150', '100001', '0', 'rel-app-deepseek-150', 'zh-CN', '• 开放 Reasoning 逻辑思维过程实时展开
• 强化数学与 Code 单元测试能力
• 优化多线程推理响应速度', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-kimi-281', '100001', '0', 'rel-app-kimi-281', 'zh-CN', '• 升级 Kimi 探索版多步深度搜索
• 支持超长 PDF 格式化对比与表格重构', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-cursor-0420', '100001', '0', 'rel-app-cursor-0420', 'zh-CN', '• 新增 Agent 模式并行任务
• 支持更多代码库索引类型', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-tencent-ima-260', '100001', '0', 'rel-app-tencent-ima-260', 'zh-CN', '• 新增个人知识库深度问答
• 支持多格式文档导入', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-midjourney-610', '100001', '0', 'rel-app-midjourney-610', 'zh-CN', '• 新增风格参考与角色一致性
• 提升 4K 出图分辨率', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-doubao-230', '100001', '0', 'rel-app-doubao-230', 'zh-CN', '• 新增图像理解与文档问答
• 优化多轮对话上下文管理', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-perplexity-461', '100001', '0', 'rel-app-perplexity-461', 'zh-CN', '• 支持聚焦搜索与专业模式
• 新增研究笔记工作区', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-suno-400', '100001', '0', 'rel-app-suno-400', 'zh-CN', '• 新增完整专辑生成模式
• 支持自定义歌词与翻唱', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-v0-240', '100001', '0', 'rel-app-v0-240', 'zh-CN', '• 支持多页面应用生成
• 新增设计系统模板', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-bolt-310', '100001', '0', 'rel-app-bolt-310', 'zh-CN', '• 支持数据库 schema 自动生成
• 新增部署一键集成', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-manus-200', '100001', '0', 'rel-app-manus-200', 'zh-CN', '• 新增任务沙箱与审批流
• 支持团队 Agent 共享', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-coze-350', '100001', '0', 'rel-app-coze-350', 'zh-CN', '• 新增插件市场
• 优化工作流调试体验', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-code-playground-182', '100001', '0', 'rel-app-code-playground-182', 'zh-CN', '• 新增 Python 3.12 环境
• 支持共享运行链接', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-runway-370', '100001', '0', 'rel-app-runway-370', 'zh-CN', '• 新增 Gen-3 视频模型
• 支持多镜头脚本生成', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-elevenlabs-290', '100001', '0', 'rel-app-elevenlabs-290', 'zh-CN', '• 新增 32 种语言支持
• 优化低延迟流式合成', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-comfyui-035', '100001', '0', 'rel-app-comfyui-035', 'zh-CN', '• 新增工作流模板库
• 支持多模型并行队列', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-flux-120', '100001', '0', 'rel-app-flux-120', 'zh-CN', '• 新增 FLUX.1 Pro 接入
• 支持批量生成与提示词优化', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-notion-ai-390', '100001', '0', 'rel-app-notion-ai-390', 'zh-CN', '• 新增 AI 会议纪要总结
• 支持数据库问答', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-rag-knowledge-210', '100001', '0', 'rel-app-rag-knowledge-210', 'zh-CN', '• 新增混合检索与重排
• 支持多租户知识隔离', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-saas-starter-140', '100001', '0', 'rel-app-saas-starter-140', 'zh-CN', '• 新增 Stripe 计费集成
• 支持一键部署模板', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-agent-workspace-220', '100001', '0', 'rel-app-agent-workspace-220', 'zh-CN', '• 新增 Agent 市场
• 支持工作流版本管理', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-claude-190', '100001', '0', 'rel-app-claude-190', 'zh-CN', '• 升级 Claude 3.7 混合推理
• 支持超长代码库理解与重构', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-ai-arena-190', '100001', '0', 'rel-game-ai-arena-190', 'zh-CN', '• 新增联赛模式
• 支持自定义 Agent 策略', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-ai-story-200', '100001', '0', 'rel-game-ai-story-200', 'zh-CN', '• 新增多结局成就系统
• 支持自定义世界观', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-ai-pet-330', '100001', '0', 'rel-game-ai-pet-330', 'zh-CN', '• 新增宠物情绪系统
• 支持跨设备陪伴同步', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-ai-chess-170', '100001', '0', 'rel-game-ai-chess-170', 'zh-CN', '• 新增棋谱数据库检索
• 优化 AI 难度自适应', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-ai-dungeon-250', '100001', '0', 'rel-game-ai-dungeon-250', 'zh-CN', '• 新增随机事件系统
• 支持多人协作探险', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-ai-rpg-160', '100001', '0', 'rel-game-ai-rpg-160', 'zh-CN', '• 新增 NPC 长期记忆
• 开放世界动态经济系统', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-doudizhu-820', '100001', '0', 'rel-game-doudizhu-820', 'zh-CN', '• 新增 AI 陪练模式
• 优化匹配与防作弊', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-xiangqi-510', '100001', '0', 'rel-game-xiangqi-510', 'zh-CN', '• 新增残局挑战关卡
• 支持棋谱导入导出', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-mahjong-740', '100001', '0', 'rel-game-mahjong-740', 'zh-CN', '• 新增血流成河模式
• 优化断线重连', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-gomoku-300', '100001', '0', 'rel-game-gomoku-300', 'zh-CN', '• 新增悔棋与复盘
• 优化 AI 棋力', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-junqi-420', '100001', '0', 'rel-game-junqi-420', 'zh-CN', '• 新增排位赛季
• 优化行棋规则', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-guandan-600', '100001', '0', 'rel-game-guandan-600', 'zh-CN', '• 新增 AI 陪练搭档
• 优化出牌提示', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-mini-jump-240', '100001', '0', 'rel-game-mini-jump-240', 'zh-CN', '• 新增每日挑战模式', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-mini-2048-190', '100001', '0', 'rel-game-mini-2048-190', 'zh-CN', '• 新增无尽模式', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-mini-fruit-210', '100001', '0', 'rel-game-mini-fruit-210', 'zh-CN', '• 新增水果皮肤系统', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-mini-bird-150', '100001', '0', 'rel-game-mini-bird-150', 'zh-CN', '• 新增夜间模式', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-mobile-mc-1205', '100001', '0', 'rel-game-mobile-mc-1205', 'zh-CN', '• 新增洞穴与悬崖生物群系', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-mobile-ys-470', '100001', '0', 'rel-game-mobile-ys-470', 'zh-CN', '• 新增区域与角色', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-mobile-honor-860', '100001', '0', 'rel-game-mobile-honor-860', 'zh-CN', '• 新增英雄与赛季皮肤', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-game-mobile-cf-790', '100001', '0', 'rel-game-mobile-cf-790', 'zh-CN', '• 新增生化追击模式', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-wps-1280', '100001', '0', 'rel-app-wps-1280', 'zh-CN', '• 新增 AI 文档助手
• 优化 PDF 编辑', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-baidunetdisk-1120', '100001', '0', 'rel-app-baidunetdisk-1120', 'zh-CN', '• 新增 AI 相册整理', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-wechat-8030', '100001', '0', 'rel-app-wechat-8030', 'zh-CN', '• 新增视频号直播功能', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-douyin-2760', '100001', '0', 'rel-app-douyin-2760', 'zh-CN', '• 新增 AI 视频剪辑工具', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-feishu-765', '100001', '0', 'rel-app-feishu-765', 'zh-CN', '• AI 智能伙伴自动生成会议纪要
• 多维表格新增自动化流程
• 视频会议字幕准确率提升', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-dingtalk-760', '100001', '0', 'rel-app-dingtalk-760', 'zh-CN', '• 新增 AI 助理与听悟会议纪要
• 审批流程支持条件分支
• 修复已知问题并优化性能', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-wecom-412', '100001', '0', 'rel-app-wecom-412', 'zh-CN', '• 智能表格支持多视图
• 员工服务与审批体验优化', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-tencent-meeting-3281', '100001', '0', 'rel-app-tencent-meeting-3281', 'zh-CN', '• AI 小助手支持会议问答
• 智能纪要自动提炼行动项
• 弱网环境音质优化', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-tencent-docs-290', '100001', '0', 'rel-app-tencent-docs-290', 'zh-CN', '• 智能表格支持自动化与插件
• 文档协作性能优化', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-shimo-540', '100001', '0', 'rel-app-shimo-540', 'zh-CN', '• 新增 AI 润色与全文摘要
• 模板中心新增办公专题', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-yuque-421', '100001', '0', 'rel-app-yuque-421', 'zh-CN', '• 新增 AI 写作助手
• 知识库导出格式扩展', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-xmind-2501', '100001', '0', 'rel-app-xmind-2501', 'zh-CN', '• 新增 AI 生成思维导图
• 大纲模式支持一键演示', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-obsidian-189', '100001', '0', 'rel-app-obsidian-189', 'zh-CN', '• 画布与属性面板增强
• 同步性能与稳定性提升', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-mailmaster-635', '100001', '0', 'rel-app-mailmaster-635', 'zh-CN', '• 新增 AI 邮件摘要与智能回复
• 附件检索速度提升', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-nutstore-714', '100001', '0', 'rel-app-nutstore-714', 'zh-CN', '• 同步冲突智能处理
• 团队空间权限细化', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-aliyundrive-620', '100001', '0', 'rel-app-aliyundrive-620', 'zh-CN', '• 新增资源库与投播
• 相册智能整理升级', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-zoom-631', '100001', '0', 'rel-app-zoom-631', 'zh-CN', '• AI Companion 自动生成行动项
• 网络研讨会互动能力增强', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-acrobat-251', '100001', '0', 'rel-app-acrobat-251', 'zh-CN', '• AI 助手支持文档问答与摘要
• 批注体验优化', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-chatgpt-202630', '100001', '0', 'rel-app-chatgpt-202630', 'zh-CN', '• 高级语音模式更自然
• 实时视觉理解上线
• 数据分析图表导出', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-gemini-20262', '100001', '0', 'rel-app-gemini-20262', 'zh-CN', '• 深度研究模式生成完整报告
• 与 Gmail/Docs 集成加深', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-chatglm-460', '100001', '0', 'rel-app-chatglm-460', 'zh-CN', '• GLM-4 视觉理解能力上线
• 智能体模板市场扩充', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-spark-420', '100001', '0', 'rel-app-spark-420', 'zh-CN', '• 星火语音大模型升级
• 文档速读支持批量处理', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-yuanbao-280', '100001', '0', 'rel-app-yuanbao-280', 'zh-CN', '• 新增深度思考 R1 模式
• 公众号信源检索更全', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-copilot-21800', '100001', '0', 'rel-app-copilot-21800', 'zh-CN', '• Agent 模式支持多文件修改
• 多模型选择与自定义指令', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-windsurf-1124', '100001', '0', 'rel-app-windsurf-1124', 'zh-CN', '• Cascade 多步任务执行
• 终端命令自动审查', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-kling-160', '100001', '0', 'rel-app-kling-160', 'zh-CN', '• 1.6 模型画质与运动表现升级
• 支持尾帧续写', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-jimeng-310', '100001', '0', 'rel-app-jimeng-310', 'zh-CN', '• 图片 3.0 模型上线
• 智能画布支持批量出图', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-hailuo-192', '100001', '0', 'rel-app-hailuo-192', 'zh-CN', '• 新增图生视频能力
• 音色复刻自然度提升', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-notebooklm-140', '100001', '0', 'rel-app-notebooklm-140', 'zh-CN', '• 音频概览支持多语言
• 引用溯源体验优化', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-metaso-270', '100001', '0', 'rel-app-metaso-270', 'zh-CN', '• 新增今日热点追踪
• 学术模式检索范围扩大', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-snipaste-206', '100001', '0', 'rel-app-snipaste-206', 'zh-CN', '• 高 DPI 屏幕适配优化
• 贴图支持透明度调节', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-7zip-249', '100001', '0', 'rel-app-7zip-249', 'zh-CN', '• 更新 RAR 与 NSIS 解码支持
• 压缩性能提升', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-obs-studio-31002', '100001', '0', 'rel-app-obs-studio-31002', 'zh-CN', '• 全景与混合输出支持
• 编码器稳定性修复', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-vlc-3021', '100001', '0', 'rel-app-vlc-3021', 'zh-CN', '• 更新解码器与 HDR 支持
• 字幕同步精度提升', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-netease-music-315', '100001', '0', 'rel-app-netease-music-315', 'zh-CN', '• AI 个性化推荐升级
• 黑胶 VIP 权益扩展', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-eval-model-arena-120', '100001', '0', 'rel-app-eval-model-arena-120', 'zh-CN', '• 新增模型规格级评分与评论
• 覆盖 8 个主流模型规格', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-eval-agent-arena-110', '100001', '0', 'rel-app-eval-agent-arena-110', 'zh-CN', '• 新增 Agent 规格级评分与评论
• 覆盖 BirdCoder、Codex、Claude Code 等 6 个规格', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-eval-math-arena-100', '100001', '0', 'rel-app-eval-math-arena-100', 'zh-CN', '• 首发竞赛级数学题组基准
• 覆盖 6 个模型规格的解题准确率对比', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-eval-longctx-arena-100', '100001', '0', 'rel-app-eval-longctx-arena-100', 'zh-CN', '• 首发大海捞针与长文档问答基准
• 覆盖 5 个长上下文模型规格', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-eval-multimodal-arena-100', '100001', '0', 'rel-app-eval-multimodal-arena-100', 'zh-CN', '• 首发图像、图表与文档理解基准
• 覆盖 5 个多模态模型规格', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-eval-tools-arena-100', '100001', '0', 'rel-app-eval-tools-arena-100', 'zh-CN', '• 首发函数调用与任务规划基准
• 覆盖 6 个模型规格的工具调用可靠性对比', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-edu-k12-virtual-lab-100', '100001', '0', 'rel-app-edu-k12-virtual-lab-100', 'zh-CN', '• 首发课标对齐的 K12 实验任务基准
• 覆盖小学至高中理化生实验，每个规格独立评分与评论', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-edu-university-physics-lab-100', '100001', '0', 'rel-app-edu-university-physics-lab-100', 'zh-CN', '• 首发大学物理实验任务基准
• 覆盖误差分析、数据处理与设计性实验方案', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-edu-professional-skills-100', '100001', '0', 'rel-app-edu-professional-skills-100', 'zh-CN', '• 首发职业培训与行业认证实训基准
• 覆盖工程、信息科技与外语实训任务', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-tour-attraction-guide-100', '100001', '0', 'rel-app-tour-attraction-guide-100', 'zh-CN', '• 首发四地 5A 景区讲解基准
• 覆盖讲解准确性、文化知识覆盖与实用信息时效', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-tour-itinerary-planner-100', '100001', '0', 'rel-app-tour-itinerary-planner-100', 'zh-CN', '• 首发多日行程约束组合基准
• 覆盖城市漫游与景点行程规划能力对比', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-tour-multilingual-guide-100', '100001', '0', 'rel-app-tour-multilingual-guide-100', 'zh-CN', '• 首发小语种讲解覆盖基准
• 覆盖博物馆、遗址与多语言术语翻译', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-health-medical-qa-100', '100001', '0', 'rel-app-health-medical-qa-100', 'zh-CN', '• 首发安全性单列的医学问答基准
• 覆盖临床问答与医学教育考核，AI 输出不替代执业医师诊断', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-health-emr-quality-100', '100001', '0', 'rel-app-health-emr-quality-100', 'zh-CN', '• 首发脱敏病历质控基准
• 覆盖病历缺陷识别与结构化字段抽取', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-health-health-education-100', '100001', '0', 'rel-app-health-health-education-100', 'zh-CN', '• 首发宣教材料可读性基准
• 覆盖公共卫生宣教与健康管理表达', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-claude-code-210', '100001', '0', 'rel-app-claude-code-210', 'zh-CN', '• 新增子 Agent 并行任务与仓库级索引
• 支持 MCP 工具扩展与长任务续跑', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-birdcoder-120', '100001', '0', 'rel-app-birdcoder-120', 'zh-CN', '• 首发桌面端与浏览器端同源工作区
• 新增企业身份、权限与调用审计', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-codex-160', '100001', '0', 'rel-app-codex-160', 'zh-CN', '• 新增 CLI 本地执行与云端任务并行
• 支持多模型路由与变更摘要', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-antigravity-100', '100001', '0', 'rel-app-antigravity-100', 'zh-CN', '• 首发多 Agent 并行与执行回放
• 支持浏览器与终端联合操作', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-opencode-090', '100001', '0', 'rel-app-opencode-090', 'zh-CN', '• 新增多模型供应商接入
• 支持本地会话存储与工具白名单', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-lovable-280', '100001', '0', 'rel-app-lovable-280', 'zh-CN', '• 新增数据库集成与一键部署
• 支持 GitHub 同步与自定义域名', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-replit-320', '100001', '0', 'rel-app-replit-320', 'zh-CN', '• 新增移动端 Agent 会话
• 支持一键部署与自定义域名', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-devin-240', '100001', '0', 'rel-app-devin-240', 'zh-CN', '• 新增多任务并行与 PR 审查
• 支持工单系统双向同步', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-grok-420', '100001', '0', 'rel-app-grok-420', 'zh-CN', '• 新增实时信息检索与出处标注
• 支持语音对话与图像理解', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-ms-copilot-390', '100001', '0', 'rel-app-ms-copilot-390', 'zh-CN', '• 新增 Windows 系统级操作
• 支持 Office 文档改写与会议纪要', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-character-ai-270', '100001', '0', 'rel-app-character-ai-270', 'zh-CN', '• 新增语音通话与多角色群聊
• 支持角色创作与记忆管理', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-lechat-180', '100001', '0', 'rel-app-lechat-180', 'zh-CN', '• 新增代码执行沙箱
• 支持文档问答与联网检索', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-ernie-450', '100001', '0', 'rel-app-ernie-450', 'zh-CN', '• 新增文档与表格智能处理
• 支持插件生态与多端同步', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-sora-200', '100001', '0', 'rel-app-sora-200', 'zh-CN', '• 新增带音轨输出与镜头控制
• 支持 Remix 二次创作', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-veo-310', '100001', '0', 'rel-app-veo-310', 'zh-CN', '• 新增镜头延展与素材一致性
• 支持 4K 输出与批量生成', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-nano-banana-140', '100001', '0', 'rel-app-nano-banana-140', 'zh-CN', '• 新增多轮一致性编辑
• 支持图中文字精准渲染', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-heygen-230', '100001', '0', 'rel-app-heygen-230', 'zh-CN', '• 新增实时翻译与对口型
• 支持数字人批量渲染', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-gamma-190', '100001', '0', 'rel-app-gamma-190', 'zh-CN', '• 新增品牌模板与团队协作
• 支持导出 PPT 与 PDF', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-capcut-1250', '100001', '0', 'rel-app-capcut-1250', 'zh-CN', '• 新增文生视频与 AI 特效
• 支持桌面端多轨剪辑', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-canva-840', '100001', '0', 'rel-app-canva-840', 'zh-CN', '• 新增品牌套件与批量改尺寸
• 支持文生图与文案生成', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-granola-130', '100001', '0', 'rel-app-granola-130', 'zh-CN', '• 新增跨会议上下文串联
• 支持纪要导出与待办同步', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-wisprflow-110', '100001', '0', 'rel-app-wisprflow-110', 'zh-CN', '• 新增中英混说与自定义词表
• 支持全应用快捷唤起', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-meta-ai-250', '100001', '0', 'rel-app-meta-ai-250', 'zh-CN', '• 新增眼镜端实时多模态交互
• 支持跨应用图像生成与角色对话', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-trae-140', '100001', '0', 'rel-app-trae-140', 'zh-CN', '• 新增 Agent 模式全项目生成
• 支持多模型切换与中文项目上下文', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-cline-380', '100001', '0', 'rel-app-cline-380', 'zh-CN', '• 新增计划-执行-审查流程
• 支持多模型与 MCP 工具', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-warp-090', '100001', '0', 'rel-app-warp-090', 'zh-CN', '• 新增 Agent 多步任务执行
• 支持团队 Workflows 共享', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-gemini-cli-100', '100001', '0', 'rel-app-gemini-cli-100', 'zh-CN', '• 新增 MCP 扩展与脚本模式
• 支持大上下文仓库检索', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-openhands-110', '100001', '0', 'rel-app-openhands-110', 'zh-CN', '• 新增多模型后端切换
• 支持容器沙箱与批量任务', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-zed-100', '100001', '0', 'rel-app-zed-100', 'zh-CN', '• 新增内联 AI 对话
• 支持多人协同与远程开发', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-jetbrains-ai-261', '100001', '0', 'rel-app-jetbrains-ai-261', 'zh-CN', '• 新增本地模型支持
• 支持重构与提交信息生成', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-amazon-q-180', '100001', '0', 'rel-app-amazon-q-180', 'zh-CN', '• 新增安全扫描与代码转换
• 支持云资源上下文问答', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-lingma-210', '100001', '0', 'rel-app-lingma-210', 'zh-CN', '• 新增仓库级问答
• 支持单测生成与代码评审', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-codebuddy-150', '100001', '0', 'rel-app-codebuddy-150', 'zh-CN', '• 新增代码评审
• 支持团队规范配置', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-huggingface-420', '100001', '0', 'rel-app-huggingface-420', 'zh-CN', '• 新增推理端点与 Spaces 托管
• 支持模型评测与数据集检索', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-quark-750', '100001', '0', 'rel-app-quark-750', 'zh-CN', '• 新增 AI 搜索与深度问答
• 支持扫描与文档处理', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-poe-310', '100001', '0', 'rel-app-poe-310', 'zh-CN', '• 新增多模型同屏对比
• 支持自建 Bot 与积分计费', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-hunyuan-240', '100001', '0', 'rel-app-hunyuan-240', 'zh-CN', '• 新增视频与 3D 生成
• 支持长文档理解', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-skywork-300', '100001', '0', 'rel-app-skywork-300', 'zh-CN', '• 新增音乐生成
• 支持超长文本与联网搜索', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-freepik-400', '100001', '0', 'rel-app-freepik-400', 'zh-CN', '• 新增视频生成与局部改图
• 支持素材库一键替换', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-firefly-520', '100001', '0', 'rel-app-firefly-520', 'zh-CN', '• 新增生成扩展与视频模型
• 支持商用授权与内容凭证', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-ideogram-300', '100001', '0', 'rel-app-ideogram-300', 'zh-CN', '• 新增中英混排文字渲染
• 支持批量出图与风格参考', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-pika-220', '100001', '0', 'rel-app-pika-220', 'zh-CN', '• 新增局部动效与特效模板
• 支持图生视频批量生成', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-luma-260', '100001', '0', 'rel-app-luma-260', 'zh-CN', '• 新增关键帧与镜头控制
• 支持 3D 场景捕捉', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('note-app-otter-470', '100001', '0', 'rel-app-otter-470', 'zh-CN', '• 新增发言人识别与待办提取
• 支持会议工具自动入会', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO UPDATE SET
    release_notes = EXCLUDED.release_notes,
    updated_at = EXCLUDED.updated_at;
