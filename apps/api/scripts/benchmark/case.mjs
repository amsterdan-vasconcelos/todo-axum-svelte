import { cp, mkdir, rm, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { startServer } from './server.mjs';
import { load } from './load.mjs';
import { summarize } from './metrics.mjs';

export async function measure({ locations, workspace, output, scenario, concurrency, repetition, configuration, signal }) {
  const name = `${scenario.name}-c${concurrency}-r${repetition}`;
  const directory = join(workspace, name);
  await mkdir(directory);
  await cp(join(workspace, 'seed'), directory, { recursive: true });
  const server = await startServer(locations.api, directory, join(output, `${name}.log`), configuration.logLevel, signal);
  try {
    // Número fixo, c=1: escritas começam com a mesma quantidade de dados após aquecer.
    const warmup = await load(locations.oha, server.origin, scenario, 1, ['-n', String(configuration.warmup)], signal);
    const prepared = summarize(warmup, scenario.expectedStatus);
    if (prepared.success !== configuration.warmup || prepared.httpErrors || prepared.transportErrors || prepared.unavailable) {
      throw new Error(`Aquecimento incompleto em ${name}.`);
    }
    const raw = await load(locations.oha, server.origin, scenario, concurrency,
      ['-z', `${configuration.duration}s`, '--wait-ongoing-requests-after-deadline'], signal);
    await writeFile(join(output, `${name}.json`), `${JSON.stringify({ warmup, measured: raw }, null, 2)}\n`);
    const metrics = summarize(raw, scenario.expectedStatus);
    return { scenario: scenario.name, method: scenario.method, path: scenario.path, concurrency, repetition,
      warmupSuccess: prepared.success, metrics, rawFile: `${name}.json`, logFile: `${name}.log` };
  } finally {
    await server.stop();
    await rm(directory, { recursive: true, force: true });
  }
}
