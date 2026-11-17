import { mkdtemp, mkdir, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { options, help } from './options.mjs';
import { paths, ensureTool, buildRelease } from './tools.mjs';
import { startServer } from './server.mjs';
import { seed, scenarios, dataset } from './fixtures.mjs';
import { metadata, saveReport } from './report.mjs';
import { measure } from './case.mjs';
import { resultLine } from './metrics.mjs';

async function benchmark(configuration, signal) {
  const locations = await paths(signal);
  await ensureTool(locations, signal);
  await buildRelease(signal);
  const report = { status: 'running', metadata: await metadata(locations.api, configuration, signal), dataset, results: [] };
  const workspace = await mkdtemp(join(tmpdir(), 'todo-api-benchmark-'));
  const output = join(locations.target, 'bench-results', `${new Date().toISOString().replaceAll(':', '-')}-${workspace.split('-').at(-1)}`);
  try {
    await mkdir(output, { recursive: true });
    console.log(`Resultados: ${output}`);
    const seedDirectory = join(workspace, 'seed');
    await mkdir(seedDirectory);
    const server = await startServer(locations.api, seedDirectory, join(output, 'seed.log'), configuration.logLevel, signal);
    let fixture;
    try { fixture = await seed(server.origin, signal); }
    finally { await server.stop(); }
    const workloads = scenarios(fixture);
    await saveReport(output, report);
    for (let repetition = 1; repetition <= configuration.repetitions; repetition++) {
      // Alterna a ordem para reduzir o efeito de aquecimento progressivo da máquina.
      const order = repetition % 2 === 0 ? [...workloads].reverse() : workloads;
      const connections = repetition % 2 === 0 ? [...configuration.concurrency].reverse() : configuration.concurrency;
      for (const scenario of order) {
        for (const concurrency of connections) {
          signal.throwIfAborted();
          const result = await measure({ locations, workspace, output, scenario, concurrency, repetition, configuration, signal });
          report.results.push(result);
          await saveReport(output, report);
          console.log(resultLine(scenario.name, concurrency, repetition, result.metrics));
        }
      }
    }
    report.status = 'complete';
  } catch (error) {
    report.status = signal.aborted ? 'interrupted' : 'failed';
    report.error = error.message;
    throw error;
  } finally {
    report.finishedAt = new Date().toISOString();
    try { await saveReport(output, report); }
    finally { await rm(workspace, { recursive: true, force: true }); }
  }
  console.log(`Concluído: ${join(output, 'summary.md')}`);
}

const controller = new AbortController();
for (const event of ['SIGINT', 'SIGTERM']) process.once(event, () => controller.abort(new Error(`Interrompido por ${event}.`)));
try {
  const configuration = options();
  if (configuration.help) console.log(help);
  else await benchmark(configuration, controller.signal);
} catch (error) {
  console.error(`Benchmark não concluído: ${error.message}`);
  process.exitCode = 1;
}
