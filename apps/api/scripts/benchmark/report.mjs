import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import os from 'node:os';
import { apiDirectory, ohaVersion } from './tools.mjs';
import { run } from './process.mjs';

async function sha256(path) {
  const hash = createHash('sha256');
  for await (const chunk of createReadStream(path)) hash.update(chunk);
  return hash.digest('hex');
}

export async function metadata(binary, configuration, signal) {
  return {
    startedAt: new Date().toISOString(), profile: 'release', configuration,
    versions: { node: process.version, oha: ohaVersion, rustc: await run('rustc', ['--version'], { signal }) },
    binarySha256: await sha256(binary), cargoLockSha256: await sha256(join(apiDirectory, 'Cargo.lock')),
    machine: { platform: os.platform(), release: os.release(), arch: os.arch(),
      cpu: os.cpus()[0]?.model, logicalCpus: os.availableParallelism(), totalMemoryBytes: os.totalmem() },
    apiWorkerThreads: process.env.TOKIO_WORKER_THREADS ?? 'Tokio padrão',
    generatorWorkerThreads: 2,
    buildOverrides: Object.fromEntries(Object.entries(process.env).filter(([name]) => (
      name.startsWith('CARGO_PROFILE_RELEASE_') || ['RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS'].includes(name)
    ))),
    rustLog: `${configuration.logLevel},todo_api::startup=info`,
    protocol: 'HTTP/1.1 com keep-alive',
    model: 'Carga fechada: cada conexão aguarda a resposta antes de enviar outro pedido.',
  };
}

export async function saveReport(directory, report) {
  await writeFile(join(directory, 'summary.json'), `${JSON.stringify(report, null, 2)}\n`);
  const ms = (value) => value === null ? 'n/a' : value.toFixed(3);
  const rows = report.results.map(({ scenario, concurrency, repetition, metrics: m }) => (
    `| ${scenario} | ${concurrency} | ${repetition} | ${m.successPerSecond.toFixed(1)} | ${ms(m.successLatencyMs.p50)} | ${ms(m.successLatencyMs.p95)} | ${ms(m.successLatencyMs.p99)} | ${m.unavailable} | ${m.httpErrors} | ${m.transportErrors} |`
  ));
  await writeFile(join(directory, 'summary.md'), [
    '# Benchmark local da API', '', `Estado: ${report.status}. Início: ${report.metadata.startedAt}.`,
    '', 'As latências abaixo incluem somente respostas com o status esperado (200 ou 201).',
    'Cada linha é uma repetição independente; percentis não foram agregados entre repetições.', '',
    '| Cenário | Conexões | Repetição | Sucessos/s | p50 ms | p95 ms | p99 ms | 503 | Outros HTTP | Transporte |',
    '| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |', ...rows, '',
    'Veja summary.json para configuração, hashes, máquina e contagens; os arquivos por cenário contêm o resultado bruto do oha.',
    'Cliente e API compartilham a máquina. Isto não mede a capacidade de um serviço remoto nem garante um SLO de produção.', '',
  ].join('\n'));
}
