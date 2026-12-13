-- zh-CN editorial catalog localizations and trending terms (tenant 100001).

INSERT INTO appstore_catalog_collection_localization
    (id, tenant_id, collection_id, locale, display_name, description, created_at, updated_at)
VALUES
    ('loc-col-0', '100001', 'col-0-hot-ai', 'zh-CN', '爆火 AI 应用 - 现在全民都在用', 'ChatGPT、Claude Code、Birdcoder、Cursor 等 2026 年最火的 AI 应用', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-col-1', '100001', 'col-1', 'zh-CN', '本期精选 - AI 生产力革命', '编辑部精选的 AI 生产力应用', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-col-2', '100001', 'col-2', 'zh-CN', 'AI 编程与 Agent 神器 - 从编辑器到智能体', '全面提升研发效率的 AI 工具', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-col-3', '100001', 'col-3', 'zh-CN', 'AI 创意与多媒体重构 - 灵感无限', 'AI 图像、音乐与视频创作', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-col-4', '100001', 'col-4', 'zh-CN', '棋牌游戏大厅 - 经典棋牌一网打尽', '斗地主、麻将、象棋等经典棋牌', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-col-5', '100001', 'col-5', 'zh-CN', '办公精选 - 高效团队都在用', '飞书、钉钉、腾讯会议等办公协同套件', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO UPDATE SET
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    updated_at = EXCLUDED.updated_at;

INSERT INTO appstore_catalog_trending_term
    (id, tenant_id, term, locale, rank, score, snapshot_date, created_at, updated_at)
VALUES
    ('trend-1', '100001', 'ChatGPT', 'zh-CN', 1, 100.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-2', '100001', 'Claude Code', 'zh-CN', 2, 96.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-3', '100001', 'Birdcoder', 'zh-CN', 3, 93.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-4', '100001', 'Gemini', 'zh-CN', 4, 89.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-5', '100001', 'DeepSeek', 'zh-CN', 5, 86.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-6', '100001', 'Grok', 'zh-CN', 6, 82.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-7', '100001', 'Cursor', 'zh-CN', 7, 79.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-8', '100001', '豆包', 'zh-CN', 8, 75.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-9', '100001', '千问 AI', 'zh-CN', 9, 72.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-10', '100001', 'Sora', 'zh-CN', 10, 68.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-11', '100001', 'Kimi 智能助手', 'zh-CN', 11, 65.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-12', '100001', '即梦 AI', 'zh-CN', 12, 61.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-13', '100001', '可灵 AI', 'zh-CN', 13, 58.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-14', '100001', 'Perplexity', 'zh-CN', 14, 54.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO UPDATE SET
    term = EXCLUDED.term,
    rank = EXCLUDED.rank,
    score = EXCLUDED.score,
    snapshot_date = EXCLUDED.snapshot_date,
    updated_at = EXCLUDED.updated_at;
