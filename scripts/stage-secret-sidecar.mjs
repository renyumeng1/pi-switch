import { copyFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { resolveCargo, runChecked } from './cargo-toolchain.mjs';

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const executableSuffix = process.platform === 'win32' ? '.exe' : '';
const { program: cargo, version } = resolveCargo(projectRoot);

const host = /^host:\s*(.+)$/m.exec(version)?.[1]?.trim();
if (!host) {
  throw new Error('Could not determine the Rust host target for the credential broker.');
}

const destinationDirectory = join(projectRoot, 'src-tauri', 'binaries');
const destination = join(destinationDirectory, `pi-switch-secret-${host}${executableSuffix}`);
mkdirSync(destinationDirectory, { recursive: true });

const createdPlaceholder = !existsSync(destination);
if (createdPlaceholder) writeFileSync(destination, '');
try {
  runChecked(
    cargo,
    [
      'build',
      '-p',
      'pi-switch',
      '--features',
      'secret-sidecar',
      '--bin',
      'pi-switch-secret',
      '--release',
    ],
    { cwd: projectRoot },
  );
} catch (error) {
  if (createdPlaceholder) rmSync(destination, { force: true });
  throw error;
}

const source = join(projectRoot, 'target', 'release', `pi-switch-secret${executableSuffix}`);
copyFileSync(source, destination);

const developmentDestination = join(
  projectRoot,
  'target',
  'debug',
  `pi-switch-secret${executableSuffix}`,
);
mkdirSync(dirname(developmentDestination), { recursive: true });
copyFileSync(source, developmentDestination);
