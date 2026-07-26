import { spawnSync } from 'node:child_process';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const npmCli = process.env.npm_execpath;
if (!npmCli) {
  throw new Error('Run the Tauri build through the project npm script.');
}

run(process.execPath, [npmCli, 'run', 'build']);
run(process.execPath, [resolve(projectRoot, 'scripts', 'stage-secret-sidecar.mjs')]);

function run(program, args) {
  const result = spawnSync(program, args, {
    cwd: projectRoot,
    stdio: 'inherit',
    windowsHide: true,
  });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`${program} exited with status ${String(result.status)}`);
  }
}
