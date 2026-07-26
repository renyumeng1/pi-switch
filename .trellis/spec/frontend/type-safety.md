# Frontend Type Safety

## Scenario: Rust-Owned Renderer Command Contract

### 1. Scope / Trigger

Apply this contract whenever a Tauri command, command result, IPC DTO, operation
state, or renderer transport changes. Rust is the source of truth and regenerates
`src/bindings/generated.ts` through `npm run bindings:generate`.

### 2. Signatures

```text
get_app_bootstrap(State<AppState>) -> Result<AppBootstrapDto, AppErrorDto>
BootstrapTransport.getBootstrap() -> Promise<AppBootstrapDto>
```

Production `TauriBootstrapTransport` calls only
`commands.getAppBootstrap()` from the generated module.

### 3. Contracts

```text
AppBootstrapDto
  appVersion: string
  environment: development | production | test
  piContext: PiContextDto
  recoveryRequired: boolean
  diagnosticsCount: number       # Rust u32

PiContextDto
  detection: checking | available | missing | unsupported | permissionDenied
  version: string | null
  projectLabel: string | null
  projectPathLabel: string | null
  trusted: boolean | null
  effectiveModelLabel: string | null
  scope: global | project | unavailable

AppErrorDto
  code: string
  message: string                # safe, user-facing
  field: string | null
  operationId: string | null
  retryable: boolean
  diagnosticId: string | null
```

`OperationStateDto` uses `number | null` only for Rust `u32` progress values.
Future token, byte, cost, or usage totals that may exceed JavaScript's safe
integer range require a separate lossless string/decimal contract; never map a
Rust `u64` to `number` implicitly.

Preview scenarios are runtime-validated with Zod and selected only when
`import.meta.env.DEV && !window.__TAURI_INTERNALS__`.

### 4. Validation & Error Matrix

| Condition | Required behavior |
| --- | --- |
| Generated result is `ok` | Return `result.data` unchanged |
| Generated result is `error` | Throw `AppCommandError` with stable fields |
| Tauri invoke throws a JavaScript `Error` | Propagate to the error boundary; do not cast it to DTO |
| Unknown preview scenario | Fall back to the truthful `missing` scenario |
| Query rejects with internal/canary text | Render localized `error.title`, never raw text |
| Production without Tauri internals | Do not load preview transport; boot failure is fatal |

### 5. Good / Base / Bad Cases

- Good: an available fixture renders version, safe project label, and model.
- Base: a missing fixture has nullable detail fields and scope `unavailable`.
- Bad: a component casts unknown JSON to `PiContextDto`, or displays
  `error.message` from an arbitrary rejection.

### 6. Tests Required

- Unit: generated command success returns the exact fixture.
- Unit: typed command error becomes `AppCommandError` with code/retry/diagnostic.
- Unit: preview selection is false for every production combination.
- Component: rejected transport renders stable copy and excludes canary text.
- CI: regenerate bindings and fail on a tracked diff.

### 7. Wrong vs Correct

#### Wrong

```ts
const value = (await invoke('get_app_bootstrap')) as AppBootstrapDto;
```

#### Correct

```ts
const result = await commands.getAppBootstrap();
if (result.status === 'error') throw new AppCommandError(result.error);
return result.data;
```

## TypeScript Rules

Strict mode, `noUncheckedIndexedAccess`, and `exactOptionalPropertyTypes` stay
enabled. Prefer discriminated unions, exhaustive switches, and runtime parsing
of URL/external values. Assertions require a boundary-level justification.

## Scenario: Pi Thinking Level And Provider Ultra Mapping

### 1. Scope / Trigger

Apply this contract whenever reasoning effort is observed, mutated, projected
through IPC, or labelled in the Models workspace.

### 2. Signatures

```text
ThinkingLevel = off | minimal | low | medium | high | xhigh | max
SetThinkingLevelInputDto { level, scope, sourceRevision }
ModelOptionDto.maxMapsToUltra: boolean
ModelProfileDto.maxMapsToUltra: boolean
models.json providers.<provider>.models[].thinkingLevelMap.max = max | ultra
```

### 3. Contracts

- `settings.json.defaultThinkingLevel` contains only the seven Pi 0.82 values;
  `ultra` never enters `ThinkingLevel`, settings IPC, or settings mutations.
- A missing scoped value inherits from the outer scope and ultimately falls
  back to Pi's `medium` default.
- Provider-native Ultra is model metadata. The renderer labels the `max` option
  `Ultra` only when the active scoped model reports `maxMapsToUltra: true`.
- Managed profiles encode the choice as `thinkingLevelMap.max = "ultra"`.
  Inventory code reads that field and never infers Ultra from a model ID.
- A global write verifies the global source even when a project override masks
  the effective value.

### 4. Validation & Error Matrix

| Condition | Required result |
| --- | --- |
| Pi level is one of the seven values | Typed observation/mutation succeeds |
| Pi level is `ultra` or unknown | Reject as an invalid settings value |
| Active model maps `max` to `ultra` | Highest option and capability row say `Ultra` |
| Active model has no explicit mapping | Highest option remains `Max` |
| Source revision changed | Return external-change state; do not overwrite |
| Project masks a global mutation | Verify global source, then report fresh effective state |

### 5. Good / Base / Bad Cases

- Good: Sol explicitly maps `max` to `ultra`; the UI displays `Ultra`, writes
  `defaultThinkingLevel: "max"`, and re-reads the scoped value.
- Base: a reasoning model has no map; the same selector displays and writes
  `max`.
- Bad: adding an eighth `ultra` enum member or treating every model whose ID
  contains `sol` as Ultra-capable.

### 6. Tests Required

- Rust DTO test proves `ThinkingLevel::from_pi_value("ultra")` is rejected.
- Rust document/service tests round-trip all seven values, preserve unrelated
  bytes, and verify a global value hidden by project scope.
- Rust inventory/profile tests project and persist `thinkingLevelMap.max`.
- Component/E2E tests cover both `Max` and `Ultra` labels, Chinese and English,
  and the `1280x800` / `960x640` reference layouts.

### 7. Wrong vs Correct

#### Wrong

```json
{ "defaultThinkingLevel": "ultra" }
```

#### Correct

```json
{
  "defaultThinkingLevel": "max",
  "models": [{ "id": "gpt-5.6-sol", "thinkingLevelMap": { "max": "ultra" } }]
}
```
