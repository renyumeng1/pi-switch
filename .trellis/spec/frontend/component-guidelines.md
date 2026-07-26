# Frontend Component Guidelines

## Component Structure

Use typed function components. Keep data observation in a query hook and derive
display state in the component without copying transport or DTO logic.

```tsx
interface RefreshButtonProps {
  label: string;
  pending?: boolean;
  onClick: () => void;
}

export function RefreshButton({ label, pending = false, onClick }: RefreshButtonProps) {
  // Stable icon-and-label control; no backend call is embedded here.
}
```

Use `PageHeader`, `StatusBadge`, `IconButton`, `RefreshButton`, and `StatePanel`
before adding another primitive. Use Lucide icons and give every icon-only
button an accessible label and tooltip.

## Props Conventions

- Define a named props interface next to the component.
- Prefer semantic variants such as `tone: 'warning' | 'danger'` over raw colors.
- Use `ReactNode` for real composition slots, not for arbitrary configuration.
- With `exactOptionalPropertyTypes`, omit an optional prop instead of passing
  `undefined` when the receiving API does not explicitly accept it.

## Styling Contract

- Tailwind supplies the reset/build pipeline; stable application layout lives
  in `src/styles.css` with semantic variables.
- The standard sidebar is `216px`, its rail is `56px`, and the context header is
  `44px`. Controls have stable heights so loading text cannot move layout.
- The application minimum viewport is `960x640`; the standard reference is
  `1280x800`. Dense tables may scroll inside their workspace, never expand the
  document viewport.
- Use full-width bands or unframed sections. Do not nest decorative cards, use
  gradients, or scale font sizes with viewport width.
- Light/dark colors must use semantic tokens and pass WCAG AA contrast checks.

## Accessibility

- Every page has one level-one heading.
- All 11 destinations remain native links and keyboard reachable.
- The current destination exposes `aria-current="page"`.
- Use native labels for selects, `role="alert"` only for actionable failures,
  and a skip link targeting `#main-content`.
- Tooltips for navigation are rendered only when the sidebar is collapsed.
- Respect `prefers-reduced-motion`; never depend on animation to convey state.

## Common Mistakes

- Do not display raw rejected `Error.message`; renderer errors use localized,
  stable copy so secrets and internal paths cannot reach the DOM.
- Do not claim a capability is active from fixture data. Placeholder pages show
  loading, unavailable, missing, read-only, permission, error, or recovery state.
- Do not make compact mode a CSS-only visual collapse while component state says
  expanded. Subscribe to `matchMedia` and derive one effective collapsed state.
