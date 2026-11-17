import { spawn } from 'node:child_process';

// O sinal interrompe o processo ativo; o finally do benchmark cuida do servidor.
export function run(command, args, { signal, inherit = false, ...options } = {}) {
  signal?.throwIfAborted();
  return new Promise((resolve, reject) => {
    const child = spawn(command, args, {
      ...options,
      stdio: inherit ? 'inherit' : ['ignore', 'pipe', 'pipe'],
    });
    let stdout = '';
    let stderr = '';
    let killTimer;
    const abort = () => {
      child.kill('SIGTERM');
      killTimer = setTimeout(() => child.kill('SIGKILL'), 5000);
    };
    signal?.addEventListener('abort', abort, { once: true });
    child.stdout?.on('data', (chunk) => { stdout += chunk; });
    child.stderr?.on('data', (chunk) => { stderr = (stderr + chunk).slice(-64_000); });
    child.once('error', reject);
    child.once('close', (code) => {
      clearTimeout(killTimer);
      signal?.removeEventListener('abort', abort);
      if (signal?.aborted) reject(signal.reason);
      else if (code !== 0) reject(new Error(`${command} terminou com código ${code}: ${stderr}`));
      else resolve(stdout.trim());
    });
  });
}
