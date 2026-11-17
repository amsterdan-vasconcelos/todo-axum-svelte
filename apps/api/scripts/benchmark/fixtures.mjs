export const dataset = { lists: 100, tasks: 200, descriptionCharacters: 256 };

async function create(origin, path, body, signal) {
  const response = await fetch(`${origin}${path}`, {
    method: 'POST', headers: { 'content-type': 'application/json', connection: 'close' },
    body: JSON.stringify(body), signal: AbortSignal.any([signal, AbortSignal.timeout(5000)]),
  });
  if (response.status !== 201) throw new Error(`Preparação ${path}: ${response.status} ${await response.text()}`);
  return response.json();
}

export async function seed(origin, signal) {
  let listId;
  for (let index = 0; index < dataset.lists; index++) {
    const list = await create(origin, '/lists', { name: `Lista ${String(index).padStart(4, '0')}` }, signal);
    listId ??= list.id;
  }
  const description = 'Benchmark de tarefas Rust. '.repeat(20).slice(0, dataset.descriptionCharacters);
  for (let index = 0; index < dataset.tasks; index++) {
    await create(origin, '/tasks', {
      list_id: listId, name: `Tarefa ${String(index).padStart(4, '0')}`, description,
    }, signal);
  }
  return { listId, description };
}

export function scenarios({ listId, description }) {
  return [
    { name: 'health', method: 'GET', path: '/health', expectedStatus: 200 },
    { name: 'lists', method: 'GET', path: '/lists?limit=50&offset=0', expectedStatus: 200 },
    { name: 'tasks', method: 'GET', path: `/lists/${listId}/tasks?limit=50&offset=0`, expectedStatus: 200 },
    { name: 'create-task', method: 'POST', path: '/tasks', expectedStatus: 201,
      body: { list_id: listId, name: 'Tarefa do benchmark', description } },
  ];
}
