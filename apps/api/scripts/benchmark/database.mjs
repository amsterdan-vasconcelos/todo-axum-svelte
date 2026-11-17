import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import os from 'node:os';
import { apiDirectory, paths } from './tools.mjs';
import { run } from './process.mjs';

async function hash(path) {
  const digest = createHash('sha256');
  for await (const chunk of createReadStream(path)) digest.update(chunk);
  return digest.digest('hex');
}

async function benchmark(signal) {
  if (process.env.CARGO_BUILD_TARGET) throw new Error('A medição exige compilação nativa.');
  const locations = await paths(signal);
  const directory = join(locations.target, 'bench-results', `database-${new Date().toISOString().replaceAll(':', '-')}-${process.pid}`);
  await mkdir(directory, { recursive: true });
  console.log('Compilando e medindo em release; o resultado aparecerá ao terminar.');
  console.log(`Resultados: ${directory}`);
  const startedAt = new Date().toISOString();
  const output = await run('cargo', [
    'test', '--release', '--locked', '--bin', 'todo-api',
    'infra::turso::database::benchmark::measure_database_costs',
    '--', '--ignored', '--exact', '--nocapture', '--test-threads=1',
  ], { cwd: apiDirectory, signal });
  await writeFile(join(directory, 'test-output.log'), output);
  const marker = 'DATABASE_BENCHMARK_JSON=';
  const line = output.split('\n').find(line => line.includes(marker));
  if (!line) throw new Error('A medição não retornou resultados.');
  const report = JSON.parse(line.slice(line.indexOf(marker) + marker.length));
  report.metadata = {
    startedAt, finishedAt: new Date().toISOString(),
    rustc: await run('rustc', ['--version'], { signal }),
    cargo: await run('cargo', ['--version'], { signal }),
    node: process.version,
    machine: { platform: os.platform(), release: os.release(), arch: os.arch(),
      cpu: os.cpus()[0]?.model, logicalCpus: os.availableParallelism(), totalMemoryBytes: os.totalmem() },
    binarySha256: await hash(report.binaryPath),
    cargoLockSha256: await hash(join(apiDirectory, 'Cargo.lock')),
    buildOverrides: Object.fromEntries(Object.entries(process.env).filter(([name]) => (
      name.startsWith('CARGO_PROFILE_RELEASE_') || ['RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS'].includes(name)
    ))),
  };
  await writeFile(join(directory, 'summary.json'), `${JSON.stringify(report, null, 2)}\n`);
  const median = values => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];
  const rows = [...new Set(report.measurements.map(item => item.case))].map(name => {
    const samples = report.measurements.filter(item => item.case === name);
    const means = samples.map(item => item.mean_us);
    return `| ${name} | ${median(means).toFixed(3)} | ${Math.min(...means).toFixed(3)}–${Math.max(...means).toFixed(3)} |`;
  });
  const document = [
    '# Custo das conexões e consultas Turso', '',
    'Unidade: microssegundos (µs). 1.000 µs = 1 ms.',
    `${report.repetitions} repetições, ${report.iterations} amostras por caso e ${report.warmup} operações de aquecimento antes de cada repetição.`,
    'A tabela mostra a mediana das médias por repetição e o intervalo dessas médias; não são percentis agregados nem intervalos de confiança.', '',
    '| Caso | Mediana das médias (µs/op) | Mínimo–máximo das médias (µs/op) |',
    '| --- | ---: | ---: |', ...rows, '',
    'connection_create mede database.connect(); busy_timeout mede apenas a configuração; foreign_keys inclui preparar e executar o PRAGMA numa conexão nova.',
    'connection_configured mede a função connect() usada para criar conexões; connection_lifecycle inclui também descartar a conexão. Nos componentes isolados de criação, configuração e preparação, setup e descarte ficam fora do cronômetro.',
    `Pool: até ${report.pool.maxSize} conexões; espera de ${report.pool.waitTimeoutMs} ms, criação de ${report.pool.createTimeoutMs} ms e reciclagem de ${report.pool.recycleTimeoutMs} ms.`,
    'pool_checkout_return inclui adquirir a conexão, verificá-la no reuso e devolvê-la ao pool aquecido. Este caso é serial: somente uma conexão é necessária, apesar do limite maior.',
    'prepare_fresh: preparação comum numa conexão nova já configurada. prepare_reused: preparação comum em conexão reutilizada. cached_miss: primeira preparação com cache numa conexão nova. cached_hit: preparação com cache aquecido em conexão reutilizada.',
    'read_fresh: criar, configurar, consultar, consumir 51 linhas e descartar a conexão. read_reused: a mesma leitura usando conexão reutilizada, sem cache SQL explícito. read_cached: a leitura com conexão reutilizada e prepare_cached().',
    'read_pooled: adquirir pelo pool real de produção, consultar sem cache SQL explícito, consumir 51 linhas e devolver a conexão. Inclui a verificação de reciclagem e o guard de devolução.', '',
    'As leituras usam SQL de produção, incluem iteração das linhas e excluem domínio, conversão dos campos, JSON e HTTP. Os parâmetros são construídos antes da cronometragem.',
    'Banco local temporário em arquivo, com migrations de produção, 100 listas e 200 tarefas com descrição de 256 caracteres. Apenas leituras após a preparação dos dados.',
    'Execução serial com runtime Tokio current_thread. Somente pool_checkout_return e read_pooled utilizam o pool. Não há tráfego HTTP, fila disputada, concorrência, cache de disco frio ou migração durante a medição. A ordem dos casos é alternada e rotacionada.',
    'O custo do cronômetro aparece em timer_overhead e não foi subtraído. Operações próximas desse valor têm pouca precisão relativa.',
    'As diferenças estimam o benefício do reaproveitamento serial em condições aquecidas. Os casos pooled incluem o overhead do pool real, mas não medem contenção, espera sob concorrência ou capacidade HTTP. Não somar medianas dos componentes como se fossem o tempo total de uma requisição.', '',
    'summary.json contém as amostras brutas, percentis de cada repetição, SQL, versões, máquina e hashes.', '',
  ].join('\n');
  await writeFile(join(directory, 'summary.md'), document);
  console.log(document);
  console.log(`Relatório: ${join(directory, 'summary.md')}`);
}

const controller = new AbortController();
for (const event of ['SIGINT', 'SIGTERM']) process.once(event, () => controller.abort(new Error(`Interrompido por ${event}.`)));
try { await benchmark(controller.signal); }
catch (error) { console.error(error.message); process.exitCode = 1; }
