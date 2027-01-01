import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createServer } from 'node:http';
import { readFile, writeFile } from 'node:fs/promises';
import { extname, resolve, sep } from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';

const [, , directory, output] = process.argv;
if (!directory || !output) throw new Error('Usage: node scripts/web/check_research_browser.mjs SITE_DIRECTORY RESULTS_JSON');
const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT_PACKAGE || 'playwright');
const root = resolve(directory);
const plan = JSON.parse(await readFile(new URL('../../web/research/search-plan.json', import.meta.url), 'utf8'));
const revision = execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
const contentTypes = { '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.png': 'image/png', '.csv': 'text/csv' };

const server = createServer(async (req, res) => {
  try {
    const path = new URL(req.url, 'http://localhost').pathname;
    if (!path.startsWith('/BISECT/')) throw new Error('Unexpected prefix');
    const relative = path.slice('/BISECT/'.length);
    const file = resolve(root, relative.endsWith('/') || !relative ? relative + 'index.html' : relative);
    if (!file.startsWith(root + sep)) throw new Error('Invalid test path');
    const body = await readFile(pathToFileURL(file));
    res.writeHead(200, { 'Content-Type': contentTypes[extname(file)] || 'application/octet-stream' });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
});
await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
const url = `http://127.0.0.1:${server.address().port}/BISECT/`;
let browser;
try {
  browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, acceptDownloads: true });
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.goto(url);
  await page.getByRole('search').waitFor();
  const input = page.getByRole('searchbox');
  await input.focus();
  await page.keyboard.type('Vermont 2020 walkthrough');
  await page.keyboard.press('Enter');
  assert.equal(await page.locator('#results li').first().getAttribute('data-id'), 'vermont-walkthrough');
  assert.equal(new URL(page.url()).searchParams.get('q'), 'Vermont 2020 walkthrough');
  await page.getByLabel('State').selectOption('RI');
  assert.match(await page.getByRole('status').textContent(), /^No results/);
  await page.getByRole('link', { name: 'Clear search and filters' }).click();
  assert.equal(await input.inputValue(), '');
  assert.ok(await page.locator('#results li').count() >= 15);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await page.getByRole('link', { name: 'Browse papers', exact: true }).click();
  await page.locator('#paper-note').waitFor();
  const paperCount = await page.locator('#results li[data-id^="paper-"]').count();
  assert.ok(paperCount > 0);
  await input.fill('U.21');
  await input.press('Enter');
  const paper = page.locator('#results li').first();
  assert.match(await paper.getByRole('link').getAttribute('href'), /\/docs\/papers\/U\.21\+[^/]+\.pdf$/);
  assert.match(await paper.textContent(), /exact State proof pending/);
  await page.getByRole('link', { name: 'Laboratory', exact: true }).click();
  assert.equal(await page.getByRole('table').locator('tbody tr').count(), 32);
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('link', { name: 'Download the full CSV' }).click()]);
  assert.equal(download.suggestedFilename(), 'pilot-2020.csv');
  assert.match(await readFile(await download.path(), 'utf8'), /^state,structure,status,/);

  const cases = [];
  for (const test of plan.cases) {
    const params = new URLSearchParams({ q: test.query, ...test.filters });
    await page.goto(`${url}?${params}#research`);
    await page.getByRole('search').waitFor();
    const total = Number(await page.getByRole('status').getAttribute('data-total'));
    const filters = {};
    for (const key of Object.keys(test.filters ?? {})) {
      filters[key] = await page.locator(`select[name="${key}"]`).inputValue();
    }
    const hits = await page.locator('#results li').evaluateAll((items, capture) =>
      items.slice(0, capture.window).map(item => ({
        id: item.dataset.id,
        facets: Object.fromEntries(Object.entries(capture.filters).map(([key, value]) => {
          const values = item.dataset[key].split(' ');
          return [key, values.includes(value) ? value : item.dataset[key]];
        })),
        disambiguator: item.querySelector('.kind').textContent.trim(),
      })), { window: plan.window, filters });
    assert.equal(total, await page.locator('#results li').count());
    cases.push({ id: test.id, query: await input.inputValue(), filters, total, hits });
  }
  const offline = await browser.newPage({ javaScriptEnabled: false });
  await offline.goto(url);
  await offline.getByRole('link', { name: 'Verify nationwide block assignments' }).waitFor();
  assert.deepEqual(errors, []);
  await writeFile(output, JSON.stringify({
    schema: 'charter.search-results.v1', revision,
    command: 'node scripts/web/check_research_browser.mjs SITE_DIRECTORY RESULTS_JSON',
    cases,
  }, null, 2) + '\n');
  console.log(`Captured ${cases.length} search cases and verified mobile recovery, a download, and the script-free catalog.`);
} finally {
  await browser?.close();
  server.close();
}
