import { test } from 'node:test';
import assert from 'node:assert/strict';
import { summarize } from '../metrics.mjs';

test('throughput e percentis não tratam 503 ou falhas de transporte como sucessos', () => {
  const metrics = summarize({
    summary: { total: 2, successRate: 1 },
    statusCodeDistribution: { 200: 100, 503: 40, 500: 10 },
    errorDistribution: { timeout: 8 },
    latencyPercentiles: { p50: 0.001, p95: 0.002, p99: 0.003 },
    latencyPercentilesSuccessful: { p50: 0.01, p95: 0.02, p99: 0.03 },
  }, 200);
  assert.equal(metrics.successPerSecond, 50);
  assert.equal(metrics.success, 100);
  assert.equal(metrics.unavailable, 40);
  assert.equal(metrics.httpErrors, 10);
  assert.equal(metrics.transportErrors, 8);
  assert.deepEqual(metrics.successLatencyMs, { p50: 10, p95: 20, p99: 30 });
});

test('sem sucessos, não apresenta percentis como se fossem zero', () => {
  const metrics = summarize({ summary: { total: 1 }, statusCodeDistribution: { 503: 100 }, errorDistribution: {} }, 201);
  assert.equal(metrics.successPerSecond, 0);
  assert.deepEqual(metrics.successLatencyMs, { p50: null, p95: null, p99: null });
});

test('status 2xx diferente do contrato invalida os percentis do cenário', () => {
  assert.throws(() => summarize({ summary: { total: 1 }, statusCodeDistribution: { 200: 2, 201: 2 } }, 201), /2xx inesperado/);
});

test('resultado sem duração utilizável é rejeitado', () => {
  assert.throws(() => summarize({ summary: { total: 0 }, statusCodeDistribution: {} }, 200), /inválido/);
});
