import { spawnSync } from 'node:child_process';
import { delimiter, dirname, isAbsolute, join } from 'node:path';

export function resolveCargo(projectRoot) {
  const configuredCargo = process.env.PI_SWITCH_CARGO?.trim();
  const candidates = configuredCargo ? [configuredCargo] : cargoCandidates();

  for (const candidate of candidates) {
    const result = spawnSync(candidate, ['-vV'], {
      cwd: projectRoot,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
      windowsHide: true,
    });
    if (!result.error && result.status === 0 && result.stdout) {
      return { program: candidate, version: result.stdout };
    }
  }

  const suffix = configuredCargo
    ? ` The configured PI_SWITCH_CARGO path was not executable: ${configuredCargo}`
    : '';
  throw new Error(`Could not find a working Rust Cargo executable.${suffix}`);
}

export function runChecked(program, args, { cwd, capture = false }) {
  const environment = isAbsolute(program)
    ? {
        ...process.env,
        PATH: `${dirname(program)}${delimiter}${process.env.PATH ?? ''}`,
      }
    : process.env;
  const result = spawnSync(program, args, {
    cwd,
    encoding: 'utf8',
    env: environment,
    stdio: capture ? ['ignore', 'pipe', 'inherit'] : 'inherit',
    windowsHide: true,
  });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`${program} exited with status ${String(result.status)}`);
  }
  return result.stdout ?? '';
}

function cargoCandidates() {
  const executableSuffix = process.platform === 'win32' ? '.exe' : '';
  const candidates = [];
  const userHome = process.env.USERPROFILE ?? process.env.HOME;
  const scoopRoot = process.env.SCOOP ?? (userHome ? join(userHome, 'scoop') : null);

  if (process.platform === 'win32' && scoopRoot) {
    candidates.push(join(scoopRoot, 'apps', 'rust-msvc', 'current', 'bin', 'cargo.exe'));
  }
  if (userHome) {
    candidates.push(join(userHome, '.cargo', 'bin', `cargo${executableSuffix}`));
  }
  candidates.push('cargo');

  return [...new Set(candidates)];
}
