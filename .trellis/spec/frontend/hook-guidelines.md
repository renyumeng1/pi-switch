# Frontend Hook Guidelines

## Custom Hook Patterns

- Name hooks `use<Name>` and keep them next to the boundary they own.
- Hooks return typed library state rather than rewrapping it into partial local
  copies without a behavioral reason.
- Browser subscriptions must be created in an effect and removed in its cleanup.

```tsx
useEffect(() => {
  const media = window.matchMedia(COMPACT_QUERY);
  const update = () => setCompact(media.matches);
  media.addEventListener('change', update);
  return () => media.removeEventListener('change', update);
}, []);
```

## Data Fetching

TanStack Query owns backend observations. Export stable query keys and obtain the
transport through context:

```ts
export const bootstrapQueryKey = ['app-bootstrap'] as const;

export function useBootstrapQuery() {
  const transport = useBootstrapTransport();
  return useQuery({
    queryKey: bootstrapQueryKey,
    queryFn: () => transport.getBootstrap(),
    retry: false,
    staleTime: 15_000,
  });
}
```

Startup observations do not retry silently. The page exposes a user-labelled
refresh action when retry is meaningful.

## Common Mistakes

- Do not call generated commands inside a component or a generic React effect.
- Do not mirror query data into local state; derive display values from the
  query result.
- Do not omit subscription cleanup or assume `matchMedia` is static after boot.
