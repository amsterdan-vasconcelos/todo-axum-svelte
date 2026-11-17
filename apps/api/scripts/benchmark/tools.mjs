import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { run } from './process.mjs';

export const apiDirectory = fileURLToPath(new URL('../../', import.meta.url));
export const ohaVersion = '1.16.0';
const executable = (name) => process.platform === 'win32' ? `${name}.exe` : name;

export async function paths(signal) {
  const metadata = JSON.parse(await run('cargo', ['metadata', '--no-deps', '--format-version', '1'], {
    cwd: apiDirectory, signal,
  }));
  return {
    target: metadata.target_directory,
    api: join(metadata.target_directory, 'release', executable('todo-api')),
    toolRoot: join(metadata.target_directory, 'bench-tools'),
    oha: join(metadata.target_directory, 'bench-tools', 'bin', executable('oha')),
  };
}

export async function ensureTool(locations, signal) {
  try {
    const version = await run(locations.oha, ['--version'], { signal });
    if (version === `oha ${ohaVersion}`) return;
  } catch (error) {
    if (signal?.aborted) throw error;
    if (error.code !== 'ENOENT') throw error;
  }
  console.log(`Instalando oha ${ohaVersion} em ${locations.toolRoot}…`);
  await run('cargo', [
    'install', 'oha', '--version', ohaVersion, '--locked',
    '--root', locations.toolRoot,
  ], { cwd: apiDirectory, inherit: true, signal });
}

export async function buildRelease(signal) {
  if (process.env.CARGO_BUILD_TARGET) throw new Error('O benchmark requer compilação nativa, sem CARGO_BUILD_TARGET.');
  await run('cargo', ['build', '--release', '--locked', '--bin', 'todo-api'], {
    cwd: apiDirectory, inherit: true, signal,
  });
}
