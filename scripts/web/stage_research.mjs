import { copyFile, mkdir, readFile, stat, writeFile } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { resultCard } from '../../web/research/search-core.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
if (process.argv.length !== 3) throw new Error('Usage: node scripts/web/stage_research.mjs NEW_SITE_DIRECTORY');
const output = resolve(process.argv[2]);
const source = join(root, 'web/research');
const catalog = JSON.parse(await readFile(join(source, 'catalog.json'), 'utf8'));
const paperIndex = await readFile(join(root, 'docs/PAPERS.md'), 'utf8');
for (const line of paperIndex.split(/\r?\n/)) {
  const row = /^\|\s*([A-Z]\.\d+)\s*\|([^|]+)\|([^|]+)\|\s*(.*)$/.exec(line);
  if (!row) continue;
  const [, code, title, artifact, notes] = row;
  const pdf = /\[[^\]]+\]\((papers\/[a-zA-Z0-9+_.-]+\.pdf)\)/.exec(artifact);
  if (!pdf) throw new Error(`Paper ${code} needs a valid PDF link in docs/PAPERS.md`);
  catalog.push({
    id: `paper-${code.toLowerCase()}`,
    paperCode: code,
    title: title.trim(),
    type: 'Paper',
    states: [],
    years: [],
    status: 'Indexed PDF',
    summary: notes.replace(/\|\s*$/, '').trim(),
    source: `docs/${pdf[1]}`,
    questions: [],
  });
}
if (!catalog.some(record => record.paperCode)) throw new Error('No paper rows found in docs/PAPERS.md');
const ids = new Set();
for (const record of catalog) {
  if (!record.id || ids.has(record.id)) throw new Error(`Missing or repeated catalog ID: ${record.id}`);
  ids.add(record.id);
  const [path] = record.source.split('#');
  if (record.paperCode && !path.startsWith(`docs/papers/${record.paperCode}+`)) {
    throw new Error(`Paper ${record.paperCode} links to a different code: ${path}`);
  }
  if (!/^(?:README\.md|(?:docs|examples)\/[a-zA-Z0-9+_./-]+)$/.test(path)
    || path.split('/').includes('..') || !(await stat(join(root, path))).isFile()) {
    throw new Error(`Invalid research source: ${record.source}`);
  }
}

const pilot = 'docs/experiments/neutral-algorithm-family-bakeoff-pilot-2020';
const csv = await readFile(join(root, pilot, 'cell-summary.csv'), 'utf8');
const [header, ...lines] = csv.trim().split(/\r?\n/).map(line => line.split(','));
const columns = ['state', 'structure', 'status', 'units', 'districts'];
const indexes = columns.map(column => header.indexOf(column));
if (indexes.includes(-1) || !lines.length) throw new Error('Pilot CSV is missing required data');
const rows = lines.map(fields => {
  const values = indexes.map(index => fields[index]);
  if (fields.length !== header.length || values.some(value => !/^[a-zA-Z0-9-]+$/.test(value ?? ''))) {
    throw new Error('Invalid pilot CSV row');
  }
  return `<tr>${values.map((value, index) => index === 0 ? `<th scope="row">${value}</th>` : `<td>${value}</td>`).join('')}</tr>`;
});

await mkdir(output);
await mkdir(join(output, 'laboratory'));
await Promise.all([
  ...['research.css', 'research.js', 'search-core.mjs'].map(file => copyFile(join(source, file), join(output, file))),
  writeFile(join(output, 'catalog.json'), JSON.stringify(catalog)),
  copyFile(join(root, 'docs/figures/minnesota_round_3.png'), join(output, 'minnesota.png')),
  copyFile(join(root, pilot, 'cell-summary.csv'), join(output, 'laboratory', 'pilot-2020.csv')),
  writeFile(join(output, '.nojekyll'), ''),
  readFile(join(source, 'index.html'), 'utf8').then(template =>
    writeFile(join(output, 'index.html'), template.replace('<!-- catalog -->', () =>
      catalog.filter(record => !record.paperCode).map(resultCard).join('')))),
  readFile(join(source, 'pilot.html'), 'utf8').then(template =>
    writeFile(join(output, 'laboratory', 'index.html'), template.replace('<!-- pilot rows -->', () => rows.join('\n')))),
]);
