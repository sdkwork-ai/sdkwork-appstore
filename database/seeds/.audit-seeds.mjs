import fs from 'node:fs';
import path from 'node:path';

const categoriesOnly = process.argv.includes('--categories-only');
const root = path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1'));
const read = (p) =>
  fs
    .readFileSync(path.join(root, p), 'utf8')
    // Locale-set checksums describe the committed (LF) content; a Windows
    // working tree is CRLF because of core.autocrlf.
    .replaceAll('\r\n', '\n');

/**
 * Listing ids of one seed file. The marker carries the trailing newline so the
 * `appstore_application_listing_media` insert (which shares the prefix) never
 * matches, and the block stops at its `ON CONFLICT` clause so localization and
 * media rows are never mistaken for listings.
 */
function listingIdsFrom005(sql) {
  const marker = 'INSERT INTO appstore_application_listing\n';
  const start = sql.indexOf(marker);
  if (start < 0) {
    return new Set();
  }
  const rest = sql.slice(start + marker.length);
  const end = rest.indexOf('ON CONFLICT');
  const block = end >= 0 ? rest.slice(0, end) : rest;
  return new Set([...block.matchAll(/\('([^']+)',\s*'100001'/g)].map((m) => m[1]));
}

function listingIdsFromLocalization(sql) {
  return new Set([...sql.matchAll(/,\s*'([^']+)',\s*'(?:zh-CN|en-US)'/g)].map((m) => m[1]));
}

function extractChartListingIds(sql) {
  return new Set([...sql.matchAll(/"listingId": "([^"]+)"/g)].map((m) => m[1]));
}

function extractCollectionListingIds(sql) {
  return new Set(
    [...sql.matchAll(/,\s*'([^']+)',\s*\d+,\s*'\{/g)].map((m) => m[1]),
  );
}

function releaseNoteIdsFromLocale(sql) {
  return new Set([...sql.matchAll(/\('(note-[^']+)'/g)].map((m) => m[1]));
}

function countCompleteReleaseNoteRows(sql) {
  return [...sql.matchAll(/CURRENT_TIMESTAMP,\s*CURRENT_TIMESTAMP\)/g)].length;
}

function countBrokenReleaseNoteRows(sql) {
  return [...sql.matchAll(/^\s+\('note-[^']+'[\s\S]*?'• [^']*,\s*$/gm)].length;
}

function listingDisplayNames(sql) {
  const names = new Map();
  for (const match of sql.matchAll(
    /,\s*'([^']+)',\s*'(?:zh-CN|en-US)',\s*'([^']*)',\s*'([^']*)'/g,
  )) {
    names.set(match[1], match[2]);
  }
  return names;
}

function sha256Files(files) {
  const hash = createHash('sha256');
  for (const file of files) {
    hash.update(read(file));
  }
  return `sha256:${hash.digest('hex')}`;
}

import { createHash } from 'node:crypto';

const manifest = JSON.parse(read('seed.manifest.json'));
const listingsSql = read('common/005_storefront_listings.sql');
const hotAiCatalogSql = read('common/019_hot_ai_catalog.sql');
const hotAiListings = listingIdsFrom005(hotAiCatalogSql);
const allListings = new Set([
  ...listingIdsFrom005(listingsSql),
  ...hotAiListings,
]);
const zhLocale = listingIdsFromLocalization(read('locales/zh-CN/001_storefront_listings_zh.sql'));
const enLocale = listingIdsFromLocalization(read('locales/en-US/001_storefront_listings_en.sql'));
const zhLocaleReleaseSql = read('locales/zh-CN/002_storefront_releases_zh.sql');
const enLocaleReleaseSql = read('locales/en-US/002_storefront_releases_en.sql');
const zhLocaleReleaseNotes = releaseNoteIdsFromLocale(zhLocaleReleaseSql);
const enLocaleReleaseNotes = releaseNoteIdsFromLocale(enLocaleReleaseSql);

// Releases come from the curated catalog (006) and the hot AI catalog (019);
// both are localized in locales/*/002, so the release-note counters below must
// cover the sum of the two.
const hotAiReleases = [...hotAiCatalogSql.matchAll(/\('(rel-[^']+)'/g)].map((m) => m[1]);
const releases = [
  ...read('common/006_storefront_releases.sql').matchAll(/\('(rel-[^']+)'/g),
]
  .map((m) => m[1])
  .concat(hotAiReleases);
const releaseNotes = [...zhLocaleReleaseNotes];

const catalogSql = read('common/007_storefront_catalog.sql');
const editorialSql = `${catalogSql}\n${hotAiCatalogSql}`;
const chartIds = extractChartListingIds(editorialSql);
const collIds = extractCollectionListingIds(editorialSql);

const libraryReleaseIds = [
  ...read('common/009_user_demo_data.sql').matchAll(/'installed',\s*'(rel-[^']+)'/g),
].map((m) => m[1]);
const badLibraryReleaseRefs = libraryReleaseIds.filter((id) => !releases.includes(id));

const downloadSql = read('common/010_download_capabilities.sql');
const downloadUserMismatch = downloadSql.includes("'demo-user-100001'");

// Generated workspace application seeds (common/016 + locale 004 partners).
const workspaceSql = read('common/016_workspace_applications.sql');
const workspaceListings = listingIdsFrom005(workspaceSql);
const workspaceZh = listingIdsFromLocalization(read('locales/zh-CN/004_workspace_applications_zh.sql'));
const workspaceEn = listingIdsFromLocalization(read('locales/en-US/004_workspace_applications_en.sql'));
const workspaceReleases = [...workspaceSql.matchAll(/\('(rel-[^']+)'/g)].map((m) => m[1]);
const workspaceZhNotes = releaseNoteIdsFromLocale(read('locales/zh-CN/004_workspace_applications_zh.sql'));
const workspaceEnNotes = releaseNoteIdsFromLocale(read('locales/en-US/004_workspace_applications_en.sql'));
const workspaceMissingZh = [...workspaceListings].filter((id) => !workspaceZh.has(id)).sort();
const workspaceMissingEn = [...workspaceListings].filter((id) => !workspaceEn.has(id)).sort();
const workspaceMissingZhNotes = workspaceReleases.filter((id) => {
  const noteId = `note-${id.replace(/^rel-/, '').replace(/-\d+$/, '')}`;
  return !workspaceZhNotes.has(noteId);
});
const workspaceMissingEnNotes = workspaceReleases.filter((id) => {
  const noteId = `note-${id.replace(/^rel-/, '').replace(/-\d+$/, '')}-en`;
  return !workspaceEnNotes.has(noteId);
});

const emptyListingComments = (listingsSql.match(/'4\+',\s*''/g) ?? []).length;
const emptyCollectionHighlights = (catalogSql.match(/,\s*'\{\}'/g) ?? []).length;
const emptyCollectionCovers = (catalogSql.match(/cover_media_resource_id, starts_at[\s\S]*?'', CURRENT_TIMESTAMP/g) ?? []).length;
const emptyListingDisplayNames = [...listingDisplayNames(listingsSql).values()].filter((name) => !name.trim()).length;
const brokenZhReleaseRows = countBrokenReleaseNoteRows(zhLocaleReleaseSql);
const brokenEnReleaseRows = countBrokenReleaseNoteRows(enLocaleReleaseSql);

const localeChecksumIssues = {};
for (const [locale, set] of Object.entries(manifest.localeSets)) {
  if (!set.files?.length) {
    localeChecksumIssues[locale] = 'empty locale file list';
    continue;
  }
  const expected = sha256Files(set.files);
  if (set.checksum !== expected) {
    localeChecksumIssues[locale] = { expected, actual: set.checksum };
  }
}

const standardLocales = manifest.profiles.standard.locales;
const missingStandardLocaleFiles = {};
for (const [locale, files] of Object.entries(standardLocales)) {
  const manifestFiles = manifest.localeSets[locale]?.files ?? [];
  const missingFromManifest = files.filter((file) => !manifestFiles.includes(file));
  if (missingFromManifest.length) {
    missingStandardLocaleFiles[locale] = missingFromManifest;
  }
}

/**
 * Canonical storefront taxonomy shared by the App Store admin, the PC
 * storefront, and the WeChat mini-program. Keep this list in the same order as
 * the `sort_order` values in 003/004/015 and fail the seed audit when a file
 * drops, renames, or re-parents one of these codes.
 */
const EXPECTED_CATEGORY_CODES = [
  'apps',
  'games',
  'tools',
  'productivity',
  'education',
  'entertainment',
  'ai-assistants',
  'ai-coding',
  'ai-creative',
  'ai-productivity',
  'ai-games',
  'ai-model-eval',
  'edu-experiment',
  'culture-tourism',
  'healthcare',
  'board-games',
  'mini-games',
  'mobile-games',
  'office',
  'utilities',
];

const CATEGORY_SEED_FILES = [
  'common/003_catalog_categories.sql',
  'common/004_catalog_categories_extended.sql',
  'common/015_vertical_evaluation.sql',
  'common/017_ai_model_benchmark_apps.sql',
];

const categoryRows = [];
for (const file of CATEGORY_SEED_FILES) {
  const sql = read(file);
  for (const match of sql.matchAll(
    /\('([^']+)',\s*'100001',\s*'([^']+)',\s*(NULL|'[^']+'),\s*(\d+),\s*'([^']+)',\s*(\d+)/g,
  )) {
    categoryRows.push({
      file,
      id: match[1],
      code: match[2],
      parentId: match[3] === 'NULL' ? null : match[3].replaceAll("'", ''),
      level: Number(match[4]),
      status: match[5],
      sortOrder: Number(match[6]),
    });
  }
}

const categoryLocalizations = new Map();
for (const file of CATEGORY_SEED_FILES) {
  const sql = read(file);
  for (const match of sql.matchAll(
    /\('([^']+)',\s*'100001',\s*'([^']+)',\s*'(zh-CN|en-US)',\s*'([^']*)',\s*'([^']*)'/g,
  )) {
    categoryLocalizations.set(`${match[2]}:${match[3]}`, {
      file,
      displayName: match[4],
      description: match[5],
    });
  }
}

const categories = new Map();
const categoryIssues = [];
for (const row of categoryRows) {
  const existing = categories.get(row.id);
  if (existing) {
    for (const key of ['code', 'parentId', 'level', 'status', 'sortOrder']) {
      if (existing[key] !== row[key]) {
        categoryIssues.push(
          `${row.id}: ${key} differs between ${existing.file} and ${row.file}`,
        );
      }
    }
    continue;
  }
  categories.set(row.id, row);
}

const categoryCodes = new Map();
for (const category of categories.values()) {
  const code = category.code;
  const known = categoryCodes.get(code);
  if (known && known !== category.id) {
    categoryIssues.push(`code ${code} is used by ${known} and ${category.id}`);
  }
  categoryCodes.set(code, category.id);
}

const missingCategoryLocales = [];
for (const category of categories.values()) {
  for (const locale of ['zh-CN', 'en-US']) {
    const entry = categoryLocalizations.get(`${category.id}:${locale}`);
    if (!entry || !entry.displayName.trim()) {
      missingCategoryLocales.push(`${category.id}:${locale}`);
    }
  }
}

const invalidCategoryParents = [];
for (const category of categories.values()) {
  if (category.parentId === null) {
    if (category.level !== 1) {
      categoryIssues.push(`${category.id}: root category has level ${category.level}`);
    }
    continue;
  }
  const parent = categories.get(category.parentId);
  if (!parent) {
    invalidCategoryParents.push(`${category.id} -> ${category.parentId}`);
  } else if (category.level !== parent.level + 1) {
    categoryIssues.push(
      `${category.id}: level ${category.level} does not follow parent ${parent.id} level ${parent.level}`,
    );
  }
}

const categorySortOrders = new Map();
for (const category of categories.values()) {
  const key = `${category.level}:${category.sortOrder}`;
  const known = categorySortOrders.get(key);
  if (known) {
    categoryIssues.push(
      `sort order ${category.sortOrder} on level ${category.level} is used by ${known} and ${category.id}`,
    );
  }
  categorySortOrders.set(key, category.id);
}

const actualCategoryCodes = new Set([...categories.values()].map((category) => category.code));
const missingExpectedCategories = EXPECTED_CATEGORY_CODES.filter(
  (code) => !actualCategoryCodes.has(code),
);
const unexpectedCategories = [...actualCategoryCodes].filter(
  (code) => !EXPECTED_CATEGORY_CODES.includes(code),
);

const report = {
  listings: allListings.size,
  hotAiListings: hotAiListings.size,
  zhLocaleLocalization: zhLocale.size,
  enLocaleLocalization: enLocale.size,
  zhLocaleReleaseNotes: zhLocaleReleaseNotes.size,
  enLocaleReleaseNotes: enLocaleReleaseNotes.size,
  completeZhReleaseRows: countCompleteReleaseNoteRows(zhLocaleReleaseSql),
  completeEnReleaseRows: countCompleteReleaseNoteRows(enLocaleReleaseSql),
  missingZhCn: [...allListings].filter((id) => !zhLocale.has(id)).sort(),
  missingEnUs: [...allListings].filter((id) => !enLocale.has(id)).sort(),
  missingZhReleaseNotes: releaseNotes.filter((id) => !zhLocaleReleaseNotes.has(id)),
  missingEnReleaseNotes: releaseNotes.filter((id) => !enLocaleReleaseNotes.has(`${id}-en`)),
  missingReleaseNotes: releases.filter((id) => !releaseNotes.includes(id.replace(/^rel-/, 'note-'))),
  badChartRefs: [...chartIds].filter((id) => !allListings.has(id)),
  badCollectionRefs: [...collIds].filter((id) => !allListings.has(id)),
  badLibraryReleaseRefs,
  downloadUserMismatch,
  emptyListingComments,
  emptyCollectionHighlights,
  emptyCollectionCovers,
  emptyListingDisplayNames,
  brokenZhReleaseRows,
  brokenEnReleaseRows,
  localeChecksumIssues,
  missingStandardLocaleFiles,
  workspaceApplications: workspaceListings.size,
  workspaceReleases: workspaceReleases.length,
  workspaceMissingZhCn: workspaceMissingZh,
  workspaceMissingEnUs: workspaceMissingEn,
  workspaceMissingZhReleaseNotes: workspaceMissingZhNotes,
  workspaceMissingEnReleaseNotes: workspaceMissingEnNotes,
  categories: categories.size,
  categoryLocalizations: categoryLocalizations.size,
  missingCategoryLocales,
  missingExpectedCategories,
  unexpectedCategories,
  invalidCategoryParents,
  categoryIssues,
  releases: releases.length,
  hotAiReleases: hotAiReleases.length,
  releaseNotes: releaseNotes.length,
};

console.log(JSON.stringify(report, null, 2));

const categoryFailures = [
  report.missingCategoryLocales.length,
  report.missingExpectedCategories.length,
  report.unexpectedCategories.length,
  report.invalidCategoryParents.length,
  report.categoryIssues.length,
].reduce((sum, n) => sum + n, 0);

const otherFailures = [
  report.missingZhCn.length,
  report.missingEnUs.length,
  report.missingZhReleaseNotes.length,
  report.missingEnReleaseNotes.length,
  report.badChartRefs.length,
  report.badCollectionRefs.length,
  report.badLibraryReleaseRefs.length,
  report.downloadUserMismatch ? 1 : 0,
  report.emptyListingDisplayNames,
  report.brokenZhReleaseRows,
  report.brokenEnReleaseRows,
  report.completeZhReleaseRows !== report.releases ? 1 : 0,
  report.completeEnReleaseRows !== report.releases ? 1 : 0,
  Object.keys(report.localeChecksumIssues).length,
  Object.keys(report.missingStandardLocaleFiles).length,
  report.workspaceMissingZhCn.length,
  report.workspaceMissingEnUs.length,
  report.workspaceMissingZhReleaseNotes.length,
  report.workspaceMissingEnReleaseNotes.length,
].reduce((sum, n) => sum + n, 0);

const failures = categoriesOnly ? categoryFailures : categoryFailures + otherFailures;

if (failures > 0) {
  process.exitCode = 1;
}
