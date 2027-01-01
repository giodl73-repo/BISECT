const ignored = new Set('a an and are as be been by can did do does for from had has have how i in is it its me of on or so than that the their them there these through to under up use was were what when where which who why will with would you your'.split(' '));

function tokens(text) {
  return (text.toLowerCase().match(/[a-z]+|[0-9]+/g) ?? [])
    .filter(word => !ignored.has(word))
    .map(word => word.length > 4 ? word.replace(/(?:ing|ed|s)$/, '') : word);
}

function overlap(query, field) {
  return query.filter(term => field.has(term)).length;
}

export function indexCatalog(records) {
  return records.map(record => ({
    record,
    title: new Set(tokens(record.title)),
    questions: record.questions.map(question => new Set(tokens(question))),
    body: new Set(tokens([record.title, record.summary, record.status, ...record.states, ...record.years, ...record.questions].join(' '))),
  }));
}

export function findResearch(index, text, filters) {
  const query = [...new Set(tokens(text))];
  const codes = new Set((text.toUpperCase().match(/\b[A-Z]\.\d+\b/g) ?? []));
  return index.flatMap(({ record, title, questions, body }) => {
    if ((filters.type && record.type !== filters.type)
      || (filters.state && !record.states.includes(filters.state))
      || (filters.year && !record.years.includes(filters.year))) return [];
    if (!text.trim()) {
      return record.paperCode && !filters.type ? [] : [{ record, score: 0 }];
    }
    if (codes.has(record.paperCode)) return [{ record, score: 10 }];
    const matched = overlap(query, body);
    if (matched < Math.max(1, Math.ceil(query.length * .55))) return [];
    const bestQuestion = Math.max(0, ...questions.map(question => {
      const shared = overlap(query, question);
      return shared / (query.length + question.size - shared);
    }));
    const score = 5 * bestQuestion + 3 * overlap(query, title) / query.length + matched / query.length;
    return [{ record, score }];
  }).sort((a, b) => b.score - a.score).map(({ record }) => record);
}

export function sourceLink(source) {
  return `https://github.com/giodl73-repo/BISECT/blob/main/${source}`;
}

function escapeText(text) {
  return String(text).replace(/[&<>"']/g, char => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  })[char]);
}

export function resultCard(record) {
  const label = [record.paperCode || record.type, record.status, ...record.states, ...record.years].join(' · ');
  const summary = record.summary ? `<p>${escapeText(record.summary)}</p>` : '';
  return `<li data-id="${escapeText(record.id)}" data-type="${escapeText(record.type)}" data-state="${escapeText(record.states.join(' '))}" data-year="${escapeText(record.years.join(' '))}">
    <p class="kind">${escapeText(label)}</p>
    <h3><a href="${escapeText(sourceLink(record.source))}">${escapeText(record.title)}</a></h3>
    ${summary}
  </li>`;
}
