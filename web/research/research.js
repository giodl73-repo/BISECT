import { findResearch, indexCatalog, resultCard } from './search-core.mjs';

const form = document.querySelector('#search');
const status = document.querySelector('#search-status');
const results = document.querySelector('#results');
const reset = document.querySelector('#reset');
const paperNote = document.querySelector('#paper-note');
const names = {
  AL: 'Alabama', AZ: 'Arizona', CA: 'California', CT: 'Connecticut', KY: 'Kentucky',
  MN: 'Minnesota', NC: 'North Carolina', NE: 'Nebraska', RI: 'Rhode Island',
  SC: 'South Carolina', VT: 'Vermont', WI: 'Wisconsin',
};
const facetNames = ['type', 'state', 'year'];

function addOptions(select, values, label = value => value) {
  const items = [...new Set(values)].sort((a, b) => label(a).localeCompare(label(b)));
  for (const value of items) select.add(new Option(label(value), value));
}

async function start() {
  const response = await fetch('./catalog.json');
  if (!response.ok) throw new Error(`Catalog request returned ${response.status}`);
  const records = await response.json();
  const index = indexCatalog(records);
  addOptions(form.elements.type, records.map(record => record.type));
  addOptions(form.elements.state, records.flatMap(record => record.states), value => names[value] ?? value);
  addOptions(form.elements.year, records.flatMap(record => record.years));

  function render() {
    const params = new URLSearchParams(location.search);
    const query = params.get('q') ?? '';
    const filters = Object.fromEntries(facetNames.map(key => [key, params.get(key) ?? '']));
    form.elements.q.value = query;
    for (const key of facetNames) {
      const select = form.elements[key];
      for (const option of [...select.options].filter(option => option.dataset.unknown)) option.remove();
      if (filters[key] && ![...select.options].some(option => option.value === filters[key])) {
        const option = new Option(filters[key], filters[key]);
        option.dataset.unknown = 'true';
        select.add(option);
      }
      select.value = filters[key];
    }
    const found = findResearch(index, query, filters);
    results.innerHTML = found.map(resultCard).join('');
    paperNote.hidden = !found.some(record => record.paperCode);
    status.textContent = found.length
      ? `${found.length} ${found.length === 1 ? 'result' : 'results'}`
      : 'No results. Try fewer keywords or clear a filter.';
    status.dataset.total = found.length;
    reset.hidden = !query && !Object.values(filters).some(Boolean);
  }

  function submit(event) {
    event.preventDefault();
    const params = new URLSearchParams();
    for (const [key, value] of new FormData(form)) {
      if (value.trim()) params.set(key, value.trim());
    }
    history.pushState(null, '', `./${params.size ? '?' + params : ''}#research`);
    render();
  }

  form.addEventListener('submit', submit);
  for (const key of facetNames) form.elements[key].addEventListener('change', submit);
  window.addEventListener('popstate', render);
  render();
  form.hidden = false;
}

start().catch(error => {
  status.textContent = 'Search is temporarily unavailable. Browse the research links below.';
  console.error(error);
});
