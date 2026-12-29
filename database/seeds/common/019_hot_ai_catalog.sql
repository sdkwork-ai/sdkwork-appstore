-- 019_hot_ai_catalog.sql — 当前的爆火 AI 应用目录（locale-neutral）。
--
-- Why this seed exists
--   005_storefront_listings.sql 的 AI 目录停留在早期版本：Claude Code、Birdcoder、
--   OpenAI Codex、Grok、Sora 等在 2026 年被大规模使用的产品完全不在架，首页精选位
--   仍然指向「腾讯 ima」，榜单第一名是 DeepSeek R1，热搜词停在 2026-08 的快照。
--   本文件把「当前最火的 AI 应用」一次性补齐，并把首页顶部、编辑合集、榜单和
--   排行位显式指向它们，让初始化后的商店第一屏就是爆火 AI 应用。
--
-- Ownership
--   本文件只写自己拥有的行与自己的编辑投影：
--     * `appstore_application` / `appstore_application_listing` /
--       `appstore_application_listing_media` / `appstore_application_release`：
--       22 个新增应用的 id 前缀为 `app-`，与 005/006 的既有 id 不重叠；
--     * 平台矩阵写入 `appstore_application.platforms`，供 018 派生身份、
--       010 生成安装包、013 生成扫码位；
--     * 精选位、合集与榜单快照属于本文件的编辑投影，其它种子不再写这些 slot
--       与 chart id。
--   已存在的旗舰应用（ChatGPT / Claude / Gemini / DeepSeek / Cursor 等）只更新
--   `featured_score`，不改写 005 拥有的行内容。
--
-- Ranking authority
--   收录口径为 2026 年公开可查的多份榜单交集与头部产品：
--     * Similarweb「AI Chatbots and Tools」2026-11 访问量前十一
--       （chatgpt.com、gemini.google.com、claude.ai、chat.deepseek.com、grok.com、
--       character.ai、copilot.cloud.microsoft、perplexity.ai …）；
--     * a16z Top 100 Gen AI Consumer Apps 2026-03（Lovable、Cursor、CapCut、
--       Canva、Granola、Wispr Flow 等）；
--     * Stack Overflow Developer Survey 2026 与 Pragmatic Engineer 2026：
--       Claude Code 第一、GitHub Copilot 第二、OpenAI Codex 第三、Cursor、
--       Google Antigravity、OpenCode、Windsurf、Devin、Replit Agent 紧随；
--     * 知乎 2025 年度 AI 产品榜（豆包、DeepSeek、Gemini、千问、Claude、
--       ChatGPT、即梦、Cursor、可灵）。
--   Birdcoder（SDKWork 自有 AI 编程工作台，com.sdkwork.birdcoder.desktop）作为
--   平台旗舰应用与 Claude Code 并列置于精选位。第二批补齐了榜单里长期在位的
--   腰部产品：Cline / Warp / Gemini CLI / OpenHands / Zed / JetBrains AI /
--   Amazon Q / 通义灵码 / 腾讯 CodeBuddy / Hugging Face（编程与模型）、
--   夸克 / Poe / 腾讯混元 / 天工（助手）、Freepik / Adobe Firefly / Ideogram /
--   Pika / Luma（创意）、Otter.ai（会议），并把 2026-12-20 的三份榜单快照
--   改成纯 AI 排名，让 AI 应用整体压过办公与游戏目录。
--
-- Ranking rule
--   本文件同时声明商店的 AI 优先排序规则：AI 目录内的上架记录 featured_score
--   不低于 74，非 AI 目录的上架记录被压到 60 以下（见 Step 6 之后的分级语句）。
--   因此无论首页、榜单还是搜索联想，都不会出现办公或游戏应用排在 AI 应用之前
--   的情况。
--
-- Idempotency
--   应用/上架/媒体/发行使用 `ON CONFLICT (id) DO NOTHING`；精选位、合集条目与
--   榜单快照使用 `ON CONFLICT (id) DO UPDATE`，因此重复执行只会把编辑投影收敛到
--   本文件声明的状态，不会重复插入。

BEGIN;

-- Step 1: 22 个爆火 AI 应用。app_type / runtime_family / runtime_framework 直接写成
-- 018 会派生出的规范值，避免依赖 018 的修复分支。
INSERT INTO appstore_application
    (id, tenant_id, organization_id, publisher_id, app_no, app_key, app_slug, display_name, default_locale, app_type, runtime_family, runtime_framework, app_status, distribution_status, review_status, monetization_mode, primary_category_id, age_rating_code, created_at, updated_at)
