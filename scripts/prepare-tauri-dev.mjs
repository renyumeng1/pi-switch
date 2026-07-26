import { spawn, spawnSync } from 'node:child_process';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const npmCli = process.env.npm_execpath;
if (!npmCli) {
  throw new Error('Run Tauri development through the project npm script.');
}
const sidecar = spawnSync(
  process.execPath,
  [resolve(projectRoot, 'scripts', 'stage-secret-sidecar.mjs')],
  {
    cwd: projectRoot,
    stdio: 'inherit',
    windowsHide: true,
  },
);
if (sidecar.error) throw sidecar.error;
if (sidecar.status !== 0) process.exit(sidecar.status ?? 1);

const vite = spawn(process.execPath, [npmCli, 'run', 'dev'], {
  cwd: projectRoot,
  stdio: 'inherit',
  windowsHide: true,
});
for (const signal of ['SIGINT', 'SIGTERM']) {
  process.on(signal, () => vite.kill(signal));
}
vite.on('error', (error) => {
  throw error;
});
vite.on('exit', (code) => process.exit(code ?? 0));
