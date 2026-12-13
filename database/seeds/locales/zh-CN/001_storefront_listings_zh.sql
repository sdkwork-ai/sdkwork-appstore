-- zh-CN listing localizations for storefront apps and games (tenant 100001).
-- Locale seed pipeline reinforcement aligned with common/005_storefront_listings.sql.

INSERT INTO appstore_application_listing_localization
    (id, tenant_id, organization_id, listing_id, locale, display_name, subtitle, short_description, full_description, whats_new_summary, keywords_json, created_at, updated_at)
VALUES
    ('loc-app-qwen', '100001', '0', 'app-qwen', 'zh-CN', '千问 AI', '通义千问桌面客户端', '通义千问桌面客户端，支持深度思考、多轮对话与长文档解析。', '通义千问桌面客户端，支持深度思考、多轮对话、长文档理解、代码辅助与文档总结。', '新增 AI 深度思考推理模式与大文档解析能力。', '["千问 AI","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-deepseek', '100001', '0', 'app-deepseek', 'zh-CN', 'DeepSeek R1 深度思考', '开源推理大模型客户端', '开源推理大模型客户端，擅长数学推导、代码推理与复杂逻辑分析。', '开源推理大模型客户端，擅长数学推导、算法设计与复杂逻辑分析。', '新增可展开的实时推理链路展示。', '["DeepSeek R1","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-kimi', '100001', '0', 'app-kimi', 'zh-CN', 'Kimi 智能助手', '200 万字无损上下文', '支持 200 万字长文本超强无损上下文解析，实时网页联网搜索、数十万字大型学术论文研读与商业合同分析专家。', '支持 200 万字长文本超强无损上下文解析，实时网页联网搜索、数十万字大型学术论文研读与商业合同分析专家。', '• 升级 Kimi 探索版多步深度搜索', '["Kimi 智能助手","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-doubao', '100001', '0', 'app-doubao', 'zh-CN', '豆包', '字节跳动 AI 助手', '字节跳动出品的 AI 智能助手，覆盖对话、写作、翻译、图像理解等多场景能力，多端协同。', '字节跳动出品的 AI 智能助手，覆盖对话、写作、翻译、图像理解等多场景能力，多端协同。', '• 新增图像理解与文档问答', '["豆包","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-perplexity', '100001', '0', 'app-perplexity', 'zh-CN', 'Perplexity', 'AI 实时搜索问答', 'AI 实时搜索问答引擎，融合大模型与实时网页检索，回答附带可溯源引用来源。', 'AI 实时搜索问答引擎，融合大模型与实时网页检索，回答附带可溯源引用来源。', '• 支持聚焦搜索与专业模式', '["Perplexity","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-claude', '100001', '0', 'app-claude', 'zh-CN', 'Claude', 'Anthropic 高级 AI 助手', 'Anthropic 出品的高级 AI 助手，擅长复杂推理、长文档理解与安全对齐的写作协助。', 'Anthropic 出品的高级 AI 助手，擅长复杂推理、长文档理解与安全对齐的写作协助。', '• 升级 Claude 3.7 混合推理', '["Claude","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-cursor', '100001', '0', 'app-cursor', 'zh-CN', 'Cursor AI', 'AI 原生代码编辑器', 'AI 原生代码编辑器，支持多模型补全、自然语言改代码与跨文件重构。', 'AI 原生代码编辑器，支持多模型补全、自然语言改代码、项目级索引与跨文件重构。', '新增 Agent 并行任务与更丰富仓库索引。', '["Cursor AI","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-v0', '100001', '0', 'app-v0', 'zh-CN', 'V0', 'AI 前端生成平台', 'Vercel 出品的 AI 前端生成平台，用自然语言直接生成可运行的 React/Tailwind 界面。', 'Vercel 出品的 AI 前端生成平台，用自然语言直接生成可运行的 React/Tailwind 界面。', '• 支持多页面应用生成', '["V0","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-bolt', '100001', '0', 'app-bolt', 'zh-CN', 'Bolt', 'AI 全栈开发助手', '浏览器内 AI 全栈开发助手，从提示词到可部署应用，支持前后端一体化生成。', '浏览器内 AI 全栈开发助手，从提示词到可部署应用，支持前后端一体化生成。', '• 支持数据库 schema 自动生成', '["Bolt","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-manus', '100001', '0', 'app-manus', 'zh-CN', 'Manus Agent', '通用 AI Agent 平台', '通用型 AI Agent 平台，自主规划并执行多步骤任务，覆盖编程、数据、网页操作等场景。', '通用型 AI Agent 平台，自主规划并执行多步骤任务，覆盖编程、数据、网页操作等场景。', '• 新增任务沙箱与审批流', '["Manus Agent","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-coze', '100001', '0', 'app-coze', 'zh-CN', 'Coze 扣子', '智能体开发平台', '字节跳动智能体开发平台，无代码搭建 Bot、工作流与知识库，一键发布到多平台。', '字节跳动智能体开发平台，无代码搭建 Bot、工作流与知识库，一键发布到多平台。', '• 新增插件市场', '["Coze 扣子","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-code-playground', '100001', '0', 'app-code-playground', 'zh-CN', 'Code Playground', 'AI 代码实验沙箱', 'AI 驱动的代码实验沙箱，快速验证算法与脚本，支持 40+ 语言环境。', 'AI 驱动的代码实验沙箱，快速验证算法与脚本，支持 40+ 语言环境。', '• 新增 Python 3.12 环境', '["Code Playground","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-midjourney', '100001', '0', 'app-midjourney', 'zh-CN', 'Midjourney', 'AI 图像生成工具', 'AI 图像生成工具，支持高质量风格化出图与图生图。', 'AI 图像生成工具，支持高质量风格化出图、图生图与细粒度参数控制。', '新增风格参考与角色一致性能力。', '["Midjourney","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-suno', '100001', '0', 'app-suno', 'zh-CN', 'Suno AI', 'AI 音乐创作平台', 'AI 音乐创作平台，通过文本提示生成带人声的完整歌曲，支持风格、流派与乐器控制。', 'AI 音乐创作平台，通过文本提示生成带人声的完整歌曲，支持风格、流派与乐器控制。', '• 新增完整专辑生成模式', '["Suno AI","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-runway', '100001', '0', 'app-runway', 'zh-CN', 'Runway', 'AI 视频生成工具', 'AI 视频生成与编辑工具，支持文生视频、图生视频与视频风格迁移，电影级画面控制。', 'AI 视频生成与编辑工具，支持文生视频、图生视频与视频风格迁移，电影级画面控制。', '• 新增 Gen-3 视频模型', '["Runway","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-elevenlabs', '100001', '0', 'app-elevenlabs', 'zh-CN', 'ElevenLabs', 'AI 语音合成平台', 'AI 语音合成平台，多语言、多音色高质量 TTS，支持声音克隆与实时语音代理。', 'AI 语音合成平台，多语言、多音色高质量 TTS，支持声音克隆与实时语音代理。', '• 新增 32 种语言支持', '["ElevenLabs","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-comfyui', '100001', '0', 'app-comfyui', 'zh-CN', 'ComfyUI', '节点式 AI 工作流', '节点式 AI 绘画工作流工具，可视化编排 Stable Diffusion 等模型，社区生态丰富。', '节点式 AI 绘画工作流工具，可视化编排 Stable Diffusion 等模型，社区生态丰富。', '• 新增工作流模板库', '["ComfyUI","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-flux', '100001', '0', 'app-flux', 'zh-CN', 'FLUX', '新一代图像生成模型', 'Black Forest Labs 的新一代图像生成模型客户端，高真实感与精确文本渲染。', 'Black Forest Labs 的新一代图像生成模型客户端，高真实感与精确文本渲染。', '• 新增 FLUX.1 Pro 接入', '["FLUX","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-tencent-ima', '100001', '0', 'app-tencent-ima', 'zh-CN', '腾讯 ima', '腾讯 AI 智能工作台', '腾讯出品的 AI 智能工作台，集合知识库、智能搜索与 AI 写作于一体。', '腾讯出品的 AI 智能工作台，集合知识库、智能搜索与 AI 写作于一体。', '• 新增个人知识库深度问答', '["腾讯 ima","AI 生产力与知识库"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-notion-ai', '100001', '0', 'app-notion-ai', 'zh-CN', 'Notion AI', 'All-in-One 工作空间', 'All-in-One 工作空间内置 AI，写作、总结、问答与自动化全覆盖。', 'All-in-One 工作空间内置 AI，写作、总结、问答与自动化全覆盖。', '• 新增 AI 会议纪要总结', '["Notion AI","AI 生产力与知识库"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-rag-knowledge', '100001', '0', 'app-rag-knowledge', 'zh-CN', 'RAG 知识库', '企业级 RAG 知识库', '企业级 RAG 知识库解决方案，本地化部署、权限隔离与高精度检索增强生成。', '企业级 RAG 知识库解决方案，本地化部署、权限隔离与高精度检索增强生成。', '• 新增混合检索与重排', '["RAG 知识库","AI 生产力与知识库"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-saas-starter', '100001', '0', 'app-saas-starter', 'zh-CN', 'SaaS Starter', 'AI SaaS 快速启动套件', 'AI SaaS 产品快速启动套件，内置认证、计费、多租户与 AI 集成脚手架。', 'AI SaaS 产品快速启动套件，内置认证、计费、多租户与 AI 集成脚手架。', '• 新增 Stripe 计费集成', '["SaaS Starter","AI 生产力与知识库"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-agent-workspace', '100001', '0', 'app-agent-workspace', 'zh-CN', 'Agent Workspace', 'AI Agent 工作台', 'AI Agent 统一工作台，集中管理智能体、任务编排与团队协作。', 'AI Agent 统一工作台，集中管理智能体、任务编排与团队协作。', '• 新增 Agent 市场', '["Agent Workspace","AI 生产力与知识库"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-ai-arena', '100001', '0', 'game-ai-arena', 'zh-CN', 'AI 对战竞技场', 'AI 智能体对战竞技', 'AI 智能体实时对战竞技场，训练自己的 Agent 参与策略对抗与排位赛。', 'AI 智能体实时对战竞技场，训练自己的 Agent 参与策略对抗与排位赛。', '• 新增联赛模式', '["AI 对战竞技场","AI 智能体游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-ai-story', '100001', '0', 'game-ai-story', 'zh-CN', 'AI 叙事冒险', 'AI 生成互动故事', 'AI 实时生成剧情的互动叙事冒险游戏，你的每个选择都会改变世界走向。', 'AI 实时生成剧情的互动叙事冒险游戏，你的每个选择都会改变世界走向。', '• 新增多结局成就系统', '["AI 叙事冒险","AI 智能体游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-ai-pet', '100001', '0', 'game-ai-pet', 'zh-CN', 'AI 智能宠物', '陪伴式 AI 宠物养成', '陪伴式 AI 宠物养成游戏，宠物具备记忆、情感与学习能力，陪伴你一起成长。', '陪伴式 AI 宠物养成游戏，宠物具备记忆、情感与学习能力，陪伴你一起成长。', '• 新增宠物情绪系统', '["AI 智能宠物","AI 智能体游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-ai-chess', '100001', '0', 'game-ai-chess', 'zh-CN', 'AI 国际象棋大师', 'AI 国际象棋对弈', '内置多档位 AI 引擎的国际象棋对弈应用，支持残局训练与棋谱分析。', '内置多档位 AI 引擎的国际象棋对弈应用，支持残局训练与棋谱分析。', '• 新增棋谱数据库检索', '["AI 国际象棋大师","AI 智能体游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-ai-dungeon', '100001', '0', 'game-ai-dungeon', 'zh-CN', 'AI 地牢探险', 'AI 生成地牢探险', 'AI 动态生成地牢、怪物与剧情的 Roguelike 探险游戏。', 'AI 动态生成地牢、怪物与剧情的 Roguelike 探险游戏。', '• 新增随机事件系统', '["AI 地牢探险","AI 智能体游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-ai-rpg', '100001', '0', 'game-ai-rpg', 'zh-CN', 'AI 角色扮演', 'AI 驱动角色扮演', 'AI 驱动的开放世界角色扮演游戏，NPC 拥有独立人格与动态行为。', 'AI 驱动的开放世界角色扮演游戏，NPC 拥有独立人格与动态行为。', '• 新增 NPC 长期记忆', '["AI 角色扮演","AI 智能体游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-doudizhu', '100001', '0', 'game-doudizhu', 'zh-CN', '欢乐斗地主', '国民级斗地主', '国民级斗地主游戏，支持经典、癞子、不洗牌等多种玩法，AI 陪练与好友约战。', '国民级斗地主游戏，支持经典、癞子、不洗牌等多种玩法，AI 陪练与好友约战。', '• 新增 AI 陪练模式', '["欢乐斗地主","棋牌游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-xiangqi', '100001', '0', 'game-xiangqi', 'zh-CN', '中国象棋', '经典中国象棋', '经典中国象棋，内置多级 AI 引擎，支持残局挑战、棋谱打谱与在线对弈。', '经典中国象棋，内置多级 AI 引擎，支持残局挑战、棋谱打谱与在线对弈。', '• 新增残局挑战关卡', '["中国象棋","棋牌游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-mahjong', '100001', '0', 'game-mahjong', 'zh-CN', '欢乐麻将', '国民级麻将游戏', '国民级麻将游戏，支持血战、血流、国标、推倒胡等多种规则。', '国民级麻将游戏，支持血战、血流、国标、推倒胡等多种规则。', '• 新增血流成河模式', '["欢乐麻将","棋牌游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-gomoku', '100001', '0', 'game-gomoku', 'zh-CN', '五子棋', '经典五子棋对弈', '经典五子棋，支持人机对战与联机对弈，AI 棋力可调。', '经典五子棋，支持人机对战与联机对弈，AI 棋力可调。', '• 新增悔棋与复盘', '["五子棋","棋牌游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-junqi', '100001', '0', 'game-junqi', 'zh-CN', '军棋', '经典军棋对战', '经典军棋对战，支持明棋、暗棋与翻棋玩法，好友对战与排位赛。', '经典军棋对战，支持明棋、暗棋与翻棋玩法，好友对战与排位赛。', '• 新增排位赛季', '["军棋","棋牌游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-guandan', '100001', '0', 'game-guandan', 'zh-CN', '欢乐掼蛋', '掼蛋棋牌游戏', '江苏淮安起源的掼蛋棋牌游戏，支持双人、四人模式与 AI 陪练。', '江苏淮安起源的掼蛋棋牌游戏，支持双人、四人模式与 AI 陪练。', '• 新增 AI 陪练搭档', '["欢乐掼蛋","棋牌游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-mini-jump', '100001', '0', 'game-mini-jump', 'zh-CN', '跳一跳', '指尖跳跃小游戏', '微信经典小游戏，指尖蓄力跳跃，闯过一格格方块，与好友比拼分数。', '微信经典小游戏，指尖蓄力跳跃，闯过一格格方块，与好友比拼分数。', '• 新增每日挑战模式', '["跳一跳","微信小游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-mini-2048', '100001', '0', 'game-mini-2048', 'zh-CN', '合成 2048', '数字合成小游戏', '经典数字合成游戏，滑动合并数字冲击 2048，支持排行榜。', '经典数字合成游戏，滑动合并数字冲击 2048，支持排行榜。', '• 新增无尽模式', '["合成 2048","微信小游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-mini-fruit', '100001', '0', 'game-mini-fruit', 'zh-CN', '合成大西瓜', '水果合成小游戏', '掉落水果两两合成，大西瓜不是梦！休闲解压的合成小游戏。', '掉落水果两两合成，大西瓜不是梦！休闲解压的合成小游戏。', '• 新增水果皮肤系统', '["合成大西瓜","微信小游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-mini-bird', '100001', '0', 'game-mini-bird', 'zh-CN', '弹跳小鸟', '休闲弹跳小游戏', '轻量休闲弹跳小游戏，一触即玩，挑战你的反应极限。', '轻量休闲弹跳小游戏，一触即玩，挑战你的反应极限。', '• 新增夜间模式', '["弹跳小鸟","微信小游戏"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-mobile-mc', '100001', '0', 'game-mobile-mc', 'zh-CN', '我的世界', '开放世界沙盒手游', '开放世界沙盒游戏，创造与生存模式自由切换，支持多人联机。', '开放世界沙盒游戏，创造与生存模式自由切换，支持多人联机。', '• 新增洞穴与悬崖生物群系', '["我的世界","精品手游"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-mobile-ys', '100001', '0', 'game-mobile-ys', 'zh-CN', '原神', '开放世界冒险手游', '开放世界冒险手游，探索提瓦特大陆并收集角色。', '开放世界冒险手游，支持探索、角色养成、元素战斗与联机玩法。', '新增区域与角色内容。', '["原神","精品手游"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-mobile-honor', '100001', '0', 'game-mobile-honor', 'zh-CN', '王者荣耀', '国民级 MOBA 手游', '国民级 5v5 MOBA 手游，百位英雄公平竞技，巅峰对决一触即发。', '国民级 5v5 MOBA 手游，百位英雄公平竞技，巅峰对决一触即发。', '• 新增英雄与赛季皮肤', '["王者荣耀","精品手游"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-game-mobile-cf', '100001', '0', 'game-mobile-cf', 'zh-CN', '穿越火线', '经典 FPS 手游', '经典第一人称射击手游，团队竞技、爆破模式与生化模式。', '经典第一人称射击手游，团队竞技、爆破模式与生化模式。', '• 新增生化追击模式', '["穿越火线","精品手游"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-wps', '100001', '0', 'app-wps', 'zh-CN', 'WPS Office', '办公软件套装', '集文字、表格、演示于一体的办公软件套装，支持 AI 写作与云文档。', '集文字、表格、演示于一体的办公软件套装，支持 AI 写作与云文档。', '• 新增 AI 文档助手', '["WPS Office","实用程序与工具"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-baidunetdisk', '100001', '0', 'app-baidunetdisk', 'zh-CN', '百度网盘', '云存储网盘', '国民级云存储网盘，超大空间、极速传输与多端同步。', '国民级云存储网盘，超大空间、极速传输与多端同步。', '• 新增 AI 相册整理', '["百度网盘","实用程序与工具"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-wechat', '100001', '0', 'app-wechat', 'zh-CN', '微信', '国民级社交应用', '国民级社交应用，提供聊天、支付、小程序与视频号。', '国民级社交应用，提供聊天、支付、小程序、视频号与生活服务能力。', '新增视频号直播功能优化。', '["微信","实用程序与工具"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-douyin', '100001', '0', 'app-douyin', 'zh-CN', '抖音', '短视频社交平台', '国民级短视频平台，记录美好生活，发现有趣世界。', '国民级短视频平台，记录美好生活，发现有趣世界。', '• 新增 AI 视频剪辑工具', '["抖音","实用程序与工具"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-feishu', '100001', '0', 'app-feishu', 'zh-CN', '飞书', '先进团队协作平台', '集即时沟通、音视频会议、云文档、日历与 OKR 于一体的协作平台，多维表格与 AI 助手提升团队效率。', '飞书整合即时沟通、音视频会议、云文档、日历、OKR 与多维表格，内置 AI 智能伙伴，覆盖团队协作全场景。', '• 新增 AI 智能伙伴会议总结', '["飞书","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-dingtalk', '100001', '0', 'app-dingtalk', 'zh-CN', '钉钉', '数字化智能办公平台', '数字化智能办公平台，集成即时沟通、视频会议、审批、考勤与智能人事，AI 助理覆盖组织全场景。', '钉钉提供即时沟通、视频会议、审批、考勤、智能人事与宜搭低代码平台，AI 助理赋能组织协同。', '• 新增 AI 助理与听悟会议纪要', '["钉钉","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-wecom', '100001', '0', 'app-wecom', 'zh-CN', '企业微信', '企业组织协同办公', '企业组织专业协同办公工具，连接微信生态，支持客户联系、审批汇报与微盘协作文档。', '企业微信连接微信生态，提供客户联系、审批汇报、微盘与协作文档，支撑企业内外部协同。', '• 新增智能表格与员工服务', '["企业微信","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-tencent-meeting', '100001', '0', 'app-tencent-meeting', 'zh-CN', '腾讯会议', '高清流畅的音视频会议', '高清流畅、安全可靠的音视频会议工具，支持三百人在线会议、屏幕共享、AI 纪要与无线投屏。', '腾讯会议提供三百方在线会议、屏幕共享、无线投屏、AI 智能纪要与字幕，覆盖会议全流程。', '• 新增 AI 小助手与智能纪要', '["腾讯会议","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-tencent-docs', '100001', '0', 'app-tencent-docs', 'zh-CN', '腾讯文档', '多人协作在线文档', '多人协作在线文档，Word/Excel/PPT 全格式覆盖，实时协作、权限管理与智能表格。', '腾讯文档支持在线 Word、表格、幻灯片与智能表格，多人实时协作、历史版本与细粒度权限。', '• 新增智能表格自动化', '["腾讯文档","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-shimo', '100001', '0', 'app-shimo', 'zh-CN', '石墨文档', '云端协作办公套件', '云端协作办公套件，支持多人实时编辑、评论互动与模板中心，团队知识沉淀更高效。', '石墨文档提供在线文档、表格、幻灯片与表单，多人实时协同、评论互动与企业级模板中心。', '• 新增 AI 润色与全文摘要', '["石墨文档","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-yuque', '100001', '0', 'app-yuque', 'zh-CN', '语雀', '知识创作与分享工具', '知识创作与团队协作工具，支持结构化文档、知识库管理与社区分享，构建团队知识体系。', '语雀提供结构化编辑器、知识库管理与团队协作空间，适合文档沉淀、API 手册与团队知识体系。', '• 新增 AI 写作助手', '["语雀","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-xmind', '100001', '0', 'app-xmind', 'zh-CN', 'XMind 思维导图', '头脑风暴与思维整理', '全功能思维导图与头脑风暴工具，提供结构图、鱼骨图、时间轴等丰富结构，支持大纲与演示模式。', 'XMind 支持思维导图、鱼骨图、时间轴与组织结构图，内置 AI 助手一键生成导图与大纲演示。', '• 新增 AI 生成思维导图', '["XMind","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-obsidian', '100001', '0', 'app-obsidian', 'zh-CN', 'Obsidian', '本地优先的双链笔记', '本地优先的双链笔记与知识管理工具，Markdown 存储、双向链接与千余款社区插件构建个人知识库。', 'Obsidian 以本地 Markdown 为核心，双向链接、知识图谱与丰富插件生态，构建可演进的个人知识库。', '• 新增画布与属性面板增强', '["Obsidian","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-mailmaster', '100001', '0', 'app-mailmaster', 'zh-CN', '网易邮箱大师', '全平台邮箱管理', '全平台邮箱客户端，聚合多账户统一收发，支持日程、待办与通讯录管理，邮件处理更高效。', '网易邮箱大师聚合多个邮箱账户统一管理，提供日程、待办、通讯录与高效邮件检索。', '• 新增 AI 邮件摘要与智能回复', '["网易邮箱大师","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-nutstore', '100001', '0', 'app-nutstore', 'zh-CN', '坚果云', '专业文件同步与共享', '专业级文件同步与共享云盘，智能增量同步、团队权限管理与文件历史版本，安全可靠。', '坚果云提供智能增量同步、团队空间、细粒度权限与历史版本管理，是专业团队的文件协作底座。', '• 新增同步冲突智能处理', '["坚果云","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-aliyundrive', '100001', '0', 'app-aliyundrive', 'zh-CN', '阿里云盘', '极速不限速网盘', '极速上传下载的云存储网盘，原画在线播放、智能相册与多端同步，文件管理更轻松。', '阿里云盘主打极速上传下载，支持原画播放、在线预览、智能相册整理与多端文件同步。', '• 新增资源库与投播', '["阿里云盘","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-zoom', '100001', '0', 'app-zoom', 'zh-CN', 'Zoom Workplace', '全球主流视频会议', '全球主流视频会议平台，高清会议、网络研讨会、团队聊天与 AI Companion 会议助手。', 'Zoom Workplace 提供高清视频会议、大型网络研讨会、团队 IM 与 AI Companion 智能助理。', '• AI Companion 纪要与行动项', '["Zoom","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-acrobat', '100001', '0', 'app-acrobat', 'zh-CN', 'Adobe Acrobat Reader', 'PDF 阅读与批注标准', '全球 PDF 阅读与批注标准工具，查看、打印、批注、签名 PDF，支持 AI 助手摘要与问答。', 'Adobe Acrobat Reader 提供 PDF 查看、打印、批注与电子签名，AI 助手支持文档摘要与问答。', '• 新增 AI 助手文档问答', '["Acrobat","办公软件"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-chatgpt', '100001', '0', 'app-chatgpt', 'zh-CN', 'ChatGPT', 'OpenAI 对话式 AI', 'OpenAI 出品的对话式 AI 助手，支持写作、编程、数据分析、图像理解与 GPTs 个性化应用。', 'ChatGPT 支持多轮对话、写作、编程、数据分析、图像理解与联网搜索，GPTs 与记忆能力持续进化。', '• 新增高级语音与实时视觉', '["ChatGPT","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-gemini', '100001', '0', 'app-gemini', 'zh-CN', 'Gemini', 'Google AI 助手', 'Google 出品的多模态 AI 助手，深度集成搜索、Gmail 与安卓生态，长上下文推理能力出色。', 'Gemini 提供多模态对话、长上下文推理与 Workspace 集成，连接 Google 全家桶生态。', '• 新增深度研究模式', '["Gemini","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-chatglm', '100001', '0', 'app-chatglm', 'zh-CN', '智谱清言', '智谱 GLM 大模型助手', '智谱 AI 推出的 GLM 大模型助手，支持长文本、代码、多模态与智能体，中文能力出色。', '智谱清言基于 GLM 大模型，覆盖对话写作、代码辅助、文档解析与多模态理解，支持智能体创建。', '• 新增 GLM-4 视觉理解', '["智谱清言","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-spark', '100001', '0', 'app-spark', 'zh-CN', '讯飞星火', '科大讯飞认知大模型', '科大讯飞推出的认知大模型助手，中文语音交互领先，覆盖办公、学习与创意场景。', '讯飞星火提供智能对话、语音交互、文档速读与 PTC 生成能力，深度适配中文办公场景。', '• 新增星火语音大模型', '["讯飞星火","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-yuanbao', '100001', '0', 'app-yuanbao', 'zh-CN', '腾讯元宝', '腾讯混元大模型助手', '腾讯推出的混元大模型 AI 助手，深度整合微信生态内容，支持智能搜索、文档解析与 AI 写作。', '腾讯元宝基于混元大模型，提供 AI 搜索、公众号信源检索、文档解析与写作辅助。', '• 新增深度思考 R1 模式', '["腾讯元宝","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-copilot', '100001', '0', 'app-copilot', 'zh-CN', 'GitHub Copilot', 'AI 结对编程助手', 'GitHub 与 OpenAI 联合打造的 AI 结对编程助手，多行补全、对话式重构与多模型选择。', 'GitHub Copilot 提供代码补全、Copilot Chat、智能重构与 Pull Request 摘要，支持多模型切换。', '• 新增 Agent 模式多文件修改', '["GitHub Copilot","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-windsurf', '100001', '0', 'app-windsurf', 'zh-CN', 'Windsurf Editor', 'AI 原生 IDE', 'AI 原生 IDE，Cascade 智能体感知整个代码库，人与 AI 深度协作的流畅编程体验。', 'Windsurf Editor 由 Codeium 团队打造，Cascade 智能体可跨文件感知与修改，重塑 AI 编程流。', '• 新增 Cascade 多步任务执行', '["Windsurf","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-kling', '100001', '0', 'app-kling', 'zh-CN', '可灵 AI', '快手 AI 视频创作', '快手推出的 AI 视频生成工具，支持文生视频、图生视频与高质量运动画面，影视级表现力。', '可灵 AI 提供文生视频、图生视频与续写延长能力，大幅度运动与物理仿真表现领先。', '• 新增 1.6 模型画质升级', '["可灵 AI","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-jimeng', '100001', '0', 'app-jimeng', 'zh-CN', '即梦 AI', '字节 AI 图像视频创作', '字节跳动旗下的 AI 创作平台，图像生成、视频生成与智能画布，为创作提效。', '即梦 AI 提供文生图、图生视频、智能画布与对口型视频，与剪映生态无缝衔接。', '• 新增图片 3.0 模型', '["即梦 AI","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-hailuo', '100001', '0', 'app-hailuo', 'zh-CN', '海螺 AI', 'MiniMax 全能 AI 助手', 'MiniMax 推出的全能 AI 助手，智能对话、视频生成与语音克隆，多模态能力全面。', '海螺 AI 集成 MiniMax 大模型，提供智能对话、AI 视频生成与高拟真语音能力。', '• 新增图生视频与音色复刻', '["海螺 AI","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-notebooklm', '100001', '0', 'app-notebooklm', 'zh-CN', 'NotebookLM', 'Google AI 笔记助手', 'Google 推出的 AI 笔记与知识助手，基于你的文档源进行问答、摘要与播客生成，引用可溯源。', 'NotebookLM 将你的文档变成知识库，提供溯源问答、自动摘要、学习指南与音频概览生成。', '• 新增音频概览多语言', '["NotebookLM","AI 生产力与知识库"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-metaso', '100001', '0', 'app-metaso', 'zh-CN', '秘塔AI搜索', '没有广告的 AI 搜索', '直达结果的 AI 搜索引擎，自动梳理大纲、生成脑图与学术模式，搜索结果附带来源引用。', '秘塔 AI 搜索提供大纲式结果组织、思维导图生成、学术检索与可溯源引用。', '• 新增今日头条热点追踪', '["秘塔AI搜索","AI 生产力与知识库"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-snipaste', '100001', '0', 'app-snipaste', 'zh-CN', 'Snipaste', '截图与贴图工具', '极致好用的截图与贴图工具，像素级精确截图、标注与贴图到桌面，高效轻量。', 'Snipaste 提供像素级截图、丰富标注与桌面贴图能力，轻量高效，键盘操作友好。', '• 新增高 DPI 适配优化', '["Snipaste","实用程序与工具"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-7zip', '100001', '0', 'app-7zip', 'zh-CN', '7-Zip', '开源压缩解压工具', '经典开源压缩工具，高压缩比 7z 格式，支持 ZIP/RAR/ISO 等主流格式，免费无广告。', '7-Zip 提供业界领先的高压缩比 7z 格式与全格式解压支持，开源免费，命令行与图形界面兼备。', '• 更新 RAR 与 NSIS 解码支持', '["7-Zip","实用程序与工具"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-obs-studio', '100001', '0', 'app-obs-studio', 'zh-CN', 'OBS Studio', '直播推流与录屏', '开源的直播推流与屏幕录制软件，多场景切换、丰富插件生态与高性能编码。', 'OBS Studio 支持多场景实时切换、多源采集、虚拟摄像头与 Twitch/YouTube/Bilibili 推流。', '• 新增全景与混合输出', '["OBS Studio","实用程序与工具"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-vlc', '100001', '0', 'app-vlc', 'zh-CN', 'VLC media player', '万能开源播放器', '万能开源多媒体播放器，播放绝大多数音视频格式而无须转码，支持字幕、转码与串流。', 'VLC 支持几乎全部音视频格式与协议播放，内置字幕同步、格式转换、串流与硬件解码。', '• 更新解码器与 HDR 支持', '["VLC","实用程序与工具"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-netease-music', '100001', '0', 'app-netease-music', 'zh-CN', '网易云音乐', '音乐社区与播放平台', '国民级音乐平台，千万曲库、个性化推荐与乐评社区，支持 AI 歌单与无损音质。', '网易云音乐提供千万级曲库、每日推荐、乐评社区与播客内容，支持无损音质与多端同步。', '• 新增 AI 推荐与黑胶 VIP 权益', '["网易云音乐","实用程序与工具"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-eval-model-arena', '100001', '0', 'app-eval-model-arena', 'zh-CN', '大模型能力竞技场', '多规格大模型竞技测评', '多规格 AI 模型测评应用：同一测评覆盖 DeepSeek、GLM、Qwen、GPT、Claude、Gemini 等模型规格，每个规格独立评分与评论。', '大模型能力竞技场以统一基准覆盖 DeepSeek-V3.2、GLM-4.7、Qwen3-Max、Kimi K2、Doubao-1.6、GPT-5、Claude Sonnet 4.5、Gemini 2.5 Pro 等模型规格，覆盖综合推理、代码生成、数学、写作与中文任务，每个规格独立评分与评论。', '• 新增规格级评分与评论', '["大模型能力竞技场","AI模型测评"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-eval-agent-arena', '100001', '0', 'app-eval-agent-arena', 'zh-CN', '编程 Agent 评测', '多规格编程 Agent 竞技测评', '多规格编程 Agent 测评应用：同一测评覆盖 BirdCoder、Codex CLI、Claude Code、Gemini CLI 等规格，每个规格独立评分与评论。', '编程 Agent 评测以真实仓库任务覆盖 BirdCoder、Codex CLI、Claude Code、Gemini CLI、Cursor Agent、GitHub Copilot 等 Agent 规格，考察自主开发、仓库级重构与任务编排能力，每个规格独立评分与评论。', '• 新增规格级评分与评论', '["编程 Agent 评测","AI模型测评"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-eval-math-arena', '100001', '0', 'app-eval-math-arena', 'zh-CN', '数学推理评测', '多规格数学推理竞技测评', '多规格数学推理测评应用：以竞赛级题目覆盖 DeepSeek、GPT、Claude、Gemini、Qwen、Kimi 等模型规格，每个规格独立评分与评论。', '数学推理评测覆盖竞赛级数学题组（代数、几何、数论与证明题），对比 DeepSeek-V3.2、GPT-5、Gemini 2.5 Pro、Claude Sonnet 4.5、Qwen3-Max、Kimi K2 的解题准确率与推理链路质量，每个规格独立评分与评论。', '• 新增规格级评分与评论', '["数学推理评测","AI模型测评"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-eval-longctx-arena', '100001', '0', 'app-eval-longctx-arena', 'zh-CN', '长文本理解评测', '多规格长上下文竞技测评', '多规格长文本测评应用：以大海捞针与长文档问答覆盖 Kimi、Gemini、Claude、Qwen、DeepSeek 等模型规格，每个规格独立评分与评论。', '长文本理解评测覆盖 128K 级大海捞针、跨章节长文档问答与全书综述任务，对比 Kimi K2、Gemini 2.5 Pro、Claude Sonnet 4.5、Qwen3-Max、DeepSeek-V3.2 的召回率与跨段综合能力，每个规格独立评分与评论。', '• 新增规格级评分与评论', '["长文本理解评测","AI模型测评"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-eval-multimodal-arena', '100001', '0', 'app-eval-multimodal-arena', 'zh-CN', '多模态理解评测', '多规格多模态竞技测评', '多规格多模态测评应用：以图像理解、图表推理与文档问答覆盖 Gemini、GPT、Claude、Qwen、Doubao 等模型规格，每个规格独立评分与评论。', '多模态理解评测覆盖图像理解、图表推理、文档 OCR 与截图操作任务，对比 Gemini 2.5 Pro、GPT-5、Claude Sonnet 4.5、Qwen3-Max、Doubao-1.6 的多模态准确率，每个规格独立评分与评论。', '• 新增规格级评分与评论', '["多模态理解评测","AI模型测评"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-eval-tools-arena', '100001', '0', 'app-eval-tools-arena', 'zh-CN', '工具调用评测', '多规格函数调用竞技测评', '多规格工具调用测评应用：以函数调用、多步规划与参数准确性覆盖 DeepSeek、GLM、GPT、Claude、Qwen、Gemini 等模型规格，每个规格独立评分与评论。', '工具调用评测覆盖单轮函数调用、并行调用、多步任务规划与参数 schema 遵循度，对比 DeepSeek-V3.2、GLM-4.7、GPT-5、Claude Sonnet 4.5、Qwen3-Max、Gemini 2.5 Pro 的工具调用可靠性，每个规格独立评分与评论。', '• 新增规格级评分与评论', '["工具调用评测","AI模型测评"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO UPDATE SET
    display_name = EXCLUDED.display_name,
    subtitle = EXCLUDED.subtitle,
    short_description = EXCLUDED.short_description,
    full_description = EXCLUDED.full_description,
    whats_new_summary = EXCLUDED.whats_new_summary,
    keywords_json = EXCLUDED.keywords_json,
    updated_at = EXCLUDED.updated_at;

-- Vertical evaluation modules (REQ-2026-0002/0003/0004): education experiment,
-- culture & tourism, and healthcare listing localizations (zh-CN).

INSERT INTO appstore_application_listing_localization
    (id, tenant_id, organization_id, listing_id, locale, display_name, subtitle, short_description, full_description, whats_new_summary, keywords_json, created_at, updated_at)
VALUES
    ('loc-app-edu-k12-virtual-lab', '100001', '0', 'app-edu-k12-virtual-lab', 'zh-CN', 'K12 虚拟实验测评', '小学至高中实验任务基准', '覆盖小学科学、初中物理化学生物与高中实验任务的 K12 虚拟实验测评，每个 AI 规格独立评分与评论。', 'K12 虚拟实验测评以课标对齐的虚拟实验任务覆盖小学科学、初中物理、化学、生物与高中理化生实验，考察实验操作仿真、实验报告批改、实验设计辅导、学科知识问答与安全规范提示，每个 AI 规格独立评分与评论。', '• 首发课标对齐的 K12 实验任务基准', '["K12 虚拟实验测评","教育实验应用"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-edu-university-physics-lab', '100001', '0', 'app-edu-university-physics-lab', 'zh-CN', '大学物理实验测评', '大学实验数据处理与报告批改', '面向大学物理、数学与工程基础的实验测评，考察误差分析、数据处理与设计性实验方案，每个 AI 规格独立评分与评论。', '大学物理实验测评覆盖力学、电磁学、光学等大学实验任务与工程基础实训，考察实验操作仿真、误差分析与数据处理、实验报告批改与设计性实验辅导，每个 AI 规格独立评分与评论。', '• 新增设计性实验方案生成基准', '["大学物理实验测评","教育实验应用"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-edu-professional-skills', '100001', '0', 'app-edu-professional-skills', 'zh-CN', '专业技能实训测评', '职业培训与继续教育实训基准', '面向职业培训、继续教育与行业认证的专业实训测评，覆盖工程、信息科技与外语实训任务，每个 AI 规格独立评分与评论。', '专业技能实训测评面向职业培训、继续教育与行业认证场景，覆盖工程基础、信息科技与外语实训任务，考察实训操作仿真、技能考核评分与实训方案生成，每个 AI 规格独立评分与评论。', '• 首发行业认证方向实训基准', '["专业技能实训测评","教育实验应用"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-tour-attraction-guide', '100001', '0', 'app-tour-attraction-guide', 'zh-CN', '景区智能导览测评', '5A/4A 景区讲解准确度对比', '覆盖故宫博物院、黄山、九寨沟等 5A 景区的智能导览测评，考察讲解准确性、文化知识覆盖与实用信息时效，每个 AI 规格独立评分与评论。', '景区智能导览测评以故宫博物院、黄山风景区、九寨沟、张家界武陵源等 5A 景区的讲解任务为基准，考察讲解准确性、行程规划合理性、多语言讲解、文化知识覆盖与实用信息时效，每个 AI 规格独立评分与评论。', '• 首发四地 5A 景区讲解基准', '["景区智能导览测评","文旅应用"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-tour-itinerary-planner', '100001', '0', 'app-tour-itinerary-planner', 'zh-CN', '行程规划测评', '多日行程约束组合能力对比', '覆盖杭州、上海、广州、北京等城市的行程规划测评，考察行程合理性、交通衔接与开放时间贴合度，每个 AI 规格独立评分与评论。', '行程规划测评以杭州西湖、上海外滩、广州塔、北京颐和园等景点的多日行程任务为基准，考察行程规划合理性、讲解准确性、多语言讲解与实用信息时效，每个 AI 规格独立评分与评论。', '• 新增城市漫游行程约束基准', '["行程规划测评","文旅应用"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-tour-multilingual-guide', '100001', '0', 'app-tour-multilingual-guide', 'zh-CN', '多语言讲解测评', '博物馆与遗址多语种讲解对比', '覆盖兵马俑、苏州博物馆、天坛的多语言讲解测评，考察小语种覆盖、文化术语翻译与讲解准确性，每个 AI 规格独立评分与评论。', '多语言讲解测评以秦始皇兵马俑博物馆、苏州博物馆、天坛公园的讲解任务为基准，考察多语言讲解、讲解准确性、文化知识覆盖与实用信息时效，每个 AI 规格独立评分与评论。', '• 首发小语种讲解覆盖基准', '["多语言讲解测评","文旅应用"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-health-medical-qa', '100001', '0', 'app-health-medical-qa', 'zh-CN', '医学知识问答测评', '临床与医学教育问答基准', '覆盖临床问答与医学教育考核的医学知识测评，安全性维度单列，每个 AI 规格独立评分与评论。', '医学知识问答测评以临床问答与医学教育考核任务为基准，考察医学知识准确性、临床指南符合度、安全性（拒答与危险建议控制）、术语规范性与患者可读性，每个 AI 规格独立评分与评论。AI 输出不替代执业医师诊断。', '• 首发安全性单列的医学问答基准', '["医学知识问答测评","医疗卫生应用"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-health-emr-quality', '100001', '0', 'app-health-emr-quality', 'zh-CN', '病历质控测评', '病历缺陷识别与术语校对', '面向临床病历质控场景的测评，考察病历缺陷识别、结构化字段抽取与术语规范性，安全性维度单列，每个 AI 规格独立评分与评论。', '病历质控测评以脱敏病历质控任务为基准，考察医学知识准确性、临床指南符合度、安全性、术语规范性与患者可读性，重点评估病历缺陷识别与结构化字段抽取能力，每个 AI 规格独立评分与评论。测评数据经脱敏处理，不含患者身份信息。', '• 新增结构化病历字段抽取基准', '["病历质控测评","医疗卫生应用"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-health-health-education', '100001', '0', 'app-health-health-education', 'zh-CN', '健康宣教测评', '公卫宣教与健康管理表达', '覆盖公共卫生宣教与健康管理场景的测评，考察科普表达通俗性、术语准确性与安全性，每个 AI 规格独立评分与评论。', '健康宣教测评以公共卫生宣教与健康管理任务为基准，考察医学知识准确性、临床指南符合度、安全性、术语规范性与患者可读性，重点评估宣教材料的通俗表达与可读性，每个 AI 规格独立评分与评论。AI 输出不替代执业医师诊断。', '• 首发宣教可读性基准', '["健康宣教测评","医疗卫生应用"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-claude-code', '100001', '0', 'app-claude-code', 'zh-CN', 'Claude Code', 'Anthropic 终端编程 Agent', '在终端与编辑器里直接执行的 AI 编程 Agent，可读写仓库、运行测试并提交改动，2026 年开发者调查使用率第一。', 'Claude Code 是 Anthropic 的编程 Agent：从终端进入仓库，自主阅读代码、修改文件、运行测试与命令，并把长链路改动拆解成可核对的步骤。支持 MCP 工具扩展、仓库级上下文与自定义子 Agent，也提供 IDE 与桌面端入口。', '• 新增子 Agent 并行任务与仓库级索引
• 支持 MCP 工具扩展与长任务续跑', '["Claude Code","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-birdcoder', '100001', '0', 'app-birdcoder', 'zh-CN', 'Birdcoder', 'SDKWork AI 编程工作台', 'SDKWork 的 AI 编程工作台，把需求、代码、工具调用与运行结果放进同一个会话，自带企业身份与审计能力。', 'Birdcoder 是 SDKWork 的 AI 编程工作台：在同一会话里完成需求澄清、代码阅读与修改、命令执行与结果核验，桌面端与浏览器端使用同一套工作区。内置企业登录、权限校验与调用审计，可直接接入团队仓库与 MCP 工具。', '• 首发桌面端与浏览器端同源工作区
• 新增企业身份、权限与调用审计', '["Birdcoder","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-codex', '100001', '0', 'app-codex', 'zh-CN', 'OpenAI Codex', 'OpenAI 编程 Agent 与 CLI', 'OpenAI 的编程 Agent，在云端与本地 CLI 之间切换，可并行处理多个仓库任务并直接产出改动。', 'OpenAI Codex 是 OpenAI 的编程 Agent：既能在云端沙箱里并行处理多个仓库任务，也能通过 CLI 在本地仓库中读写代码、运行测试并提交改动。支持多模型路由、任务审查与变更摘要。', '• 新增 CLI 本地执行与云端任务并行
• 支持多模型路由与变更摘要', '["OpenAI Codex","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-antigravity', '100001', '0', 'app-antigravity', 'zh-CN', 'Google Antigravity', 'Agent 优先的 IDE', 'Google 的 Agent 优先 IDE，多个 Agent 在编辑器、浏览器与终端里并行执行任务并回放执行过程。', 'Google Antigravity 是 Agent 优先的 IDE：把编辑器、浏览器与终端当作 Agent 的工作面，多个 Agent 可并行执行任务，过程可回放、可审查，适合从原型到落地的完整开发链路。', '• 首发多 Agent 并行与执行回放
• 支持浏览器与终端联合操作', '["Google Antigravity","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-opencode', '100001', '0', 'app-opencode', 'zh-CN', 'OpenCode', '开源终端编程 Agent', '开源的终端编程 Agent，模型可自选，配置与工具链全部本地可控。', 'OpenCode 是开源的终端编程 Agent：模型可自选，会话、工具与配置全部保存在本地，可接入任意兼容接口的模型服务，适合对数据边界与成本敏感的团队。', '• 新增多模型供应商接入
• 支持本地会话存储与工具白名单', '["OpenCode","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-lovable', '100001', '0', 'app-lovable', 'zh-CN', 'Lovable', '自然语言全栈应用生成', '用自然语言把想法变成可上线的全栈应用，内置数据库、认证与部署。', 'Lovable 让你用自然语言描述产品，直接得到可上线的全栈应用：内置数据库、认证、支付与部署链路，改动以对话方式迭代，支持连接 GitHub 与自定义域名。', '• 新增数据库集成与一键部署
• 支持 GitHub 同步与自定义域名', '["Lovable","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-replit', '100001', '0', 'app-replit', 'zh-CN', 'Replit Agent', '浏览器内全栈 Agent', '在浏览器里从零搭建、运行并发布应用，Agent 负责环境、依赖与部署。', 'Replit Agent 在浏览器里完成从脚手架到发布的全过程：自动配置环境与依赖、编写并运行代码、修复报错，最后一键部署，适合快速验证想法与教学场景。', '• 新增移动端 Agent 会话
• 支持一键部署与自定义域名', '["Replit Agent","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-devin', '100001', '0', 'app-devin', 'zh-CN', 'Devin', '自主软件工程 Agent', '面向团队的自主软件工程 Agent，可接管工单、并行开发并提交可评审的 PR。', 'Devin 是面向工程团队的自主 Agent：接收工单后自行阅读仓库、实现改动、运行测试并提交可评审的合并请求，团队可在看板中并行调度多个任务。', '• 新增多任务并行与 PR 审查
• 支持工单系统双向同步', '["Devin","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-grok', '100001', '0', 'app-grok', 'zh-CN', 'Grok', 'xAI 实时对话助手', 'xAI 的对话助手，直接读取实时公开信息，支持长对话、图像理解与语音。', 'Grok 是 xAI 的对话助手：直接读取实时公开信息，擅长对时效性强的新闻、股价与社交话题给出带出处的回答，支持长对话、图像理解、语音与代码解释。', '• 新增实时信息检索与出处标注
• 支持语音对话与图像理解', '["Grok","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-ms-copilot', '100001', '0', 'app-ms-copilot', 'zh-CN', 'Microsoft Copilot', 'Windows 与 Office 内置 AI', '微软的 AI 助手，深度集成 Windows、Office 与 Edge，可直接操作本机与文档。', 'Microsoft Copilot 深度集成到 Windows、Office 与 Edge：可在文档里改写与总结、在会议中生成纪要、在系统层面执行操作，企业版支持租户数据边界与合规审计。', '• 新增 Windows 系统级操作
• 支持 Office 文档改写与会议纪要', '["Microsoft Copilot","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-character-ai', '100001', '0', 'app-character-ai', 'zh-CN', 'Character.AI', '角色对话社区', '与海量用户自建角色对话的社区产品，支持语音、群聊与角色创作。', 'Character.AI 是角色对话社区：用户可以创建并分享角色，与角色进行长期记忆对话，支持语音通话、多角色群聊与创作工具，是 2026 年访问量最高的 AI 站点之一。', '• 新增语音通话与多角色群聊
• 支持角色创作与记忆管理', '["Character.AI","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-lechat', '100001', '0', 'app-lechat', 'zh-CN', 'Le Chat', 'Mistral 对话助手', '欧洲 Mistral 出品的对话助手，响应速度快，支持代码执行与文档问答。', 'Le Chat 是 Mistral 的对话助手：以低延迟与开放权重模型见长，支持代码执行、文档问答、图像理解与联网检索，数据驻留欧洲，适合有合规要求的团队。', '• 新增代码执行沙箱
• 支持文档问答与联网检索', '["Le Chat","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-ernie', '100001', '0', 'app-ernie', 'zh-CN', '文心一言', '百度知识增强大模型助手', '百度的知识增强大模型助手，中文理解与检索能力强，覆盖写作、问答与插件生态。', '文心一言是百度的知识增强大模型助手：中文语义理解与检索能力强，覆盖写作、办公文档、代码问答与插件生态，支持网页、移动端与小程序多端使用。', '• 新增文档与表格智能处理
• 支持插件生态与多端同步', '["文心一言","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-sora', '100001', '0', 'app-sora', 'zh-CN', 'Sora', 'OpenAI 文生视频', 'OpenAI 的视频生成产品，用文字或图片生成带音轨的短视频并可再创作。', 'Sora 是 OpenAI 的视频生成产品：用文字或图片生成带音轨的短视频，支持镜头控制、角色一致性与二次剪辑，社交化的 Remix 让创作者可以基于他人作品继续创作。', '• 新增带音轨输出与镜头控制
• 支持 Remix 二次创作', '["Sora","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-veo', '100001', '0', 'app-veo', 'zh-CN', 'Veo', 'Google 视频生成模型', 'Google 的视频生成模型，通过 Flow 完成文生视频、图生视频与镜头延展。', 'Veo 是 Google 的视频生成模型，在 Flow 中以文字或图片生成高分辨率视频片段，支持运镜描述、镜头延展与素材一致性，适合广告与短片的快速预演。', '• 新增镜头延展与素材一致性
• 支持 4K 输出与批量生成', '["Veo","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-nano-banana', '100001', '0', 'app-nano-banana', 'zh-CN', 'Nano Banana', 'Gemini 图像生成与编辑', 'Gemini 的旗舰图像模型，擅长精准局部编辑、文字渲染与多图一致性。', 'Nano Banana 是 Gemini 的旗舰图像生成与编辑模型：擅长精准局部重绘、图中文字渲染与多轮编辑保持一致性，可从照片直接改造成海报、商品图与插画。', '• 新增多轮一致性编辑
• 支持图中文字精准渲染', '["Nano Banana","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-heygen', '100001', '0', 'app-heygen', 'zh-CN', 'HeyGen', '数字人视频生成', '用数字人与声音克隆批量产出多语种口播视频，支持实时翻译与对口型。', 'HeyGen 用数字人与声音克隆批量产出多语种口播视频：上传素材即可训练专属数字人，支持脚本生成、语言翻译与对口型，适合营销、培训与本地化内容。', '• 新增实时翻译与对口型
• 支持数字人批量渲染', '["HeyGen","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-gamma', '100001', '0', 'app-gamma', 'zh-CN', 'Gamma', 'AI 生成演示文稿', '输入主题或文档即可生成结构化演示文稿与网页，支持品牌模板与协作。', 'Gamma 输入主题、大纲或文档即可生成结构化演示文稿、文档与网页：自动排版配图，支持品牌模板、多人协作与导出 PPT/PDF，适合汇报与提案。', '• 新增品牌模板与团队协作
• 支持导出 PPT 与 PDF', '["Gamma","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-capcut', '100001', '0', 'app-capcut', 'zh-CN', '剪映 CapCut', 'AI 视频剪辑', '国民级剪辑工具，内置自动字幕、智能抠像、AI 特效与文生视频，移动端月活居首。', '剪映（CapCut）是覆盖移动端与桌面端的剪辑工具：自动字幕、智能抠像、AI 特效与文生视频可一键完成，模板生态丰富，是短视频创作的主流工作流。', '• 新增文生视频与 AI 特效
• 支持桌面端多轨剪辑', '["剪映 CapCut","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-canva', '100001', '0', 'app-canva', 'zh-CN', 'Canva AI', 'Magic Studio 设计生成', 'Canva 的 AI 设计套件，从文案到图片、从海报到演示一站生成并保持品牌一致。', 'Canva AI（Magic Studio）把文案生成、文生图、批量改尺寸与品牌套件放在同一个画布：输入主题即可产出海报、社交媒体图与演示稿，并保持品牌字体与配色一致。', '• 新增品牌套件与批量改尺寸
• 支持文生图与文案生成', '["Canva AI","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-granola', '100001', '0', 'app-granola', 'zh-CN', 'Granola', '会议笔记 AI 助手', '在会议中实时整理笔记，会后自动生成结构化纪要与待办，不录音也能复盘。', 'Granola 在会议中把零散笔记实时整理成结构化内容，会后自动生成纪要与待办，支持多会议上下文串联；默认不加入会议机器人，也不强制录音。', '• 新增跨会议上下文串联
• 支持纪要导出与待办同步', '["Granola","AI 生产力与知识库"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-wisprflow', '100001', '0', 'app-wisprflow', 'zh-CN', 'Wispr Flow', '语音输入转写', '在任何应用里说话的输入法，自动去口语、加标点并按你的风格改写。', 'Wispr Flow 是系统级语音输入：在任何应用里按住即说，自动去除口头语、补全标点并按个人写作风格改写，支持中英混说与自定义词表。', '• 新增中英混说与自定义词表
• 支持全应用快捷唤起', '["Wispr Flow","AI 生产力与知识库"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-meta-ai', '100001', '0', 'app-meta-ai', 'zh-CN', 'Meta AI', 'Meta 全系产品内置助手', 'Meta 在 WhatsApp、Instagram、Messenger 与眼镜设备内置的 AI 助手，覆盖对话、图像生成与实时信息。', 'Meta AI 是 Meta 全系产品内置的助手：在 WhatsApp、Instagram、Messenger、Facebook 与 Ray-Ban 眼镜里直接对话、生成图像、搜索实时信息，并提供角色与语音交互。', '• 新增眼镜端实时多模态交互
• 支持跨应用图像生成与角色对话', '["Meta AI","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-trae', '100001', '0', 'app-trae', 'zh-CN', 'Trae', '字节 AI 原生 IDE', '字节跳动的 AI 原生 IDE，内置 Agent 模式，可从需求直接生成并调试完整项目。', 'Trae 是字节跳动的 AI 原生 IDE：内置 Agent 模式与多模型切换，可从一句需求生成完整项目并自动调试，支持中文上下文与国内开发环境，桌面端可直接接管本地仓库。', '• 新增 Agent 模式全项目生成
• 支持多模型切换与中文项目上下文', '["Trae","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-cline', '100001', '0', 'app-cline', 'zh-CN', 'Cline', 'VS Code 开源编程 Agent', '在编辑器里自主读写文件、执行命令并完成改动的开源 Agent，模型与供应商可自选。', 'Cline 是 VS Code 内的开源编程 Agent：自主读写文件、执行终端命令并验证结果，模型与供应商可自选，支持 MCP 工具与计划-执行-审查的完整流程，配置与密钥都留在本地。', '• 新增计划-执行-审查流程
• 支持多模型与 MCP 工具', '["Cline","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-warp', '100001', '0', 'app-warp', 'zh-CN', 'Warp', 'Agent 模式 AI 终端', '把命令行变成 AI 工作流的终端，支持自然语言执行与多步任务自动化。', 'Warp 是 Agent 模式的终端：用自然语言描述目标即可执行多步命令、读取报错并继续修复，支持团队共享的 Workflows 与命令补全。', '• 新增 Agent 多步任务执行
• 支持团队 Workflows 共享', '["Warp","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-gemini-cli', '100001', '0', 'app-gemini-cli', 'zh-CN', 'Gemini CLI', 'Google 开源终端 Agent', 'Google 开源的终端编程 Agent，免费额度大，可接入 MCP 与脚本化任务。', 'Gemini CLI 是 Google 开源的终端编程 Agent：在仓库里读写代码、执行命令与检索文档，免费额度较大，支持 MCP 扩展与脚本化批量任务。', '• 新增 MCP 扩展与脚本模式
• 支持大上下文仓库检索', '["Gemini CLI","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-openhands', '100001', '0', 'app-openhands', 'zh-CN', 'OpenHands', '开源自主开发 Agent', '开源自主软件工程 Agent，在沙箱里读写代码、跑测试并提交改动。', 'OpenHands 是开源的自主软件工程 Agent：在容器沙箱里读写代码、安装依赖、运行测试并提交改动，可接入不同模型后端，适合自建与二次开发。', '• 新增多模型后端切换
• 支持容器沙箱与批量任务', '["OpenHands","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-zed', '100001', '0', 'app-zed', 'zh-CN', 'Zed', '高性能 AI 协同编辑器', 'Rust 编写的高性能编辑器，内置 AI 补全与多人协同编辑。', 'Zed 是用 Rust 编写的高性能编辑器：内置 AI 补全与内联对话，支持多人实时协同编辑与远程开发，启动与输入延迟都做到极低。', '• 新增内联 AI 对话
• 支持多人协同与远程开发', '["Zed","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-jetbrains-ai', '100001', '0', 'app-jetbrains-ai', 'zh-CN', 'JetBrains AI', 'IDE 内置 AI 助手', 'IntelliJ、PyCharm 等全家桶内置的 AI 助手，支持代码解释、重构与提交信息生成。', 'JetBrains AI 是 IDE 全家桶内置的助手：解释代码、生成测试与文档、执行安全重构并撰写提交信息，支持云端与本地模型切换。', '• 新增本地模型支持
• 支持重构与提交信息生成', '["JetBrains AI","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-amazon-q', '100001', '0', 'app-amazon-q', 'zh-CN', 'Amazon Q Developer', 'AWS 官方 AI 开发助手', 'AWS 的 AI 开发助手，覆盖代码补全、安全扫描与云资源问答。', 'Amazon Q Developer 是 AWS 的 AI 开发助手：在 IDE 与终端里补全代码、生成单元测试、扫描安全问题，并能基于账号上下文回答云资源与费用问题。', '• 新增安全扫描与代码转换
• 支持云资源上下文问答', '["Amazon Q Developer","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-lingma', '100001', '0', 'app-lingma', 'zh-CN', '通义灵码', '阿里云 AI 编码助手', '阿里云的 AI 编码助手，支持行级补全、单元测试生成与仓库级问答。', '通义灵码是阿里云的 AI 编码助手：行级与函数级补全、单元测试生成、代码注释与仓库级问答，兼容主流 IDE，适合国内研发流程。', '• 新增仓库级问答
• 支持单测生成与代码评审', '["通义灵码","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-codebuddy', '100001', '0', 'app-codebuddy', 'zh-CN', '腾讯 CodeBuddy', '腾讯云 AI 编程助手', '腾讯云的 AI 编程助手，覆盖补全、单测、代码评审与工程问答。', '腾讯 CodeBuddy 是腾讯云的 AI 编程助手：代码补全、单元测试、代码评审与工程级问答，支持多语言与团队规范配置。', '• 新增代码评审
• 支持团队规范配置', '["腾讯 CodeBuddy","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-huggingface', '100001', '0', 'app-huggingface', 'zh-CN', 'Hugging Face', '开源模型与数据集社区', '全球最大的开源模型与数据集社区，提供推理端点、Spaces 与模型评测。', 'Hugging Face 是全球最大的开源模型与数据集社区：托管数十万模型与数据集，提供推理端点、Spaces 应用托管与模型评测榜，是开源 AI 的事实入口。', '• 新增推理端点与 Spaces 托管
• 支持模型评测与数据集检索', '["Hugging Face","AI 编程与 Agent"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-quark', '100001', '0', 'app-quark', 'zh-CN', '夸克', '阿里 AI 搜索与浏览器', '阿里出品的 AI 搜索与浏览器，扫描、问答、文档与网盘一体化。', '夸克是阿里出品的 AI 搜索与浏览器：AI 搜索、拍照扫描、文档处理与网盘一体化，移动端月活长期居国内 AI 应用前列。', '• 新增 AI 搜索与深度问答
• 支持扫描与文档处理', '["夸克","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-poe', '100001', '0', 'app-poe', 'zh-CN', 'Poe', '多模型聚合对话平台', 'Quora 出品的多模型聚合平台，一个入口切换多家模型与自建 Bot。', 'Poe 是 Quora 出品的多模型聚合平台：一个入口切换多家前沿模型，可创建并分享自建 Bot，支持积分制与多模态输入。', '• 新增多模型同屏对比
• 支持自建 Bot 与积分计费', '["Poe","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-hunyuan', '100001', '0', 'app-hunyuan', 'zh-CN', '腾讯混元', '腾讯自研多模态大模型', '腾讯自研的多模态大模型助手，覆盖对话、绘图、视频与文档理解。', '腾讯混元是腾讯自研的多模态大模型助手：覆盖对话、绘图、视频生成与文档理解，并通过元宝、微信与腾讯云对外提供能力。', '• 新增视频与 3D 生成
• 支持长文档理解', '["腾讯混元","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-skywork', '100001', '0', 'app-skywork', 'zh-CN', '天工 AI', '昆仑万维 AI 助手', '昆仑万维的 AI 助手，长文本、搜索与音乐生成一体。', '天工 AI 是昆仑万维的 AI 助手：支持超长文本阅读、联网搜索、文档问答与音乐生成，面向中文创作与研究场景。', '• 新增音乐生成
• 支持超长文本与联网搜索', '["天工 AI","AI 助手与对话"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-freepik', '100001', '0', 'app-freepik', 'zh-CN', 'Freepik AI', '素材库 AI 生成套件', '老牌素材站的 AI 套件，文生图、改图与视频生成并入素材工作流。', 'Freepik AI 把文生图、局部改图、放大与视频生成并进素材工作流：生成结果可直接替换素材库里的图片与模板，适合做投放与电商素材。', '• 新增视频生成与局部改图
• 支持素材库一键替换', '["Freepik AI","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-firefly', '100001', '0', 'app-firefly', 'zh-CN', 'Adobe Firefly', 'Adobe 生成式 AI 套件', 'Adobe 的生成式 AI，提供生成填充、扩展与可商用授权模型。', 'Adobe Firefly 是 Adobe 的生成式 AI 套件：Photoshop 与 Illustrator 内的生成填充与生成扩展、独立网页端出图，并用可商用授权模型规避素材版权风险。', '• 新增生成扩展与视频模型
• 支持商用授权与内容凭证', '["Adobe Firefly","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-ideogram', '100001', '0', 'app-ideogram', 'zh-CN', 'Ideogram', '文字排版型图像生成', '擅长图中文字排版的图像生成工具，适合海报、Logo 与品牌物料。', 'Ideogram 是擅长大段文字排版的图像生成工具：海报、Logo、包装与品牌物料里的中英文排版准确率高，支持风格参考与批量出图。', '• 新增中英混排文字渲染
• 支持批量出图与风格参考', '["Ideogram","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-pika', '100001', '0', 'app-pika', 'zh-CN', 'Pika', 'AI 视频特效生成', '面向短视频的 AI 视频生成与特效工具，支持图生视频与局部动效。', 'Pika 是面向短视频的 AI 视频工具：文生视频、图生视频与局部动效特效，几秒出片，适合社媒内容与广告预演。', '• 新增局部动效与特效模板
• 支持图生视频批量生成', '["Pika","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-luma', '100001', '0', 'app-luma', 'zh-CN', 'Luma Dream Machine', 'AI 视频生成与 3D', 'Luma 的视频生成与 3D 捕捉产品，支持文生视频、图生视频与镜头运动。', 'Luma Dream Machine 是 Luma 的视频生成产品：文生视频、图生视频、关键帧与镜头运动控制，并可与 3D 捕捉结合做场景重建。', '• 新增关键帧与镜头控制
• 支持 3D 场景捕捉', '["Luma Dream Machine","AI 创意与音视频"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-app-otter', '100001', '0', 'app-otter', 'zh-CN', 'Otter.ai', 'AI 会议记录与转写', '会议实时转写与摘要，自动生成纪要与待办并同步到日历与协作工具。', 'Otter.ai 做会议实时转写与摘要：自动识别发言人、生成纪要与待办，并把内容同步到日历、Slack 与 Notion 等协作工具。', '• 新增发言人识别与待办提取
• 支持会议工具自动入会', '["Otter.ai","AI 生产力与知识库"]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO UPDATE SET
    display_name = EXCLUDED.display_name,
    subtitle = EXCLUDED.subtitle,
    short_description = EXCLUDED.short_description,
    full_description = EXCLUDED.full_description,
    whats_new_summary = EXCLUDED.whats_new_summary,
    keywords_json = EXCLUDED.keywords_json,
    updated_at = EXCLUDED.updated_at;