VALUES
    ('app-claude-code', '100001', '0', 'appstore-publisher-default-0', 'app-app-claude-code', 'app-claude-code', 'app-claude-code', 'Claude Code', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-birdcoder', '100001', '0', 'appstore-publisher-default-0', 'app-app-birdcoder', 'app-birdcoder', 'app-birdcoder', 'Birdcoder', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-codex', '100001', '0', 'appstore-publisher-default-0', 'app-app-codex', 'app-codex', 'app-codex', 'OpenAI Codex', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-antigravity', '100001', '0', 'appstore-publisher-default-0', 'app-app-antigravity', 'app-antigravity', 'app-antigravity', 'Google Antigravity', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-opencode', '100001', '0', 'appstore-publisher-default-0', 'app-app-opencode', 'app-opencode', 'app-opencode', 'OpenCode', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-lovable', '100001', '0', 'appstore-publisher-default-0', 'app-app-lovable', 'app-lovable', 'app-lovable', 'Lovable', 'zh-CN', 'APP_HTML', 'web', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-replit', '100001', '0', 'appstore-publisher-default-0', 'app-app-replit', 'app-replit', 'app-replit', 'Replit Agent', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-devin', '100001', '0', 'appstore-publisher-default-0', 'app-app-devin', 'app-devin', 'app-devin', 'Devin', 'zh-CN', 'APP_HTML', 'web', 'react', 'active', 'active', 'approved', 'PAID', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-grok', '100001', '0', 'appstore-publisher-default-0', 'app-app-grok', 'app-grok', 'app-grok', 'Grok', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-assistants', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-ms-copilot', '100001', '0', 'appstore-publisher-default-0', 'app-app-ms-copilot', 'app-ms-copilot', 'app-ms-copilot', 'Microsoft Copilot', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-assistants', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-character-ai', '100001', '0', 'appstore-publisher-default-0', 'app-app-character-ai', 'app-character-ai', 'app-character-ai', 'Character.AI', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-assistants', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-lechat', '100001', '0', 'appstore-publisher-default-0', 'app-app-lechat', 'app-lechat', 'app-lechat', 'Le Chat', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-assistants', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-ernie', '100001', '0', 'appstore-publisher-default-0', 'app-app-ernie', 'app-ernie', 'app-ernie', '文心一言', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREE', 'cat-ai-assistants', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-sora', '100001', '0', 'appstore-publisher-default-0', 'app-app-sora', 'app-sora', 'app-sora', 'Sora', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-veo', '100001', '0', 'appstore-publisher-default-0', 'app-app-veo', 'app-veo', 'app-veo', 'Veo', 'zh-CN', 'APP_HTML', 'web', 'react', 'active', 'active', 'approved', 'PAID', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-nano-banana', '100001', '0', 'appstore-publisher-default-0', 'app-app-nano-banana', 'app-nano-banana', 'app-nano-banana', 'Nano Banana', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-heygen', '100001', '0', 'appstore-publisher-default-0', 'app-app-heygen', 'app-heygen', 'app-heygen', 'HeyGen', 'zh-CN', 'APP_HTML', 'web', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-gamma', '100001', '0', 'appstore-publisher-default-0', 'app-app-gamma', 'app-gamma', 'app-gamma', 'Gamma', 'zh-CN', 'APP_HTML', 'web', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-capcut', '100001', '0', 'appstore-publisher-default-0', 'app-app-capcut', 'app-capcut', 'app-capcut', '剪映 CapCut', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-canva', '100001', '0', 'appstore-publisher-default-0', 'app-app-canva', 'app-canva', 'app-canva', 'Canva AI', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-granola', '100001', '0', 'appstore-publisher-default-0', 'app-app-granola', 'app-granola', 'app-granola', 'Granola', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-productivity', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-wisprflow', '100001', '0', 'appstore-publisher-default-0', 'app-app-wisprflow', 'app-wisprflow', 'app-wisprflow', 'Wispr Flow', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-productivity', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-meta-ai', '100001', '0', 'appstore-publisher-default-0', 'app-app-meta-ai', 'app-meta-ai', 'app-meta-ai', 'Meta AI', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-assistants', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-trae', '100001', '0', 'appstore-publisher-default-0', 'app-app-trae', 'app-trae', 'app-trae', 'Trae', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-cline', '100001', '0', 'appstore-publisher-default-0', 'app-app-cline', 'app-cline', 'app-cline', 'Cline', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-warp', '100001', '0', 'appstore-publisher-default-0', 'app-app-warp', 'app-warp', 'app-warp', 'Warp', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-gemini-cli', '100001', '0', 'appstore-publisher-default-0', 'app-app-gemini-cli', 'app-gemini-cli', 'app-gemini-cli', 'Gemini CLI', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-openhands', '100001', '0', 'appstore-publisher-default-0', 'app-app-openhands', 'app-openhands', 'app-openhands', 'OpenHands', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-zed', '100001', '0', 'appstore-publisher-default-0', 'app-app-zed', 'app-zed', 'app-zed', 'Zed', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-jetbrains-ai', '100001', '0', 'appstore-publisher-default-0', 'app-app-jetbrains-ai', 'app-jetbrains-ai', 'app-jetbrains-ai', 'JetBrains AI', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-amazon-q', '100001', '0', 'appstore-publisher-default-0', 'app-app-amazon-q', 'app-amazon-q', 'app-amazon-q', 'Amazon Q Developer', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-lingma', '100001', '0', 'appstore-publisher-default-0', 'app-app-lingma', 'app-lingma', 'app-lingma', '通义灵码', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-codebuddy', '100001', '0', 'appstore-publisher-default-0', 'app-app-codebuddy', 'app-codebuddy', 'app-codebuddy', '腾讯 CodeBuddy', 'zh-CN', 'APP_REACT', 'desktop', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-huggingface', '100001', '0', 'appstore-publisher-default-0', 'app-app-huggingface', 'app-huggingface', 'app-huggingface', 'Hugging Face', 'zh-CN', 'APP_HTML', 'web', 'react', 'active', 'active', 'approved', 'FREE', 'cat-ai-coding', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-quark', '100001', '0', 'appstore-publisher-default-0', 'app-app-quark', 'app-quark', 'app-quark', '夸克', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREE', 'cat-ai-assistants', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-poe', '100001', '0', 'appstore-publisher-default-0', 'app-app-poe', 'app-poe', 'app-poe', 'Poe', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-assistants', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-hunyuan', '100001', '0', 'appstore-publisher-default-0', 'app-app-hunyuan', 'app-hunyuan', 'app-hunyuan', '腾讯混元', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREE', 'cat-ai-assistants', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-skywork', '100001', '0', 'appstore-publisher-default-0', 'app-app-skywork', 'app-skywork', 'app-skywork', '天工 AI', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREE', 'cat-ai-assistants', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-freepik', '100001', '0', 'appstore-publisher-default-0', 'app-app-freepik', 'app-freepik', 'app-freepik', 'Freepik AI', 'zh-CN', 'APP_HTML', 'web', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-firefly', '100001', '0', 'appstore-publisher-default-0', 'app-app-firefly', 'app-firefly', 'app-firefly', 'Adobe Firefly', 'zh-CN', 'APP_HTML', 'web', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-ideogram', '100001', '0', 'appstore-publisher-default-0', 'app-app-ideogram', 'app-ideogram', 'app-ideogram', 'Ideogram', 'zh-CN', 'APP_HTML', 'web', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-pika', '100001', '0', 'appstore-publisher-default-0', 'app-app-pika', 'app-pika', 'app-pika', 'Pika', 'zh-CN', 'APP_HTML', 'web', 'react', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-luma', '100001', '0', 'appstore-publisher-default-0', 'app-app-luma', 'app-luma', 'app-luma', 'Luma Dream Machine', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-creative', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-otter', '100001', '0', 'appstore-publisher-default-0', 'app-app-otter', 'app-otter', 'app-otter', 'Otter.ai', 'zh-CN', 'APP_UNIAPP', 'mobile', 'uni-app', 'active', 'active', 'approved', 'FREEMIUM', 'cat-ai-productivity', '4+', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO NOTHING;

-- Step 2: 每个应用一条上架记录。featured_score 决定搜索联想与编辑排序，
-- 下载量与评分为展示口径，保持与 005 相同的数据形状。
INSERT INTO appstore_application_listing
    (id, tenant_id, organization_id, publisher_id, listing_no, app_id, app_key, listing_slug, listing_type, pricing_model, listing_status, storefront_visibility, review_status, primary_category_id, default_locale, age_rating_code, comments_thread_id, featured_score, download_count, average_rating, rating_count, submitted_at, published_at, created_at, updated_at)
VALUES
    ('app-claude-code', '100001', '0', 'appstore-publisher-default-0', 'L-app-claude-code', 'app-claude-code', 'app-claude-code', 'app-claude-code', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-claude-code', 100, 132000, '5.0', 980000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-birdcoder', '100001', '0', 'appstore-publisher-default-0', 'L-app-birdcoder', 'app-birdcoder', 'app-birdcoder', 'app-birdcoder', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-birdcoder', 100, 118000, '4.9', 860000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-codex', '100001', '0', 'appstore-publisher-default-0', 'L-app-codex', 'app-codex', 'app-codex', 'app-codex', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-codex', 97, 96000, '4.8', 720000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-antigravity', '100001', '0', 'appstore-publisher-default-0', 'L-app-antigravity', 'app-antigravity', 'app-antigravity', 'app-antigravity', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-antigravity', 94, 58000, '4.7', 410000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-opencode', '100001', '0', 'appstore-publisher-default-0', 'L-app-opencode', 'app-opencode', 'app-opencode', 'app-opencode', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-opencode', 92, 47000, '4.7', 330000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-lovable', '100001', '0', 'appstore-publisher-default-0', 'L-app-lovable', 'app-lovable', 'app-lovable', 'app-lovable', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-lovable', 95, 74000, '4.7', 560000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-replit', '100001', '0', 'appstore-publisher-default-0', 'L-app-replit', 'app-replit', 'app-replit', 'app-replit', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-replit', 90, 61000, '4.6', 470000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-devin', '100001', '0', 'appstore-publisher-default-0', 'L-app-devin', 'app-devin', 'app-devin', 'app-devin', 'APP', 'PAID', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-devin', 86, 16000, '4.5', 120000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-grok', '100001', '0', 'appstore-publisher-default-0', 'L-app-grok', 'app-grok', 'app-grok', 'app-grok', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-assistants', 'zh-CN', '4+', 'thread-app-grok', 98, 89000, '4.7', 680000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-ms-copilot', '100001', '0', 'appstore-publisher-default-0', 'L-app-ms-copilot', 'app-ms-copilot', 'app-ms-copilot', 'app-ms-copilot', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-assistants', 'zh-CN', '4+', 'thread-app-ms-copilot', 91, 76000, '4.5', 590000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-character-ai', '100001', '0', 'appstore-publisher-default-0', 'L-app-character-ai', 'app-character-ai', 'app-character-ai', 'app-character-ai', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-assistants', 'zh-CN', '4+', 'thread-app-character-ai', 89, 83000, '4.4', 630000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-lechat', '100001', '0', 'appstore-publisher-default-0', 'L-app-lechat', 'app-lechat', 'app-lechat', 'app-lechat', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-assistants', 'zh-CN', '4+', 'thread-app-lechat', 84, 27000, '4.6', 210000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-ernie', '100001', '0', 'appstore-publisher-default-0', 'L-app-ernie', 'app-ernie', 'app-ernie', 'app-ernie', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-assistants', 'zh-CN', '4+', 'thread-app-ernie', 88, 64000, '4.5', 460000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-sora', '100001', '0', 'appstore-publisher-default-0', 'L-app-sora', 'app-sora', 'app-sora', 'app-sora', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-sora', 96, 71000, '4.7', 540000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-veo', '100001', '0', 'appstore-publisher-default-0', 'L-app-veo', 'app-veo', 'app-veo', 'app-veo', 'APP', 'PAID', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-veo', 90, 42000, '4.6', 310000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-nano-banana', '100001', '0', 'appstore-publisher-default-0', 'L-app-nano-banana', 'app-nano-banana', 'app-nano-banana', 'app-nano-banana', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-nano-banana', 91, 48000, '4.7', 360000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-heygen', '100001', '0', 'appstore-publisher-default-0', 'L-app-heygen', 'app-heygen', 'app-heygen', 'app-heygen', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-heygen', 82, 21000, '4.5', 160000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-gamma', '100001', '0', 'appstore-publisher-default-0', 'L-app-gamma', 'app-gamma', 'app-gamma', 'app-gamma', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-gamma', 83, 33000, '4.7', 250000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-capcut', '100001', '0', 'appstore-publisher-default-0', 'L-app-capcut', 'app-capcut', 'app-capcut', 'app-capcut', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-capcut', 93, 156000, '4.6', 1200000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-canva', '100001', '0', 'appstore-publisher-default-0', 'L-app-canva', 'app-canva', 'app-canva', 'app-canva', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-canva', 87, 128000, '4.7', 980000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-granola', '100001', '0', 'appstore-publisher-default-0', 'L-app-granola', 'app-granola', 'app-granola', 'app-granola', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-productivity', 'zh-CN', '4+', 'thread-app-granola', 81, 19000, '4.8', 140000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-wisprflow', '100001', '0', 'appstore-publisher-default-0', 'L-app-wisprflow', 'app-wisprflow', 'app-wisprflow', 'app-wisprflow', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-productivity', 'zh-CN', '4+', 'thread-app-wisprflow', 79, 15000, '4.7', 110000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-meta-ai', '100001', '0', 'appstore-publisher-default-0', 'L-app-meta-ai', 'app-meta-ai', 'app-meta-ai', 'app-meta-ai', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-assistants', 'zh-CN', '4+', 'thread-app-meta-ai', 87, 67000, '4.4', 520000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-trae', '100001', '0', 'appstore-publisher-default-0', 'L-app-trae', 'app-trae', 'app-trae', 'app-trae', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-trae', 86, 52000, '4.6', 360000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-cline', '100001', '0', 'appstore-publisher-default-0', 'L-app-cline', 'app-cline', 'app-cline', 'app-cline', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-cline', 89, 44000, '4.7', 300000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-warp', '100001', '0', 'appstore-publisher-default-0', 'L-app-warp', 'app-warp', 'app-warp', 'app-warp', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-warp', 83, 38000, '4.6', 250000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-gemini-cli', '100001', '0', 'appstore-publisher-default-0', 'L-app-gemini-cli', 'app-gemini-cli', 'app-gemini-cli', 'app-gemini-cli', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-gemini-cli', 81, 41000, '4.6', 270000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-openhands', '100001', '0', 'appstore-publisher-default-0', 'L-app-openhands', 'app-openhands', 'app-openhands', 'app-openhands', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-openhands', 79, 26000, '4.6', 170000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-zed', '100001', '0', 'appstore-publisher-default-0', 'L-app-zed', 'app-zed', 'app-zed', 'app-zed', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-zed', 78, 24000, '4.7', 160000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-jetbrains-ai', '100001', '0', 'appstore-publisher-default-0', 'L-app-jetbrains-ai', 'app-jetbrains-ai', 'app-jetbrains-ai', 'app-jetbrains-ai', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-jetbrains-ai', 80, 58000, '4.5', 380000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-amazon-q', '100001', '0', 'appstore-publisher-default-0', 'L-app-amazon-q', 'app-amazon-q', 'app-amazon-q', 'app-amazon-q', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-amazon-q', 74, 22000, '4.3', 150000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-lingma', '100001', '0', 'appstore-publisher-default-0', 'L-app-lingma', 'app-lingma', 'app-lingma', 'app-lingma', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-lingma', 83, 46000, '4.6', 310000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-codebuddy', '100001', '0', 'appstore-publisher-default-0', 'L-app-codebuddy', 'app-codebuddy', 'app-codebuddy', 'app-codebuddy', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-codebuddy', 79, 34000, '4.5', 230000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-huggingface', '100001', '0', 'appstore-publisher-default-0', 'L-app-huggingface', 'app-huggingface', 'app-huggingface', 'app-huggingface', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-coding', 'zh-CN', '4+', 'thread-app-huggingface', 86, 72000, '4.8', 540000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-quark', '100001', '0', 'appstore-publisher-default-0', 'L-app-quark', 'app-quark', 'app-quark', 'app-quark', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-assistants', 'zh-CN', '4+', 'thread-app-quark', 88, 96000, '4.5', 720000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-poe', '100001', '0', 'appstore-publisher-default-0', 'L-app-poe', 'app-poe', 'app-poe', 'app-poe', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-assistants', 'zh-CN', '4+', 'thread-app-poe', 82, 31000, '4.5', 210000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-hunyuan', '100001', '0', 'appstore-publisher-default-0', 'L-app-hunyuan', 'app-hunyuan', 'app-hunyuan', 'app-hunyuan', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-assistants', 'zh-CN', '4+', 'thread-app-hunyuan', 86, 57000, '4.5', 410000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-skywork', '100001', '0', 'appstore-publisher-default-0', 'L-app-skywork', 'app-skywork', 'app-skywork', 'app-skywork', 'APP', 'FREE', 'active', 'visible', 'approved', 'cat-ai-assistants', 'zh-CN', '4+', 'thread-app-skywork', 78, 28000, '4.4', 190000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-freepik', '100001', '0', 'appstore-publisher-default-0', 'L-app-freepik', 'app-freepik', 'app-freepik', 'app-freepik', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-freepik', 85, 88000, '4.6', 640000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-firefly', '100001', '0', 'appstore-publisher-default-0', 'L-app-firefly', 'app-firefly', 'app-firefly', 'app-firefly', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-firefly', 84, 63000, '4.5', 450000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-ideogram', '100001', '0', 'appstore-publisher-default-0', 'L-app-ideogram', 'app-ideogram', 'app-ideogram', 'app-ideogram', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-ideogram', 80, 37000, '4.6', 260000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-pika', '100001', '0', 'appstore-publisher-default-0', 'L-app-pika', 'app-pika', 'app-pika', 'app-pika', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-pika', 77, 29000, '4.5', 200000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-luma', '100001', '0', 'appstore-publisher-default-0', 'L-app-luma', 'app-luma', 'app-luma', 'app-luma', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-creative', 'zh-CN', '4+', 'thread-app-luma', 76, 32000, '4.5', 220000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('app-otter', '100001', '0', 'appstore-publisher-default-0', 'L-app-otter', 'app-otter', 'app-otter', 'app-otter', 'APP', 'FREEMIUM', 'active', 'visible', 'approved', 'cat-ai-productivity', 'zh-CN', '4+', 'thread-app-otter', 75, 35000, '4.6', 240000, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO NOTHING;

-- Step 3: 每个上架记录一张图标与两张截图，满足商店详情页媒体位。
INSERT INTO appstore_application_listing_media
    (id, tenant_id, organization_id, listing_id, media_role, media_resource_id, drive_node_id, platform_scope, sort_order, locale, created_at, updated_at)
VALUES
    ('media-app-claude-code-icon', '100001', '0', 'app-claude-code', 'ICON', 'mr-app-claude-code-icon', 'drive://appstore/app-claude-code/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-claude-code-shot1', '100001', '0', 'app-claude-code', 'SCREENSHOT', 'mr-app-claude-code-shot1', 'drive://appstore/app-claude-code/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-claude-code-shot2', '100001', '0', 'app-claude-code', 'SCREENSHOT', 'mr-app-claude-code-shot2', 'drive://appstore/app-claude-code/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-birdcoder-icon', '100001', '0', 'app-birdcoder', 'ICON', 'mr-app-birdcoder-icon', 'drive://appstore/app-birdcoder/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-birdcoder-shot1', '100001', '0', 'app-birdcoder', 'SCREENSHOT', 'mr-app-birdcoder-shot1', 'drive://appstore/app-birdcoder/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-birdcoder-shot2', '100001', '0', 'app-birdcoder', 'SCREENSHOT', 'mr-app-birdcoder-shot2', 'drive://appstore/app-birdcoder/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-codex-icon', '100001', '0', 'app-codex', 'ICON', 'mr-app-codex-icon', 'drive://appstore/app-codex/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-codex-shot1', '100001', '0', 'app-codex', 'SCREENSHOT', 'mr-app-codex-shot1', 'drive://appstore/app-codex/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-codex-shot2', '100001', '0', 'app-codex', 'SCREENSHOT', 'mr-app-codex-shot2', 'drive://appstore/app-codex/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-antigravity-icon', '100001', '0', 'app-antigravity', 'ICON', 'mr-app-antigravity-icon', 'drive://appstore/app-antigravity/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-antigravity-shot1', '100001', '0', 'app-antigravity', 'SCREENSHOT', 'mr-app-antigravity-shot1', 'drive://appstore/app-antigravity/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-antigravity-shot2', '100001', '0', 'app-antigravity', 'SCREENSHOT', 'mr-app-antigravity-shot2', 'drive://appstore/app-antigravity/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-opencode-icon', '100001', '0', 'app-opencode', 'ICON', 'mr-app-opencode-icon', 'drive://appstore/app-opencode/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-opencode-shot1', '100001', '0', 'app-opencode', 'SCREENSHOT', 'mr-app-opencode-shot1', 'drive://appstore/app-opencode/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-opencode-shot2', '100001', '0', 'app-opencode', 'SCREENSHOT', 'mr-app-opencode-shot2', 'drive://appstore/app-opencode/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-lovable-icon', '100001', '0', 'app-lovable', 'ICON', 'mr-app-lovable-icon', 'drive://appstore/app-lovable/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-lovable-shot1', '100001', '0', 'app-lovable', 'SCREENSHOT', 'mr-app-lovable-shot1', 'drive://appstore/app-lovable/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-lovable-shot2', '100001', '0', 'app-lovable', 'SCREENSHOT', 'mr-app-lovable-shot2', 'drive://appstore/app-lovable/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-replit-icon', '100001', '0', 'app-replit', 'ICON', 'mr-app-replit-icon', 'drive://appstore/app-replit/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-replit-shot1', '100001', '0', 'app-replit', 'SCREENSHOT', 'mr-app-replit-shot1', 'drive://appstore/app-replit/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-replit-shot2', '100001', '0', 'app-replit', 'SCREENSHOT', 'mr-app-replit-shot2', 'drive://appstore/app-replit/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-devin-icon', '100001', '0', 'app-devin', 'ICON', 'mr-app-devin-icon', 'drive://appstore/app-devin/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-devin-shot1', '100001', '0', 'app-devin', 'SCREENSHOT', 'mr-app-devin-shot1', 'drive://appstore/app-devin/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-devin-shot2', '100001', '0', 'app-devin', 'SCREENSHOT', 'mr-app-devin-shot2', 'drive://appstore/app-devin/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-grok-icon', '100001', '0', 'app-grok', 'ICON', 'mr-app-grok-icon', 'drive://appstore/app-grok/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-grok-shot1', '100001', '0', 'app-grok', 'SCREENSHOT', 'mr-app-grok-shot1', 'drive://appstore/app-grok/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-grok-shot2', '100001', '0', 'app-grok', 'SCREENSHOT', 'mr-app-grok-shot2', 'drive://appstore/app-grok/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-ms-copilot-icon', '100001', '0', 'app-ms-copilot', 'ICON', 'mr-app-ms-copilot-icon', 'drive://appstore/app-ms-copilot/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-ms-copilot-shot1', '100001', '0', 'app-ms-copilot', 'SCREENSHOT', 'mr-app-ms-copilot-shot1', 'drive://appstore/app-ms-copilot/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-ms-copilot-shot2', '100001', '0', 'app-ms-copilot', 'SCREENSHOT', 'mr-app-ms-copilot-shot2', 'drive://appstore/app-ms-copilot/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-character-ai-icon', '100001', '0', 'app-character-ai', 'ICON', 'mr-app-character-ai-icon', 'drive://appstore/app-character-ai/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-character-ai-shot1', '100001', '0', 'app-character-ai', 'SCREENSHOT', 'mr-app-character-ai-shot1', 'drive://appstore/app-character-ai/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-character-ai-shot2', '100001', '0', 'app-character-ai', 'SCREENSHOT', 'mr-app-character-ai-shot2', 'drive://appstore/app-character-ai/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-lechat-icon', '100001', '0', 'app-lechat', 'ICON', 'mr-app-lechat-icon', 'drive://appstore/app-lechat/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-lechat-shot1', '100001', '0', 'app-lechat', 'SCREENSHOT', 'mr-app-lechat-shot1', 'drive://appstore/app-lechat/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-lechat-shot2', '100001', '0', 'app-lechat', 'SCREENSHOT', 'mr-app-lechat-shot2', 'drive://appstore/app-lechat/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-ernie-icon', '100001', '0', 'app-ernie', 'ICON', 'mr-app-ernie-icon', 'drive://appstore/app-ernie/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-ernie-shot1', '100001', '0', 'app-ernie', 'SCREENSHOT', 'mr-app-ernie-shot1', 'drive://appstore/app-ernie/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-ernie-shot2', '100001', '0', 'app-ernie', 'SCREENSHOT', 'mr-app-ernie-shot2', 'drive://appstore/app-ernie/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-sora-icon', '100001', '0', 'app-sora', 'ICON', 'mr-app-sora-icon', 'drive://appstore/app-sora/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-sora-shot1', '100001', '0', 'app-sora', 'SCREENSHOT', 'mr-app-sora-shot1', 'drive://appstore/app-sora/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-sora-shot2', '100001', '0', 'app-sora', 'SCREENSHOT', 'mr-app-sora-shot2', 'drive://appstore/app-sora/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-veo-icon', '100001', '0', 'app-veo', 'ICON', 'mr-app-veo-icon', 'drive://appstore/app-veo/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-veo-shot1', '100001', '0', 'app-veo', 'SCREENSHOT', 'mr-app-veo-shot1', 'drive://appstore/app-veo/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-veo-shot2', '100001', '0', 'app-veo', 'SCREENSHOT', 'mr-app-veo-shot2', 'drive://appstore/app-veo/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-nano-banana-icon', '100001', '0', 'app-nano-banana', 'ICON', 'mr-app-nano-banana-icon', 'drive://appstore/app-nano-banana/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-nano-banana-shot1', '100001', '0', 'app-nano-banana', 'SCREENSHOT', 'mr-app-nano-banana-shot1', 'drive://appstore/app-nano-banana/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-nano-banana-shot2', '100001', '0', 'app-nano-banana', 'SCREENSHOT', 'mr-app-nano-banana-shot2', 'drive://appstore/app-nano-banana/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-heygen-icon', '100001', '0', 'app-heygen', 'ICON', 'mr-app-heygen-icon', 'drive://appstore/app-heygen/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-heygen-shot1', '100001', '0', 'app-heygen', 'SCREENSHOT', 'mr-app-heygen-shot1', 'drive://appstore/app-heygen/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-heygen-shot2', '100001', '0', 'app-heygen', 'SCREENSHOT', 'mr-app-heygen-shot2', 'drive://appstore/app-heygen/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-gamma-icon', '100001', '0', 'app-gamma', 'ICON', 'mr-app-gamma-icon', 'drive://appstore/app-gamma/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-gamma-shot1', '100001', '0', 'app-gamma', 'SCREENSHOT', 'mr-app-gamma-shot1', 'drive://appstore/app-gamma/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-gamma-shot2', '100001', '0', 'app-gamma', 'SCREENSHOT', 'mr-app-gamma-shot2', 'drive://appstore/app-gamma/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-capcut-icon', '100001', '0', 'app-capcut', 'ICON', 'mr-app-capcut-icon', 'drive://appstore/app-capcut/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-capcut-shot1', '100001', '0', 'app-capcut', 'SCREENSHOT', 'mr-app-capcut-shot1', 'drive://appstore/app-capcut/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-capcut-shot2', '100001', '0', 'app-capcut', 'SCREENSHOT', 'mr-app-capcut-shot2', 'drive://appstore/app-capcut/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-canva-icon', '100001', '0', 'app-canva', 'ICON', 'mr-app-canva-icon', 'drive://appstore/app-canva/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-canva-shot1', '100001', '0', 'app-canva', 'SCREENSHOT', 'mr-app-canva-shot1', 'drive://appstore/app-canva/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-canva-shot2', '100001', '0', 'app-canva', 'SCREENSHOT', 'mr-app-canva-shot2', 'drive://appstore/app-canva/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-granola-icon', '100001', '0', 'app-granola', 'ICON', 'mr-app-granola-icon', 'drive://appstore/app-granola/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-granola-shot1', '100001', '0', 'app-granola', 'SCREENSHOT', 'mr-app-granola-shot1', 'drive://appstore/app-granola/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-granola-shot2', '100001', '0', 'app-granola', 'SCREENSHOT', 'mr-app-granola-shot2', 'drive://appstore/app-granola/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-wisprflow-icon', '100001', '0', 'app-wisprflow', 'ICON', 'mr-app-wisprflow-icon', 'drive://appstore/app-wisprflow/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-wisprflow-shot1', '100001', '0', 'app-wisprflow', 'SCREENSHOT', 'mr-app-wisprflow-shot1', 'drive://appstore/app-wisprflow/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-wisprflow-shot2', '100001', '0', 'app-wisprflow', 'SCREENSHOT', 'mr-app-wisprflow-shot2', 'drive://appstore/app-wisprflow/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-meta-ai-icon', '100001', '0', 'app-meta-ai', 'ICON', 'mr-app-meta-ai-icon', 'drive://appstore/app-meta-ai/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-meta-ai-shot1', '100001', '0', 'app-meta-ai', 'SCREENSHOT', 'mr-app-meta-ai-shot1', 'drive://appstore/app-meta-ai/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-meta-ai-shot2', '100001', '0', 'app-meta-ai', 'SCREENSHOT', 'mr-app-meta-ai-shot2', 'drive://appstore/app-meta-ai/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-trae-icon', '100001', '0', 'app-trae', 'ICON', 'mr-app-trae-icon', 'drive://appstore/app-trae/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-trae-shot1', '100001', '0', 'app-trae', 'SCREENSHOT', 'mr-app-trae-shot1', 'drive://appstore/app-trae/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-trae-shot2', '100001', '0', 'app-trae', 'SCREENSHOT', 'mr-app-trae-shot2', 'drive://appstore/app-trae/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-cline-icon', '100001', '0', 'app-cline', 'ICON', 'mr-app-cline-icon', 'drive://appstore/app-cline/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-cline-shot1', '100001', '0', 'app-cline', 'SCREENSHOT', 'mr-app-cline-shot1', 'drive://appstore/app-cline/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-cline-shot2', '100001', '0', 'app-cline', 'SCREENSHOT', 'mr-app-cline-shot2', 'drive://appstore/app-cline/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-warp-icon', '100001', '0', 'app-warp', 'ICON', 'mr-app-warp-icon', 'drive://appstore/app-warp/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-warp-shot1', '100001', '0', 'app-warp', 'SCREENSHOT', 'mr-app-warp-shot1', 'drive://appstore/app-warp/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-warp-shot2', '100001', '0', 'app-warp', 'SCREENSHOT', 'mr-app-warp-shot2', 'drive://appstore/app-warp/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-gemini-cli-icon', '100001', '0', 'app-gemini-cli', 'ICON', 'mr-app-gemini-cli-icon', 'drive://appstore/app-gemini-cli/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-gemini-cli-shot1', '100001', '0', 'app-gemini-cli', 'SCREENSHOT', 'mr-app-gemini-cli-shot1', 'drive://appstore/app-gemini-cli/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-gemini-cli-shot2', '100001', '0', 'app-gemini-cli', 'SCREENSHOT', 'mr-app-gemini-cli-shot2', 'drive://appstore/app-gemini-cli/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-openhands-icon', '100001', '0', 'app-openhands', 'ICON', 'mr-app-openhands-icon', 'drive://appstore/app-openhands/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-openhands-shot1', '100001', '0', 'app-openhands', 'SCREENSHOT', 'mr-app-openhands-shot1', 'drive://appstore/app-openhands/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-openhands-shot2', '100001', '0', 'app-openhands', 'SCREENSHOT', 'mr-app-openhands-shot2', 'drive://appstore/app-openhands/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-zed-icon', '100001', '0', 'app-zed', 'ICON', 'mr-app-zed-icon', 'drive://appstore/app-zed/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-zed-shot1', '100001', '0', 'app-zed', 'SCREENSHOT', 'mr-app-zed-shot1', 'drive://appstore/app-zed/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-zed-shot2', '100001', '0', 'app-zed', 'SCREENSHOT', 'mr-app-zed-shot2', 'drive://appstore/app-zed/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-jetbrains-ai-icon', '100001', '0', 'app-jetbrains-ai', 'ICON', 'mr-app-jetbrains-ai-icon', 'drive://appstore/app-jetbrains-ai/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-jetbrains-ai-shot1', '100001', '0', 'app-jetbrains-ai', 'SCREENSHOT', 'mr-app-jetbrains-ai-shot1', 'drive://appstore/app-jetbrains-ai/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-jetbrains-ai-shot2', '100001', '0', 'app-jetbrains-ai', 'SCREENSHOT', 'mr-app-jetbrains-ai-shot2', 'drive://appstore/app-jetbrains-ai/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-amazon-q-icon', '100001', '0', 'app-amazon-q', 'ICON', 'mr-app-amazon-q-icon', 'drive://appstore/app-amazon-q/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-amazon-q-shot1', '100001', '0', 'app-amazon-q', 'SCREENSHOT', 'mr-app-amazon-q-shot1', 'drive://appstore/app-amazon-q/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-amazon-q-shot2', '100001', '0', 'app-amazon-q', 'SCREENSHOT', 'mr-app-amazon-q-shot2', 'drive://appstore/app-amazon-q/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-lingma-icon', '100001', '0', 'app-lingma', 'ICON', 'mr-app-lingma-icon', 'drive://appstore/app-lingma/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-lingma-shot1', '100001', '0', 'app-lingma', 'SCREENSHOT', 'mr-app-lingma-shot1', 'drive://appstore/app-lingma/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-lingma-shot2', '100001', '0', 'app-lingma', 'SCREENSHOT', 'mr-app-lingma-shot2', 'drive://appstore/app-lingma/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-codebuddy-icon', '100001', '0', 'app-codebuddy', 'ICON', 'mr-app-codebuddy-icon', 'drive://appstore/app-codebuddy/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-codebuddy-shot1', '100001', '0', 'app-codebuddy', 'SCREENSHOT', 'mr-app-codebuddy-shot1', 'drive://appstore/app-codebuddy/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-codebuddy-shot2', '100001', '0', 'app-codebuddy', 'SCREENSHOT', 'mr-app-codebuddy-shot2', 'drive://appstore/app-codebuddy/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-huggingface-icon', '100001', '0', 'app-huggingface', 'ICON', 'mr-app-huggingface-icon', 'drive://appstore/app-huggingface/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-huggingface-shot1', '100001', '0', 'app-huggingface', 'SCREENSHOT', 'mr-app-huggingface-shot1', 'drive://appstore/app-huggingface/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-huggingface-shot2', '100001', '0', 'app-huggingface', 'SCREENSHOT', 'mr-app-huggingface-shot2', 'drive://appstore/app-huggingface/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-quark-icon', '100001', '0', 'app-quark', 'ICON', 'mr-app-quark-icon', 'drive://appstore/app-quark/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-quark-shot1', '100001', '0', 'app-quark', 'SCREENSHOT', 'mr-app-quark-shot1', 'drive://appstore/app-quark/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-quark-shot2', '100001', '0', 'app-quark', 'SCREENSHOT', 'mr-app-quark-shot2', 'drive://appstore/app-quark/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-poe-icon', '100001', '0', 'app-poe', 'ICON', 'mr-app-poe-icon', 'drive://appstore/app-poe/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-poe-shot1', '100001', '0', 'app-poe', 'SCREENSHOT', 'mr-app-poe-shot1', 'drive://appstore/app-poe/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-poe-shot2', '100001', '0', 'app-poe', 'SCREENSHOT', 'mr-app-poe-shot2', 'drive://appstore/app-poe/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-hunyuan-icon', '100001', '0', 'app-hunyuan', 'ICON', 'mr-app-hunyuan-icon', 'drive://appstore/app-hunyuan/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-hunyuan-shot1', '100001', '0', 'app-hunyuan', 'SCREENSHOT', 'mr-app-hunyuan-shot1', 'drive://appstore/app-hunyuan/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-hunyuan-shot2', '100001', '0', 'app-hunyuan', 'SCREENSHOT', 'mr-app-hunyuan-shot2', 'drive://appstore/app-hunyuan/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-skywork-icon', '100001', '0', 'app-skywork', 'ICON', 'mr-app-skywork-icon', 'drive://appstore/app-skywork/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-skywork-shot1', '100001', '0', 'app-skywork', 'SCREENSHOT', 'mr-app-skywork-shot1', 'drive://appstore/app-skywork/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-skywork-shot2', '100001', '0', 'app-skywork', 'SCREENSHOT', 'mr-app-skywork-shot2', 'drive://appstore/app-skywork/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-freepik-icon', '100001', '0', 'app-freepik', 'ICON', 'mr-app-freepik-icon', 'drive://appstore/app-freepik/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-freepik-shot1', '100001', '0', 'app-freepik', 'SCREENSHOT', 'mr-app-freepik-shot1', 'drive://appstore/app-freepik/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-freepik-shot2', '100001', '0', 'app-freepik', 'SCREENSHOT', 'mr-app-freepik-shot2', 'drive://appstore/app-freepik/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-firefly-icon', '100001', '0', 'app-firefly', 'ICON', 'mr-app-firefly-icon', 'drive://appstore/app-firefly/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-firefly-shot1', '100001', '0', 'app-firefly', 'SCREENSHOT', 'mr-app-firefly-shot1', 'drive://appstore/app-firefly/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-firefly-shot2', '100001', '0', 'app-firefly', 'SCREENSHOT', 'mr-app-firefly-shot2', 'drive://appstore/app-firefly/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-ideogram-icon', '100001', '0', 'app-ideogram', 'ICON', 'mr-app-ideogram-icon', 'drive://appstore/app-ideogram/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-ideogram-shot1', '100001', '0', 'app-ideogram', 'SCREENSHOT', 'mr-app-ideogram-shot1', 'drive://appstore/app-ideogram/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-ideogram-shot2', '100001', '0', 'app-ideogram', 'SCREENSHOT', 'mr-app-ideogram-shot2', 'drive://appstore/app-ideogram/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-pika-icon', '100001', '0', 'app-pika', 'ICON', 'mr-app-pika-icon', 'drive://appstore/app-pika/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-pika-shot1', '100001', '0', 'app-pika', 'SCREENSHOT', 'mr-app-pika-shot1', 'drive://appstore/app-pika/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-pika-shot2', '100001', '0', 'app-pika', 'SCREENSHOT', 'mr-app-pika-shot2', 'drive://appstore/app-pika/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-luma-icon', '100001', '0', 'app-luma', 'ICON', 'mr-app-luma-icon', 'drive://appstore/app-luma/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-luma-shot1', '100001', '0', 'app-luma', 'SCREENSHOT', 'mr-app-luma-shot1', 'drive://appstore/app-luma/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-luma-shot2', '100001', '0', 'app-luma', 'SCREENSHOT', 'mr-app-luma-shot2', 'drive://appstore/app-luma/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-otter-icon', '100001', '0', 'app-otter', 'ICON', 'mr-app-otter-icon', 'drive://appstore/app-otter/icon', 'ALL', 0, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-otter-shot1', '100001', '0', 'app-otter', 'SCREENSHOT', 'mr-app-otter-shot1', 'drive://appstore/app-otter/shot1', 'ALL', 1, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('media-app-otter-shot2', '100001', '0', 'app-otter', 'SCREENSHOT', 'mr-app-otter-shot2', 'drive://appstore/app-otter/shot2', 'ALL', 2, 'zh-CN', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO NOTHING;

-- Step 4: 每个应用一条已发布发行记录。minimum_os_version 先写 10.0，
-- 018 会按平台矩阵把它改写成真实的最低系统版本（多系统发行写 NULL）。
INSERT INTO appstore_application_release
    (id, tenant_id, organization_id, listing_id, release_no, channel_id, version_name, version_code, build_number, release_status, minimum_os_version, release_notes_default_locale, manifest_snapshot_json, submitted_at, approved_at, published_at, created_at, updated_at)
VALUES
    ('rel-app-claude-code-210', '100001', '0', 'app-claude-code', 'R-app-claude-code-210', 'ch-prod', '2.1.0', '210', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-birdcoder-120', '100001', '0', 'app-birdcoder', 'R-app-birdcoder-120', 'ch-prod', '1.2.0', '120', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-codex-160', '100001', '0', 'app-codex', 'R-app-codex-160', 'ch-prod', '1.6.0', '160', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-antigravity-100', '100001', '0', 'app-antigravity', 'R-app-antigravity-100', 'ch-prod', '1.0.0', '100', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-opencode-090', '100001', '0', 'app-opencode', 'R-app-opencode-090', 'ch-prod', '0.9.0', '090', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-lovable-280', '100001', '0', 'app-lovable', 'R-app-lovable-280', 'ch-prod', '2.8.0', '280', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-replit-320', '100001', '0', 'app-replit', 'R-app-replit-320', 'ch-prod', '3.2.0', '320', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-devin-240', '100001', '0', 'app-devin', 'R-app-devin-240', 'ch-prod', '2.4.0', '240', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-grok-420', '100001', '0', 'app-grok', 'R-app-grok-420', 'ch-prod', '4.2.0', '420', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-ms-copilot-390', '100001', '0', 'app-ms-copilot', 'R-app-ms-copilot-390', 'ch-prod', '3.9.0', '390', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-character-ai-270', '100001', '0', 'app-character-ai', 'R-app-character-ai-270', 'ch-prod', '2.7.0', '270', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-lechat-180', '100001', '0', 'app-lechat', 'R-app-lechat-180', 'ch-prod', '1.8.0', '180', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-ernie-450', '100001', '0', 'app-ernie', 'R-app-ernie-450', 'ch-prod', '4.5.0', '450', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-sora-200', '100001', '0', 'app-sora', 'R-app-sora-200', 'ch-prod', '2.0.0', '200', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-veo-310', '100001', '0', 'app-veo', 'R-app-veo-310', 'ch-prod', '3.1.0', '310', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-nano-banana-140', '100001', '0', 'app-nano-banana', 'R-app-nano-banana-140', 'ch-prod', '1.4.0', '140', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-heygen-230', '100001', '0', 'app-heygen', 'R-app-heygen-230', 'ch-prod', '2.3.0', '230', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-gamma-190', '100001', '0', 'app-gamma', 'R-app-gamma-190', 'ch-prod', '1.9.0', '190', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-capcut-1250', '100001', '0', 'app-capcut', 'R-app-capcut-1250', 'ch-prod', '12.5.0', '1250', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-canva-840', '100001', '0', 'app-canva', 'R-app-canva-840', 'ch-prod', '8.4.0', '840', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-granola-130', '100001', '0', 'app-granola', 'R-app-granola-130', 'ch-prod', '1.3.0', '130', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-wisprflow-110', '100001', '0', 'app-wisprflow', 'R-app-wisprflow-110', 'ch-prod', '1.1.0', '110', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-meta-ai-250', '100001', '0', 'app-meta-ai', 'R-app-meta-ai-250', 'ch-prod', '2.5.0', '250', '1', 'published', '10.0', 'zh-CN', '{"targets": ["web", "mobile"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-trae-140', '100001', '0', 'app-trae', 'R-app-trae-140', 'ch-prod', '1.4.0', '140', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc", "web"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-cline-380', '100001', '0', 'app-cline', 'R-app-cline-380', 'ch-prod', '3.8.0', '380', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-warp-090', '100001', '0', 'app-warp', 'R-app-warp-090', 'ch-prod', '0.9.0', '090', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-gemini-cli-100', '100001', '0', 'app-gemini-cli', 'R-app-gemini-cli-100', 'ch-prod', '1.0.0', '100', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-openhands-110', '100001', '0', 'app-openhands', 'R-app-openhands-110', 'ch-prod', '1.1.0', '110', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-zed-100', '100001', '0', 'app-zed', 'R-app-zed-100', 'ch-prod', '1.0.0', '100', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-jetbrains-ai-261', '100001', '0', 'app-jetbrains-ai', 'R-app-jetbrains-ai-261', 'ch-prod', '2026.1', '261', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-amazon-q-180', '100001', '0', 'app-amazon-q', 'R-app-amazon-q-180', 'ch-prod', '1.8.0', '180', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-lingma-210', '100001', '0', 'app-lingma', 'R-app-lingma-210', 'ch-prod', '2.1.0', '210', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-codebuddy-150', '100001', '0', 'app-codebuddy', 'R-app-codebuddy-150', 'ch-prod', '1.5.0', '150', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-huggingface-420', '100001', '0', 'app-huggingface', 'R-app-huggingface-420', 'ch-prod', '4.2.0', '420', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-quark-750', '100001', '0', 'app-quark', 'R-app-quark-750', 'ch-prod', '7.5.0', '750', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-poe-310', '100001', '0', 'app-poe', 'R-app-poe-310', 'ch-prod', '3.1.0', '310', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-hunyuan-240', '100001', '0', 'app-hunyuan', 'R-app-hunyuan-240', 'ch-prod', '2.4.0', '240', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-skywork-300', '100001', '0', 'app-skywork', 'R-app-skywork-300', 'ch-prod', '3.0.0', '300', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-freepik-400', '100001', '0', 'app-freepik', 'R-app-freepik-400', 'ch-prod', '4.0.0', '400', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-firefly-520', '100001', '0', 'app-firefly', 'R-app-firefly-520', 'ch-prod', '5.2.0', '520', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-ideogram-300', '100001', '0', 'app-ideogram', 'R-app-ideogram-300', 'ch-prod', '3.0.0', '300', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-pika-220', '100001', '0', 'app-pika', 'R-app-pika-220', 'ch-prod', '2.2.0', '220', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-luma-260', '100001', '0', 'app-luma', 'R-app-luma-260', 'ch-prod', '2.6.0', '260', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('rel-app-otter-470', '100001', '0', 'app-otter', 'R-app-otter-470', 'ch-prod', '4.7.0', '470', '1', 'published', '10.0', 'zh-CN', '{"targets": ["pc"]}', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO NOTHING;

-- Step 5: 分发矩阵。web 为直接打开，桌面三平台出安装包，移动端出扫码位，
-- 小程序仅在确有官方小程序时声明。access_url 是该产品对外入口。
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://claude.com/product/claude-code' WHERE id = 'app-claude-code';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://sdkwork.com/apps/sdkwork-birdcoder' WHERE id = 'app-birdcoder';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://openai.com/codex' WHERE id = 'app-codex';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://antigravity.google' WHERE id = 'app-antigravity';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://opencode.ai' WHERE id = 'app-opencode';
UPDATE appstore_application SET platforms = '["web"]'::jsonb, access_url = 'https://lovable.dev' WHERE id = 'app-lovable';
UPDATE appstore_application SET platforms = '["web","android","ios"]'::jsonb, access_url = 'https://replit.com' WHERE id = 'app-replit';
UPDATE appstore_application SET platforms = '["web"]'::jsonb, access_url = 'https://devin.ai' WHERE id = 'app-devin';
UPDATE appstore_application SET platforms = '["web","android","ios"]'::jsonb, access_url = 'https://grok.com' WHERE id = 'app-grok';
UPDATE appstore_application SET platforms = '["web","windows","android","ios"]'::jsonb, access_url = 'https://copilot.microsoft.com' WHERE id = 'app-ms-copilot';
UPDATE appstore_application SET platforms = '["web","android","ios"]'::jsonb, access_url = 'https://character.ai' WHERE id = 'app-character-ai';
UPDATE appstore_application SET platforms = '["web","android","ios"]'::jsonb, access_url = 'https://chat.mistral.ai' WHERE id = 'app-lechat';
UPDATE appstore_application SET platforms = '["web","android","ios","miniprogram-wechat"]'::jsonb, access_url = 'https://yiyan.baidu.com' WHERE id = 'app-ernie';
UPDATE appstore_application SET platforms = '["web","ios"]'::jsonb, access_url = 'https://sora.com' WHERE id = 'app-sora';
UPDATE appstore_application SET platforms = '["web"]'::jsonb, access_url = 'https://labs.google/flow' WHERE id = 'app-veo';
UPDATE appstore_application SET platforms = '["web","android","ios"]'::jsonb, access_url = 'https://gemini.google.com' WHERE id = 'app-nano-banana';
UPDATE appstore_application SET platforms = '["web"]'::jsonb, access_url = 'https://www.heygen.com' WHERE id = 'app-heygen';
UPDATE appstore_application SET platforms = '["web"]'::jsonb, access_url = 'https://gamma.app' WHERE id = 'app-gamma';
UPDATE appstore_application SET platforms = '["web","windows","macos","android","ios"]'::jsonb, access_url = 'https://www.capcut.com' WHERE id = 'app-capcut';
UPDATE appstore_application SET platforms = '["web","windows","macos","android","ios"]'::jsonb, access_url = 'https://www.canva.com' WHERE id = 'app-canva';
UPDATE appstore_application SET platforms = '["web","windows","macos"]'::jsonb, access_url = 'https://granola.ai' WHERE id = 'app-granola';
UPDATE appstore_application SET platforms = '["windows","macos"]'::jsonb, access_url = 'https://wisprflow.ai' WHERE id = 'app-wisprflow';
UPDATE appstore_application SET platforms = '["web","android","ios"]'::jsonb, access_url = 'https://www.meta.ai' WHERE id = 'app-meta-ai';
UPDATE appstore_application SET platforms = '["web","windows","macos"]'::jsonb, access_url = 'https://www.trae.ai' WHERE id = 'app-trae';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://cline.bot' WHERE id = 'app-cline';
UPDATE appstore_application SET platforms = '["windows","macos","linux"]'::jsonb, access_url = 'https://www.warp.dev' WHERE id = 'app-warp';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://github.com/google-gemini/gemini-cli' WHERE id = 'app-gemini-cli';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://www.all-hands.dev' WHERE id = 'app-openhands';
UPDATE appstore_application SET platforms = '["windows","macos","linux"]'::jsonb, access_url = 'https://zed.dev' WHERE id = 'app-zed';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://www.jetbrains.com/ai/' WHERE id = 'app-jetbrains-ai';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://aws.amazon.com/q/developer/' WHERE id = 'app-amazon-q';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://lingma.aliyun.com' WHERE id = 'app-lingma';
UPDATE appstore_application SET platforms = '["web","windows","macos","linux"]'::jsonb, access_url = 'https://copilot.tencent.com' WHERE id = 'app-codebuddy';
UPDATE appstore_application SET platforms = '["web"]'::jsonb, access_url = 'https://huggingface.co' WHERE id = 'app-huggingface';
UPDATE appstore_application SET platforms = '["web","android","ios"]'::jsonb, access_url = 'https://quark.cn' WHERE id = 'app-quark';
UPDATE appstore_application SET platforms = '["web","android","ios"]'::jsonb, access_url = 'https://poe.com' WHERE id = 'app-poe';
UPDATE appstore_application SET platforms = '["web","android","ios","miniprogram-wechat"]'::jsonb, access_url = 'https://hunyuan.tencent.com' WHERE id = 'app-hunyuan';
UPDATE appstore_application SET platforms = '["web","android","ios"]'::jsonb, access_url = 'https://www.tiangong.cn' WHERE id = 'app-skywork';
UPDATE appstore_application SET platforms = '["web"]'::jsonb, access_url = 'https://www.freepik.com' WHERE id = 'app-freepik';
UPDATE appstore_application SET platforms = '["web"]'::jsonb, access_url = 'https://firefly.adobe.com' WHERE id = 'app-firefly';
UPDATE appstore_application SET platforms = '["web"]'::jsonb, access_url = 'https://ideogram.ai' WHERE id = 'app-ideogram';
UPDATE appstore_application SET platforms = '["web"]'::jsonb, access_url = 'https://pika.art' WHERE id = 'app-pika';
UPDATE appstore_application SET platforms = '["web","ios"]'::jsonb, access_url = 'https://lumalabs.ai/dream-machine' WHERE id = 'app-luma';
UPDATE appstore_application SET platforms = '["web","android","ios"]'::jsonb, access_url = 'https://otter.ai' WHERE id = 'app-otter';

-- Step 6: 旗舰应用排序位。搜索联想与编辑排序按 featured_score 降序，
-- 这里把 2026 年的头部产品排到既有目录之前。
UPDATE appstore_application_listing
SET featured_score = v.score, updated_at = CURRENT_TIMESTAMP
FROM (
    VALUES
    ('app-chatgpt', 100),
    ('app-claude', 99),
    ('app-gemini', 98),
    ('app-deepseek', 97),
    ('app-cursor', 96),
    ('app-perplexity', 95),
    ('app-qwen', 94),
    ('app-doubao', 93),
    ('app-kimi', 92),
    ('app-yuanbao', 91),
    ('app-copilot', 90),
    ('app-midjourney', 89),
    ('app-manus', 88),
    ('app-notebooklm', 86),
    ('app-suno', 85),
    ('app-runway', 84),
    ('app-kling', 83),
    ('app-jimeng', 82),
    ('app-coze', 80),
    ('app-v0', 79),
    ('app-bolt', 78),
    ('app-windsurf', 77),
    ('app-elevenlabs', 76),
    ('app-metaso', 74),
    ('app-meta-ai', 87),
    ('app-trae', 86),
    ('app-cline', 89),
    ('app-warp', 83),
    ('app-gemini-cli', 81),
    ('app-openhands', 79),
    ('app-zed', 78),
    ('app-jetbrains-ai', 80),
    ('app-amazon-q', 74),
    ('app-lingma', 83),
    ('app-codebuddy', 79),
    ('app-huggingface', 86),
    ('app-quark', 88),
    ('app-poe', 82),
    ('app-hunyuan', 86),
    ('app-skywork', 78),
    ('app-freepik', 85),
    ('app-firefly', 84),
    ('app-ideogram', 80),
    ('app-pika', 77),
    ('app-luma', 76),
    ('app-otter', 75)
) AS v(id, score)
WHERE appstore_application_listing.id = v.id
  AND appstore_application_listing.tenant_id = '100001';

-- AI-first editorial rule: a curated catalog listing outside the AI taxonomy can
-- never outrank an AI application. The ladder above keeps every AI application at
-- 74 or higher, so capping non-AI rows at 60 guarantees the separation without
-- rewriting the rows 005 owns.
UPDATE appstore_application_listing
SET featured_score = LEAST(featured_score, 60), updated_at = CURRENT_TIMESTAMP
WHERE tenant_id = '100001'
  AND primary_category_id IS NOT NULL
  AND primary_category_id <> ''
  AND primary_category_id NOT LIKE 'cat-ai-%';

-- Step 7: 首页精选位。catalog home 按 starts_at DESC 取精选位，因此最近
-- 开始的 slot 就是首屏第一张卡片；用 1 分钟递减的显式时间窗固定顺序。
INSERT INTO appstore_catalog_featured_slot
    (id, tenant_id, slot_code, listing_id, slot_status, audience_scope, platform_scope, region_scope_json, starts_at, ends_at, created_at, updated_at)
VALUES
    ('slot-home-hero', '100001', 'slot-home-hero', 'app-chatgpt', 'active', 'public', 'ALL', '[]', (CURRENT_TIMESTAMP - INTERVAL '1 minute'), (CURRENT_TIMESTAMP + INTERVAL '90 days'), CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('slot-home-ai-coding', '100001', 'slot-home-ai-coding', 'app-claude-code', 'active', 'public', 'ALL', '[]', (CURRENT_TIMESTAMP - INTERVAL '2 minutes'), (CURRENT_TIMESTAMP + INTERVAL '90 days'), CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('slot-home-agent-coding', '100001', 'slot-home-agent-coding', 'app-birdcoder', 'active', 'public', 'ALL', '[]', (CURRENT_TIMESTAMP - INTERVAL '3 minutes'), (CURRENT_TIMESTAMP + INTERVAL '90 days'), CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('slot-home-creative', '100001', 'slot-home-creative', 'app-sora', 'active', 'public', 'ALL', '[]', (CURRENT_TIMESTAMP - INTERVAL '4 minutes'), (CURRENT_TIMESTAMP + INTERVAL '90 days'), CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('slot-home-ai-assistant', '100001', 'slot-home-ai-assistant', 'app-grok', 'active', 'public', 'ALL', '[]', (CURRENT_TIMESTAMP - INTERVAL '5 minutes'), (CURRENT_TIMESTAMP + INTERVAL '90 days'), CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('slot-home-dev-tools', '100001', 'slot-home-dev-tools', 'app-cursor', 'active', 'public', 'ALL', '[]', (CURRENT_TIMESTAMP - INTERVAL '6 minutes'), (CURRENT_TIMESTAMP + INTERVAL '90 days'), CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO UPDATE SET
    slot_code = EXCLUDED.slot_code,
    listing_id = EXCLUDED.listing_id,
    slot_status = EXCLUDED.slot_status,
    audience_scope = EXCLUDED.audience_scope,
    platform_scope = EXCLUDED.platform_scope,
    region_scope_json = EXCLUDED.region_scope_json,
    starts_at = EXCLUDED.starts_at,
    ends_at = EXCLUDED.ends_at,
    updated_at = EXCLUDED.updated_at;

-- Step 8: 编辑合集「爆火 AI 应用」。合集按 id 升序读取，`col-0-hot-ai` 排在
-- `col-1` 之前，因此首页次级推荐直接取到这一组应用。
INSERT INTO appstore_catalog_collection
    (id, tenant_id, collection_code, collection_type, collection_status, audience_scope, sort_order, cover_media_resource_id, starts_at, ends_at, created_at, updated_at)
VALUES
    ('col-0-hot-ai', '100001', 'hot-ai-now', 'editorial', 'published', 'public', 0, 'mr-col-hot-ai-now-cover', CURRENT_TIMESTAMP, NULL, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO UPDATE SET
    collection_code = EXCLUDED.collection_code,
    collection_status = EXCLUDED.collection_status,
    audience_scope = EXCLUDED.audience_scope,
    sort_order = EXCLUDED.sort_order,
    cover_media_resource_id = EXCLUDED.cover_media_resource_id,
    updated_at = EXCLUDED.updated_at;

INSERT INTO appstore_catalog_collection_item
    (id, tenant_id, collection_id, listing_id, sort_order, highlight_json, starts_at, ends_at, created_at)
VALUES
    ('ci-col-0-app-chatgpt', '100001', 'col-0-hot-ai', 'app-chatgpt', 1, '{"badge":"全球第一","reason":"ChatGPT 仍是访问量最大的通用 AI 助手"}', CURRENT_TIMESTAMP, NULL, CURRENT_TIMESTAMP),
    ('ci-col-0-app-claude-code', '100001', 'col-0-hot-ai', 'app-claude-code', 2, '{"badge":"编程 Agent 榜首","reason":"Claude Code 在 2026 开发者调查中用量第一"}', CURRENT_TIMESTAMP, NULL, CURRENT_TIMESTAMP),
    ('ci-col-0-app-birdcoder', '100001', 'col-0-hot-ai', 'app-birdcoder', 3, '{"badge":"平台旗舰","reason":"Birdcoder 把 AI 编程工作台做进桌面与浏览器"}', CURRENT_TIMESTAMP, NULL, CURRENT_TIMESTAMP),
    ('ci-col-0-app-cursor', '100001', 'col-0-hot-ai', 'app-cursor', 4, '{"badge":"AI 原生 IDE","reason":"Cursor 的云 Agent 与并行子任务"}', CURRENT_TIMESTAMP, NULL, CURRENT_TIMESTAMP),
    ('ci-col-0-app-gemini', '100001', 'col-0-hot-ai', 'app-gemini', 5, '{"badge":"多模态首选","reason":"Gemini 与 Workspace 全链路打通"}', CURRENT_TIMESTAMP, NULL, CURRENT_TIMESTAMP),
    ('ci-col-0-app-deepseek', '100001', 'col-0-hot-ai', 'app-deepseek', 6, '{"badge":"开源推理","reason":"DeepSeek 的推理与开源权重路线"}', CURRENT_TIMESTAMP, NULL, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO UPDATE SET
    collection_id = EXCLUDED.collection_id,
    listing_id = EXCLUDED.listing_id,
    sort_order = EXCLUDED.sort_order,
    highlight_json = EXCLUDED.highlight_json;

-- Step 9: 榜单快照。商店按 (chart_code, locale, platform) 取最新 snapshot_date，
-- 2026-12-13 这一期把爆火 AI 应用排到榜首。
INSERT INTO appstore_catalog_chart_snapshot
    (id, tenant_id, chart_code, snapshot_date, locale, platform_scope, ranking_json, generated_at, created_at)
VALUES
    ('chart-top-20261213', '100001', 'top', '2026-12-13', 'zh-CN', 'ALL', '[{"rank": 1, "listingId": "app-chatgpt", "metricKind": "installs", "metricValue": 214000}, {"rank": 2, "listingId": "app-claude-code", "metricKind": "installs", "metricValue": 205000}, {"rank": 3, "listingId": "app-gemini", "metricKind": "installs", "metricValue": 196000}, {"rank": 4, "listingId": "app-grok", "metricKind": "installs", "metricValue": 184000}, {"rank": 5, "listingId": "app-claude", "metricKind": "installs", "metricValue": 178000}, {"rank": 6, "listingId": "app-deepseek", "metricKind": "installs", "metricValue": 171000}, {"rank": 7, "listingId": "app-birdcoder", "metricKind": "installs", "metricValue": 165000}, {"rank": 8, "listingId": "app-cursor", "metricKind": "installs", "metricValue": 158000}, {"rank": 9, "listingId": "app-doubao", "metricKind": "installs", "metricValue": 149000}, {"rank": 10, "listingId": "app-qwen", "metricKind": "installs", "metricValue": 142000}, {"rank": 11, "listingId": "app-codex", "metricKind": "installs", "metricValue": 136000}, {"rank": 12, "listingId": "app-kimi", "metricKind": "installs", "metricValue": 129000}, {"rank": 13, "listingId": "app-perplexity", "metricKind": "installs", "metricValue": 122000}, {"rank": 14, "listingId": "app-lovable", "metricKind": "installs", "metricValue": 116000}, {"rank": 15, "listingId": "app-sora", "metricKind": "installs", "metricValue": 110000}, {"rank": 16, "listingId": "app-copilot", "metricKind": "installs", "metricValue": 104000}, {"rank": 17, "listingId": "app-yuanbao", "metricKind": "installs", "metricValue": 98000}, {"rank": 18, "listingId": "app-antigravity", "metricKind": "installs", "metricValue": 92000}, {"rank": 19, "listingId": "app-ms-copilot", "metricKind": "installs", "metricValue": 87000}, {"rank": 20, "listingId": "app-replit", "metricKind": "installs", "metricValue": 82000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-free-20261213', '100001', 'free', '2026-12-13', 'zh-CN', 'ALL', '[{"rank": 1, "listingId": "app-chatgpt", "metricKind": "installs", "metricValue": 214000}, {"rank": 2, "listingId": "app-gemini", "metricKind": "installs", "metricValue": 196000}, {"rank": 3, "listingId": "app-grok", "metricKind": "installs", "metricValue": 184000}, {"rank": 4, "listingId": "app-deepseek", "metricKind": "installs", "metricValue": 171000}, {"rank": 5, "listingId": "app-birdcoder", "metricKind": "installs", "metricValue": 165000}, {"rank": 6, "listingId": "app-doubao", "metricKind": "installs", "metricValue": 149000}, {"rank": 7, "listingId": "app-qwen", "metricKind": "installs", "metricValue": 142000}, {"rank": 8, "listingId": "app-kimi", "metricKind": "installs", "metricValue": 129000}, {"rank": 9, "listingId": "app-perplexity", "metricKind": "installs", "metricValue": 122000}, {"rank": 10, "listingId": "app-yuanbao", "metricKind": "installs", "metricValue": 98000}, {"rank": 11, "listingId": "app-antigravity", "metricKind": "installs", "metricValue": 92000}, {"rank": 12, "listingId": "app-opencode", "metricKind": "installs", "metricValue": 87000}, {"rank": 13, "listingId": "app-ernie", "metricKind": "installs", "metricValue": 76000}, {"rank": 14, "listingId": "app-character-ai", "metricKind": "installs", "metricValue": 71000}, {"rank": 15, "listingId": "app-nano-banana", "metricKind": "installs", "metricValue": 66000}, {"rank": 16, "listingId": "app-capcut", "metricKind": "installs", "metricValue": 61000}, {"rank": 17, "listingId": "app-ms-copilot", "metricKind": "installs", "metricValue": 57000}, {"rank": 18, "listingId": "app-notebooklm", "metricKind": "installs", "metricValue": 56000}, {"rank": 19, "listingId": "app-lechat", "metricKind": "installs", "metricValue": 51000}, {"rank": 20, "listingId": "app-metaso", "metricKind": "installs", "metricValue": 46000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-paid-20261213', '100001', 'paid', '2026-12-13', 'zh-CN', 'ALL', '[{"rank": 1, "listingId": "app-midjourney", "metricKind": "installs", "metricValue": 118000}, {"rank": 2, "listingId": "game-mobile-mc", "metricKind": "installs", "metricValue": 110000}, {"rank": 3, "listingId": "app-copilot", "metricKind": "installs", "metricValue": 104000}, {"rank": 4, "listingId": "app-runway", "metricKind": "installs", "metricValue": 96000}, {"rank": 5, "listingId": "app-veo", "metricKind": "installs", "metricValue": 42000}, {"rank": 6, "listingId": "app-rag-knowledge", "metricKind": "installs", "metricValue": 33000}, {"rank": 7, "listingId": "app-devin", "metricKind": "installs", "metricValue": 16000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-top-20261213-en', '100001', 'top', '2026-12-13', 'en-US', 'ALL', '[{"rank": 1, "listingId": "app-chatgpt", "metricKind": "installs", "metricValue": 214000}, {"rank": 2, "listingId": "app-claude-code", "metricKind": "installs", "metricValue": 205000}, {"rank": 3, "listingId": "app-gemini", "metricKind": "installs", "metricValue": 196000}, {"rank": 4, "listingId": "app-grok", "metricKind": "installs", "metricValue": 184000}, {"rank": 5, "listingId": "app-claude", "metricKind": "installs", "metricValue": 178000}, {"rank": 6, "listingId": "app-deepseek", "metricKind": "installs", "metricValue": 171000}, {"rank": 7, "listingId": "app-birdcoder", "metricKind": "installs", "metricValue": 165000}, {"rank": 8, "listingId": "app-cursor", "metricKind": "installs", "metricValue": 158000}, {"rank": 9, "listingId": "app-doubao", "metricKind": "installs", "metricValue": 149000}, {"rank": 10, "listingId": "app-qwen", "metricKind": "installs", "metricValue": 142000}, {"rank": 11, "listingId": "app-codex", "metricKind": "installs", "metricValue": 136000}, {"rank": 12, "listingId": "app-kimi", "metricKind": "installs", "metricValue": 129000}, {"rank": 13, "listingId": "app-perplexity", "metricKind": "installs", "metricValue": 122000}, {"rank": 14, "listingId": "app-lovable", "metricKind": "installs", "metricValue": 116000}, {"rank": 15, "listingId": "app-sora", "metricKind": "installs", "metricValue": 110000}, {"rank": 16, "listingId": "app-copilot", "metricKind": "installs", "metricValue": 104000}, {"rank": 17, "listingId": "app-yuanbao", "metricKind": "installs", "metricValue": 98000}, {"rank": 18, "listingId": "app-antigravity", "metricKind": "installs", "metricValue": 92000}, {"rank": 19, "listingId": "app-ms-copilot", "metricKind": "installs", "metricValue": 87000}, {"rank": 20, "listingId": "app-replit", "metricKind": "installs", "metricValue": 82000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-free-20261213-en', '100001', 'free', '2026-12-13', 'en-US', 'ALL', '[{"rank": 1, "listingId": "app-chatgpt", "metricKind": "installs", "metricValue": 214000}, {"rank": 2, "listingId": "app-gemini", "metricKind": "installs", "metricValue": 196000}, {"rank": 3, "listingId": "app-grok", "metricKind": "installs", "metricValue": 184000}, {"rank": 4, "listingId": "app-deepseek", "metricKind": "installs", "metricValue": 171000}, {"rank": 5, "listingId": "app-birdcoder", "metricKind": "installs", "metricValue": 165000}, {"rank": 6, "listingId": "app-perplexity", "metricKind": "installs", "metricValue": 122000}, {"rank": 7, "listingId": "app-lovable", "metricKind": "installs", "metricValue": 116000}, {"rank": 8, "listingId": "app-sora", "metricKind": "installs", "metricValue": 110000}, {"rank": 9, "listingId": "app-antigravity", "metricKind": "installs", "metricValue": 92000}, {"rank": 10, "listingId": "app-opencode", "metricKind": "installs", "metricValue": 87000}, {"rank": 11, "listingId": "app-ms-copilot", "metricKind": "installs", "metricValue": 76000}, {"rank": 12, "listingId": "app-character-ai", "metricKind": "installs", "metricValue": 71000}, {"rank": 13, "listingId": "app-nano-banana", "metricKind": "installs", "metricValue": 66000}, {"rank": 14, "listingId": "app-capcut", "metricKind": "installs", "metricValue": 61000}, {"rank": 15, "listingId": "app-canva", "metricKind": "installs", "metricValue": 57000}, {"rank": 16, "listingId": "app-notebooklm", "metricKind": "installs", "metricValue": 56000}, {"rank": 17, "listingId": "app-lechat", "metricKind": "installs", "metricValue": 51000}, {"rank": 18, "listingId": "app-gamma", "metricKind": "installs", "metricValue": 33000}, {"rank": 19, "listingId": "app-granola", "metricKind": "installs", "metricValue": 19000}, {"rank": 20, "listingId": "app-wisprflow", "metricKind": "installs", "metricValue": 15000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-paid-20261213-en', '100001', 'paid', '2026-12-13', 'en-US', 'ALL', '[{"rank": 1, "listingId": "app-midjourney", "metricKind": "installs", "metricValue": 118000}, {"rank": 2, "listingId": "game-mobile-mc", "metricKind": "installs", "metricValue": 110000}, {"rank": 3, "listingId": "app-copilot", "metricKind": "installs", "metricValue": 104000}, {"rank": 4, "listingId": "app-runway", "metricKind": "installs", "metricValue": 96000}, {"rank": 5, "listingId": "app-veo", "metricKind": "installs", "metricValue": 42000}, {"rank": 6, "listingId": "app-rag-knowledge", "metricKind": "installs", "metricValue": 33000}, {"rank": 7, "listingId": "app-devin", "metricKind": "installs", "metricValue": 16000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-top-20261220', '100001', 'top', '2026-12-20', 'zh-CN', 'ALL', '[{"rank": 1, "listingId": "app-chatgpt", "metricKind": "installs", "metricValue": 268000}, {"rank": 2, "listingId": "app-claude-code", "metricKind": "installs", "metricValue": 254000}, {"rank": 3, "listingId": "app-gemini", "metricKind": "installs", "metricValue": 241000}, {"rank": 4, "listingId": "app-grok", "metricKind": "installs", "metricValue": 228000}, {"rank": 5, "listingId": "app-claude", "metricKind": "installs", "metricValue": 216000}, {"rank": 6, "listingId": "app-quark", "metricKind": "installs", "metricValue": 209000}, {"rank": 7, "listingId": "app-deepseek", "metricKind": "installs", "metricValue": 202000}, {"rank": 8, "listingId": "app-birdcoder", "metricKind": "installs", "metricValue": 196000}, {"rank": 9, "listingId": "app-cursor", "metricKind": "installs", "metricValue": 189000}, {"rank": 10, "listingId": "app-doubao", "metricKind": "installs", "metricValue": 182000}, {"rank": 11, "listingId": "app-qwen", "metricKind": "installs", "metricValue": 176000}, {"rank": 12, "listingId": "app-codex", "metricKind": "installs", "metricValue": 170000}, {"rank": 13, "listingId": "app-kimi", "metricKind": "installs", "metricValue": 164000}, {"rank": 14, "listingId": "app-perplexity", "metricKind": "installs", "metricValue": 158000}, {"rank": 15, "listingId": "app-lovable", "metricKind": "installs", "metricValue": 152000}, {"rank": 16, "listingId": "app-yuanbao", "metricKind": "installs", "metricValue": 146000}, {"rank": 17, "listingId": "app-sora", "metricKind": "installs", "metricValue": 140000}, {"rank": 18, "listingId": "app-copilot", "metricKind": "installs", "metricValue": 134000}, {"rank": 19, "listingId": "app-huggingface", "metricKind": "installs", "metricValue": 128000}, {"rank": 20, "listingId": "app-poe", "metricKind": "installs", "metricValue": 122000}, {"rank": 21, "listingId": "app-antigravity", "metricKind": "installs", "metricValue": 116000}, {"rank": 22, "listingId": "app-ms-copilot", "metricKind": "installs", "metricValue": 110000}, {"rank": 23, "listingId": "app-cline", "metricKind": "installs", "metricValue": 104000}, {"rank": 24, "listingId": "app-freepik", "metricKind": "installs", "metricValue": 98000}, {"rank": 25, "listingId": "app-otter", "metricKind": "installs", "metricValue": 92000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-free-20261220', '100001', 'free', '2026-12-20', 'zh-CN', 'ALL', '[{"rank": 1, "listingId": "app-chatgpt", "metricKind": "installs", "metricValue": 268000}, {"rank": 2, "listingId": "app-gemini", "metricKind": "installs", "metricValue": 241000}, {"rank": 3, "listingId": "app-grok", "metricKind": "installs", "metricValue": 228000}, {"rank": 4, "listingId": "app-quark", "metricKind": "installs", "metricValue": 209000}, {"rank": 5, "listingId": "app-deepseek", "metricKind": "installs", "metricValue": 202000}, {"rank": 6, "listingId": "app-birdcoder", "metricKind": "installs", "metricValue": 196000}, {"rank": 7, "listingId": "app-doubao", "metricKind": "installs", "metricValue": 182000}, {"rank": 8, "listingId": "app-qwen", "metricKind": "installs", "metricValue": 176000}, {"rank": 9, "listingId": "app-kimi", "metricKind": "installs", "metricValue": 164000}, {"rank": 10, "listingId": "app-yuanbao", "metricKind": "installs", "metricValue": 146000}, {"rank": 11, "listingId": "app-huggingface", "metricKind": "installs", "metricValue": 128000}, {"rank": 12, "listingId": "app-poe", "metricKind": "installs", "metricValue": 122000}, {"rank": 13, "listingId": "app-antigravity", "metricKind": "installs", "metricValue": 116000}, {"rank": 14, "listingId": "app-opencode", "metricKind": "installs", "metricValue": 108000}, {"rank": 15, "listingId": "app-cline", "metricKind": "installs", "metricValue": 104000}, {"rank": 16, "listingId": "app-gemini-cli", "metricKind": "installs", "metricValue": 98000}, {"rank": 17, "listingId": "app-openhands", "metricKind": "installs", "metricValue": 92000}, {"rank": 18, "listingId": "app-zed", "metricKind": "installs", "metricValue": 86000}, {"rank": 19, "listingId": "app-hunyuan", "metricKind": "installs", "metricValue": 80000}, {"rank": 20, "listingId": "app-lingma", "metricKind": "installs", "metricValue": 74000}, {"rank": 21, "listingId": "app-codebuddy", "metricKind": "installs", "metricValue": 70000}, {"rank": 22, "listingId": "app-skywork", "metricKind": "installs", "metricValue": 66000}, {"rank": 23, "listingId": "app-ernie", "metricKind": "installs", "metricValue": 62000}, {"rank": 24, "listingId": "app-character-ai", "metricKind": "installs", "metricValue": 58000}, {"rank": 25, "listingId": "app-nano-banana", "metricKind": "installs", "metricValue": 54000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-paid-20261220', '100001', 'paid', '2026-12-20', 'zh-CN', 'ALL', '[{"rank": 1, "listingId": "app-midjourney", "metricKind": "installs", "metricValue": 132000}, {"rank": 2, "listingId": "app-copilot", "metricKind": "installs", "metricValue": 118000}, {"rank": 3, "listingId": "app-runway", "metricKind": "installs", "metricValue": 104000}, {"rank": 4, "listingId": "app-veo", "metricKind": "installs", "metricValue": 96000}, {"rank": 5, "listingId": "app-devin", "metricKind": "installs", "metricValue": 16000}, {"rank": 6, "listingId": "app-rag-knowledge", "metricKind": "installs", "metricValue": 12000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-top-20261220-en', '100001', 'top', '2026-12-20', 'en-US', 'ALL', '[{"rank": 1, "listingId": "app-chatgpt", "metricKind": "installs", "metricValue": 268000}, {"rank": 2, "listingId": "app-claude-code", "metricKind": "installs", "metricValue": 254000}, {"rank": 3, "listingId": "app-gemini", "metricKind": "installs", "metricValue": 241000}, {"rank": 4, "listingId": "app-grok", "metricKind": "installs", "metricValue": 228000}, {"rank": 5, "listingId": "app-claude", "metricKind": "installs", "metricValue": 216000}, {"rank": 6, "listingId": "app-quark", "metricKind": "installs", "metricValue": 209000}, {"rank": 7, "listingId": "app-deepseek", "metricKind": "installs", "metricValue": 202000}, {"rank": 8, "listingId": "app-birdcoder", "metricKind": "installs", "metricValue": 196000}, {"rank": 9, "listingId": "app-cursor", "metricKind": "installs", "metricValue": 189000}, {"rank": 10, "listingId": "app-doubao", "metricKind": "installs", "metricValue": 182000}, {"rank": 11, "listingId": "app-qwen", "metricKind": "installs", "metricValue": 176000}, {"rank": 12, "listingId": "app-codex", "metricKind": "installs", "metricValue": 170000}, {"rank": 13, "listingId": "app-kimi", "metricKind": "installs", "metricValue": 164000}, {"rank": 14, "listingId": "app-perplexity", "metricKind": "installs", "metricValue": 158000}, {"rank": 15, "listingId": "app-lovable", "metricKind": "installs", "metricValue": 152000}, {"rank": 16, "listingId": "app-yuanbao", "metricKind": "installs", "metricValue": 146000}, {"rank": 17, "listingId": "app-sora", "metricKind": "installs", "metricValue": 140000}, {"rank": 18, "listingId": "app-copilot", "metricKind": "installs", "metricValue": 134000}, {"rank": 19, "listingId": "app-huggingface", "metricKind": "installs", "metricValue": 128000}, {"rank": 20, "listingId": "app-poe", "metricKind": "installs", "metricValue": 122000}, {"rank": 21, "listingId": "app-antigravity", "metricKind": "installs", "metricValue": 116000}, {"rank": 22, "listingId": "app-ms-copilot", "metricKind": "installs", "metricValue": 110000}, {"rank": 23, "listingId": "app-cline", "metricKind": "installs", "metricValue": 104000}, {"rank": 24, "listingId": "app-freepik", "metricKind": "installs", "metricValue": 98000}, {"rank": 25, "listingId": "app-otter", "metricKind": "installs", "metricValue": 92000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-free-20261220-en', '100001', 'free', '2026-12-20', 'en-US', 'ALL', '[{"rank": 1, "listingId": "app-chatgpt", "metricKind": "installs", "metricValue": 268000}, {"rank": 2, "listingId": "app-gemini", "metricKind": "installs", "metricValue": 241000}, {"rank": 3, "listingId": "app-grok", "metricKind": "installs", "metricValue": 228000}, {"rank": 4, "listingId": "app-quark", "metricKind": "installs", "metricValue": 209000}, {"rank": 5, "listingId": "app-deepseek", "metricKind": "installs", "metricValue": 202000}, {"rank": 6, "listingId": "app-birdcoder", "metricKind": "installs", "metricValue": 196000}, {"rank": 7, "listingId": "app-doubao", "metricKind": "installs", "metricValue": 182000}, {"rank": 8, "listingId": "app-qwen", "metricKind": "installs", "metricValue": 176000}, {"rank": 9, "listingId": "app-kimi", "metricKind": "installs", "metricValue": 164000}, {"rank": 10, "listingId": "app-yuanbao", "metricKind": "installs", "metricValue": 146000}, {"rank": 11, "listingId": "app-huggingface", "metricKind": "installs", "metricValue": 128000}, {"rank": 12, "listingId": "app-poe", "metricKind": "installs", "metricValue": 122000}, {"rank": 13, "listingId": "app-antigravity", "metricKind": "installs", "metricValue": 116000}, {"rank": 14, "listingId": "app-opencode", "metricKind": "installs", "metricValue": 108000}, {"rank": 15, "listingId": "app-cline", "metricKind": "installs", "metricValue": 104000}, {"rank": 16, "listingId": "app-gemini-cli", "metricKind": "installs", "metricValue": 98000}, {"rank": 17, "listingId": "app-openhands", "metricKind": "installs", "metricValue": 92000}, {"rank": 18, "listingId": "app-zed", "metricKind": "installs", "metricValue": 86000}, {"rank": 19, "listingId": "app-hunyuan", "metricKind": "installs", "metricValue": 80000}, {"rank": 20, "listingId": "app-lingma", "metricKind": "installs", "metricValue": 74000}, {"rank": 21, "listingId": "app-codebuddy", "metricKind": "installs", "metricValue": 70000}, {"rank": 22, "listingId": "app-skywork", "metricKind": "installs", "metricValue": 66000}, {"rank": 23, "listingId": "app-ernie", "metricKind": "installs", "metricValue": 62000}, {"rank": 24, "listingId": "app-character-ai", "metricKind": "installs", "metricValue": 58000}, {"rank": 25, "listingId": "app-nano-banana", "metricKind": "installs", "metricValue": 54000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('chart-paid-20261220-en', '100001', 'paid', '2026-12-20', 'en-US', 'ALL', '[{"rank": 1, "listingId": "app-midjourney", "metricKind": "installs", "metricValue": 132000}, {"rank": 2, "listingId": "app-copilot", "metricKind": "installs", "metricValue": 118000}, {"rank": 3, "listingId": "app-runway", "metricKind": "installs", "metricValue": 104000}, {"rank": 4, "listingId": "app-veo", "metricKind": "installs", "metricValue": 96000}, {"rank": 5, "listingId": "app-devin", "metricKind": "installs", "metricValue": 16000}, {"rank": 6, "listingId": "app-rag-knowledge", "metricKind": "installs", "metricValue": 12000}]', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO NOTHING;

COMMIT;
