# Lumora Launcher — Apple HIG Design System

## Grounding
- **Product**: Lumora Launcher (Windows desktop launcher for Lumora Roleplay on FiveM, built with Rust + Tauri v2 + Vue 3 + Tailwind CSS v4).
- **Single Job**: Get players into Lumora Roleplay with confidence through live latency telemetry, pre-flight readiness checks, and one-click connect, while organizing maintenance and FiveM configuration cleanly.
- **Visual Direction**: Apple Dark Mode + Liquid Glass two-layer desktop architecture (macOS-inspired floating translucent chrome above neutral obsidian grouped surfaces), with Lumora Violet reserved intentionally for primary actions, active sidebar symbols, and live activity curves.

## Token System

| Role | Token | Value | Contrast vs Surface (`#14141d`) |
| --- | --- | --- | --- |
| Base Canvas | `--color-canvas` | `#0a0a0f` | — |
| Elevated Card | `--color-surface` | `#14141d` | — |
| Control Well / Inset | `--color-surface-inset` | `#101017` | — |
| Primary Label | `--color-ink` | `#f5f5f7` | **16.7:1** (AAA) |
| Secondary Label | `--color-ink-secondary` | `#b4b4c4` | **8.7:1** (AAA) |
| Tertiary / Muted Label | `--color-ink-muted` | `#8e8ea0` | **5.5:1** (AA) |
| Lumora Violet Accent | `--color-accent` | `#8b5cf6` | Primary CTA fill (`#ffffff` text) |
| Accent Vibrant Tint | `--color-accent-text` | `#c4b5fd` | **10.1:1** (AAA) |
| Semantic Good | `--color-good` | `#30d158` | Apple Dark System Green |
| Semantic Caution | `--color-warn` | `#ffd60a` | Apple Dark System Yellow |
| Semantic Destructive | `--color-bad` | `#ff453a` | Apple Dark System Red |

## Two-Layer Material Discipline (`liquid-glass.md`)
1. **Functional Layer (Liquid Glass)**: Floating inset sidebar (`.glass-sidebar`, `blur(28px) saturate(1.45)`), unified top toolbar (`.glass-toolbar`, `blur(24px) saturate(1.35)`), segmented control tracks (`.glass-segmented`), and modal sheets (`.glass-sheet`, `blur(32px) saturate(1.5)`).
2. **Content Layer (Opaque Grouped Surfaces)**: `.apple-card`, `.apple-card-hero`, and `.apple-inset` — never blurred or glassy, keeping typography, tables, and charts sharp.
3. **Accessibility Fallbacks**: Automatically drops `backdrop-filter` and raises border/surface contrast under `prefers-reduced-transparency: reduce` and `prefers-contrast: more`, and disables animations under `prefers-reduced-motion: reduce`.

## Desktop Conventions & Shortcuts
- **Sidebar** (`sidebars.md`): Collapsible floating source list (`Ctrl+B`); no critical actions pinned to the bottom edge. Live player count and FiveM path selector live in the top toolbar.
- **Settings** (`settings.md`): Fixed 5-pane segmented control (`Nickname`, `Global`, `Lumora`, `Graphics & Mods`, `Discord RPC`) that restores the last-viewed pane and opens via `Ctrl+,`.
- **Shortcuts**: `Ctrl+1` Play · `Ctrl+2` Community · `Ctrl+3` Maintenance · `Ctrl+4` / `Ctrl+,` Settings · `Ctrl+B` Toggle Sidebar · `Esc` Dismiss non-blocking sheet.
