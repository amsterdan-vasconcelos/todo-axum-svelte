import { paths, ensureTool } from './tools.mjs';

try {
  await ensureTool(await paths());
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
