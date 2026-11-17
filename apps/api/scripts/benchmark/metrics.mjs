export function summarize(raw, expectedStatus) {
  const statuses = raw.statusCodeDistribution;
  if (!statuses || !Number.isFinite(raw.summary?.total) || raw.summary.total <= 0) {
    throw new Error('Formato de resultado do oha inválido.');
  }
  const success = statuses[String(expectedStatus)] ?? 0;
  if (Object.keys(statuses).some((status) => Number(status) >= 200 && Number(status) < 300 && Number(status) !== expectedStatus)) {
    throw new Error('Status 2xx inesperado: os percentis do oha não representam apenas o status esperado.');
  }
  const unavailable = statuses['503'] ?? 0;
  const httpErrors = Object.entries(statuses).reduce((sum, [status, count]) => (
    Number(status) === expectedStatus || status === '503' ? sum : sum + count
  ), 0);
  const transportErrors = Object.values(raw.errorDistribution ?? {}).reduce((sum, count) => sum + count, 0);
  const latency = (percentile) => {
    const seconds = raw.latencyPercentilesSuccessful?.[percentile];
    if (success === 0) return null;
    if (!Number.isFinite(seconds)) throw new Error('O oha não retornou percentis de sucesso; confira --stats-success-breakdown.');
    return seconds * 1000;
  };
  return {
    seconds: raw.summary.total, success, unavailable, httpErrors, transportErrors,
    successPerSecond: success / raw.summary.total,
    successLatencyMs: { p50: latency('p50'), p95: latency('p95'), p99: latency('p99') },
    statuses, transportErrorDetails: raw.errorDistribution ?? {},
  };
}

export function resultLine(name, concurrency, repetition, metrics) {
  const ms = (value) => value === null ? 'n/a' : value.toFixed(2);
  return `${name} c=${concurrency} r=${repetition}: ${metrics.successPerSecond.toFixed(0)} sucessos/s; `
    + `p50/p95/p99=${ms(metrics.successLatencyMs.p50)}/${ms(metrics.successLatencyMs.p95)}/${ms(metrics.successLatencyMs.p99)} ms; `
    + `503=${metrics.unavailable}; outros HTTP=${metrics.httpErrors}; transporte=${metrics.transportErrors}`;
}
