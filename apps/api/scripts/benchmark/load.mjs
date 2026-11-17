import { run } from './process.mjs';

export async function load(oha, origin, scenario, concurrency, phase, signal) {
  const args = [
    '--no-tui', '--output-format', 'json', '--stats-success-breakdown',
    '--http-version', '1.1', '--worker-threads', '2', '-t', '5s',
    '-c', String(concurrency), '-m', scenario.method,
    ...phase,
  ];
  if (scenario.body) args.push('-T', 'application/json', '-d', JSON.stringify(scenario.body));
  args.push(`${origin}${scenario.path}`);
  const output = await run(oha, args, { signal });
  return JSON.parse(output);
}
