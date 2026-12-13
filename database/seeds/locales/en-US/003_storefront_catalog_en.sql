-- en-US editorial catalog localizations and trending terms (tenant 100001).

INSERT INTO appstore_catalog_collection_localization
    (id, tenant_id, collection_id, locale, display_name, description, created_at, updated_at)
VALUES
    ('loc-col-0-en', '100001', 'col-0-hot-ai', 'en-US', 'Hottest AI Apps: What Everyone Uses Now', 'ChatGPT, Claude Code, Birdcoder, Cursor and the AI apps that defined 2026', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-col-1-en', '100001', 'col-1', 'en-US', 'Weekly Picks: AI Productivity Revolution', 'Editor picks for AI productivity apps', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-col-2-en', '100001', 'col-2', 'en-US', 'AI Coding & Agent Essentials', 'Tools that boost engineering efficiency from editors to agents', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-col-3-en', '100001', 'col-3', 'en-US', 'AI Creative & Multimedia Reimagined', 'AI image, music, and video creation', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-col-4-en', '100001', 'col-4', 'en-US', 'Board & Card Game Hall', 'Landlord, mahjong, xiangqi, and other classics', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('loc-col-5-en', '100001', 'col-5', 'en-US', 'Office Essentials for Efficient Teams', 'Feishu, DingTalk, Tencent Meeting, and collaboration suites', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO UPDATE SET
    display_name = EXCLUDED.display_name,
    description = EXCLUDED.description,
    updated_at = EXCLUDED.updated_at;

INSERT INTO appstore_catalog_trending_term
    (id, tenant_id, term, locale, rank, score, snapshot_date, created_at, updated_at)
VALUES
    ('trend-1-en', '100001', 'ChatGPT', 'en-US', 1, 100.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-2-en', '100001', 'Claude Code', 'en-US', 2, 96.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-3-en', '100001', 'Gemini', 'en-US', 3, 93.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-4-en', '100001', 'Grok', 'en-US', 4, 89.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-5-en', '100001', 'Birdcoder', 'en-US', 5, 86.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-6-en', '100001', 'DeepSeek', 'en-US', 6, 82.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-7-en', '100001', 'Cursor', 'en-US', 7, 79.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-8-en', '100001', 'Sora', 'en-US', 8, 75.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-9-en', '100001', 'Perplexity', 'en-US', 9, 72.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-10-en', '100001', 'GitHub Copilot', 'en-US', 10, 68.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-11-en', '100001', 'Character.AI', 'en-US', 11, 65.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-12-en', '100001', 'Lovable', 'en-US', 12, 61.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-13-en', '100001', 'CapCut', 'en-US', 13, 58.0, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP),
    ('trend-14-en', '100001', 'Canva AI', 'en-US', 14, 54.5, '2026-12-13', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
ON CONFLICT (id) DO UPDATE SET
    term = EXCLUDED.term,
    rank = EXCLUDED.rank,
    score = EXCLUDED.score,
    snapshot_date = EXCLUDED.snapshot_date,
    updated_at = EXCLUDED.updated_at;
