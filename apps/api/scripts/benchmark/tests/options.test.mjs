import { test } from 'node:test';
import assert from 'node:assert/strict';
import { options } from '../options.mjs';

test('parâmetros padrão e execuções curtas têm configuração explícita', () => {
  assert.deepEqual(options([]), { duration: 5, repetitions: 3, concurrency: [1, 8, 16, 32], warmup: 64, logLevel: 'info' });
  assert.deepEqual(options(['--duration', '1', '--concurrency', '1,64,1', '--repetitions', '1', '--warmup', '8', '--log-level', 'warn']),
    { duration: 1, repetitions: 1, concurrency: [1, 64], warmup: 8, logLevel: 'warn' });
});

test('não aceita alvo externo nem concorrência fora da capacidade TCP', () => {
  for (const args of [['--url', 'https://example.com'], ['--concurrency', '65'], ['--concurrency', '1,'], ['--duration', '0'], ['--repetitions', '0'], ['--warmup', '0'], ['--log-level', 'debug']]) {
    assert.throws(() => options(args));
  }
  assert.deepEqual(options(['--help']), { help: true });
});
