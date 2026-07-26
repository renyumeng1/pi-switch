import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { resolveCargo, runChecked } from './cargo-toolchain.mjs';

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const { program } = resolveCargo(projectRoot);

runChecked(program, process.argv.slice(2), { cwd: projectRoot });
