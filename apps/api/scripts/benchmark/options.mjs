import { parseArgs } from 'node:util';

export function options(args = process.argv.slice(2)) {
  const { values } = parseArgs({ args, options: {
    duration: { type: 'string', default: '5' },
    repetitions: { type: 'string', default: '3' },
    concurrency: { type: 'string', default: '1,8,16,32' },
    warmup: { type: 'string', default: '64' },
    'log-level': { type: 'string', default: 'info' },
    help: { type: 'boolean', default: false },
  } });
  if (values.help) return { help: true };
  const integer = (value, name, max) => {
    const number = Number(value);
    if (!Number.isInteger(number) || number < 1 || number > max) {
      throw new Error(`${name} deve ser um inteiro entre 1 e ${max}.`);
    }
    return number;
  };
  if (!['info', 'warn'].includes(values['log-level'])) throw new Error('--log-level deve ser info ou warn.');
  return {
    duration: integer(values.duration, '--duration', 60),
    repetitions: integer(values.repetitions, '--repetitions', 10),
    concurrency: [...new Set(values.concurrency.split(',').map((value) => integer(value, '--concurrency', 64)))],
    warmup: integer(values.warmup, '--warmup', 1000),
    logLevel: values['log-level'],
  };
}

export const help = `Uso: pnpm bench:api [opções]
  --duration N          Segundos por medição (padrão: 5)
  --repetitions N       Repetições por cenário (padrão: 3)
  --concurrency LISTA   Conexões HTTP/1, de 1 a 64 (padrão: 1,8,16,32)
  --warmup N            Pedidos de aquecimento a c=1 (padrão: 64)
  --log-level NIVEL    info ou warn (padrão: info)
  --help               Exibe esta ajuda sem compilar ou iniciar processos`;
