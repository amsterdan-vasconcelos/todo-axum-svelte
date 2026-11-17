import { spawn } from 'node:child_process';
import { open, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

export async function startServer(binary, directory, logPath, logLevel, signal) {
  signal.throwIfAborted();
  const log = await open(logPath, 'w');
  const child = spawn(binary, [], {
    cwd: directory,
    env: {
      ...process.env,
      API_BIND_ADDRESS: '127.0.0.1:0', DATABASE_PATH: join(directory, 'benchmark.db'),
      API_ALLOWED_HOSTS: '127.0.0.1', CORS_ALLOWED_ORIGINS: 'http://localhost:5173',
      RUST_LOG: `${logLevel},todo_api::startup=info`, NO_COLOR: '1',
    },
    stdio: ['ignore', log.fd, log.fd],
  });
  const exited = new Promise((resolve) => {
    child.once('error', (error) => resolve({ error }));
    child.once('exit', (code, signal) => resolve({ code, signal }));
  });
  await log.close();
  let stopped = false;
  async function stop() {
    if (stopped) return;
    stopped = true;
    child.kill('SIGTERM');
    const force = setTimeout(() => child.kill('SIGKILL'), 17_000);
    try {
      const result = await exited;
      if (result.error) throw result.error;
      if (result.code !== 0) throw new Error(`A API encerrou com ${JSON.stringify(result)}; veja ${logPath}.`);
    } finally { clearTimeout(force); }
  }
  try {
    const deadline = Date.now() + 15_000;
    while (Date.now() < deadline) {
      signal.throwIfAborted();
      if (child.exitCode !== null || child.signalCode !== null) throw new Error(`Falha ao iniciar a API; veja ${logPath}.`);
      const text = await readFile(logPath, 'utf8');
      const address = text.match(/address=(127\.0\.0\.1:\d+)/)?.[1];
      if (address) {
        const origin = `http://${address}`;
        const response = await fetch(`${origin}/health`, {
          headers: { connection: 'close' }, signal: AbortSignal.any([signal, AbortSignal.timeout(3000)]),
        });
        if (response.status !== 200 || await response.text() !== 'API funcionando') throw new Error('Health check inválido.');
        return { origin, stop };
      }
      await delay(50, undefined, { signal });
    }
    throw new Error(`A API não iniciou em 15 segundos; veja ${logPath}.`);
  } catch (error) {
    await stop().catch(() => {});
    throw error;
  }
}
