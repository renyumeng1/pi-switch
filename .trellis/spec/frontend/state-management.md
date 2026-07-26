# Frontend State Management

## State Categories

| State | Owner | Persistence |
| --- | --- | --- |
| Backend observations | TanStack Query | Query cache only |
| Locale/theme/sidebar preference | React provider or shell component | `localStorage`, non-sensitive only |
| Popover/open state | Owning component | None |
| Route | TanStack Router | URL/history |
| Preview scenario | Development transport | URL query, development only |

The renderer never persists credentials, Pi configuration, diagnostics payloads,
or operating-system handles in `localStorage`.

## Server State

- One `QueryClient` is created per `AppProviders` instance.
- Queries do not refetch on focus during desktop operation unless a feature has
  an explicit reason.
- Mutations default to no retry. Later mutation features must represent queued,
  running, awaiting-user, success, failure, cancellation, and recovery states.
- A recovery requirement is persistent page state or a banner, not a transient
  toast.

## Mutation Result Contract

Every Pi mutation command returns the fresh post-mutation inventory. The hook
seeds caches from that payload; it never invalidates and refetches after
success.

```typescript
function seedInventoryCaches(queryClient: QueryClient, inventory: ModelInventoryDto) {
  queryClient.setQueryData(modelInventoryQueryKey, inventory);
  queryClient.setQueryData<AppBootstrapDto>(bootstrapQueryKey, (old) =>
    old ? { ...old, piContext: inventory.piContext, diagnosticsCount: inventory.diagnostics.length } : old,
  );
}
```

- Every `useMutation.onSuccess` calls `seedInventoryCaches` with the returned
  inventory; derived caches (`app-bootstrap`) are patched in the same tick.
- The only permitted invalidation is `config.external_change` in `onError`:
  the file changed outside the app, so the cache is unknown.
- Manual refresh is `queryClient.fetchQuery` against the dedicated
  cache-bypassing command (`refresh_model_inventory`), not `invalidateQueries`.

**Why**: invalidate-and-refetch shows stale rows between switch and refetch,
doubles IPC, and breaks the one-click switching speed bar.

### Wrong vs Correct

```typescript
// Wrong: refetch after mutation
onSuccess: () => queryClient.invalidateQueries({ queryKey: modelInventoryQueryKey });

// Correct: seed from the mutation result
onSuccess: (result) => seedInventoryCaches(queryClient, result.inventory);
```

New mutation-bearing features (packages, prompts, MCP) follow the same shape:
command returns the fresh domain inventory, hook seeds it.

## Preference State

Locale and theme initialize lazily from safe local preferences, then fall back
to the operating-system language/color scheme. Effects update `html[lang]`,
`html[data-theme]`, and `color-scheme` without remounting the router.

## Common Mistakes

- Do not introduce a global state library for values already owned by Query,
  Router, or a small provider.
- Do not make preview fixtures the production fallback. Preview selection is
  exactly `development && !tauriAvailable`.
- Do not use a toast as the only representation of an error or recovery state.
