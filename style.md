# CaeloSet — Design system

Phase 1. The overview uses a compact session summary and preference cards. In narrow windows the same navigation moves into a drawer. Theme selection supports automatic, light and dark. Update this document with visual changes.

Search and categories on the left; breadcrumb, title and grouped settings right. Use a 240 px rail at 960 logical px (264 at 1200+), 28 px gutters, content capped at 880 px. Below 960 px use 20 px gutters and a responsive drawer; at 360 px use 16 px gutters, stacked actions and no horizontal scrolling. Verify at 360 × 640, 800 × 600, 1280 × 800 and at 200% text zoom. Hide or clearly label planned features.

| Token | Light | Dark | Optional Caelestia role |
|---|---|---|---|
| Window | #F7F7FC | #14151C | background |
| Card | #FFFFFF | #21222D | surfaceContainer |
| Elevated | #EDEEF8 | #2B2D3B | surfaceContainerHigh |
| Text | #1C1D2A | #ECECF7 | onSurface |
| Muted text | #505366 | #B9BDD2 | onSurfaceVariant |
| Outline | #75788D | #9197B1 | outline |
| Accent/focus | #384B9B | #BEC9FF | primary |
| On accent | #FFFFFF | #1E2E69 | onPrimary |
| Error | #A02535 | #FFB4BC | error |
| Success | #216645 | #98E0B8 | success |
| Warning | #754800 | #FFD18B | local |

When Caelestia is active, read scheme JSON from its XDG state directory, debounce directory changes and validate roles. Retain the last good palette on transient invalid data, otherwise use built-in light/dark or high contrast. Test 4.5:1 for body text and 3:1 for large text and meaningful controls/focus. No reliance on transparency, wallpaper, or color alone. See [Caelestia Shell](https://github.com/caelestia-dots/shell).

- System sans by default; with Caelestia prefer installed Google Sans Flex, then Rubik, Noto Sans and system fallback. System mono for diagnostics. Review fonts before bundling.
- Logical sizes/weights: 32/600 page title, 22/600 section, 16/600 row heading, 14/400 body, 12/500 metadata and 13/400 mono. Minimum 1.35 line height; wrap German and honor text scaling.
- Spacing: 4, 8, 12, 16, 20, 24, 28, 32, 48. Rows min 48 high, padding 12 vertical/16 horizontal. Radius 8 controls, 12 cards, 20 sheets. Focus ring 2 px with 2 px offset; targets at least 44 × 44 where practical.
- Original or approved 20/24 px semantic icons; no copied Windows icons or bundled shell assets. No images in core settings; gallery media only with reuse permission, attribution and static alternative.
- Device summary: stack a muted 14 px caption over a wrapping 16 px semibold plain-text value with a 4 px gap. Format usable memory in GiB with one localized decimal. Show unavailable values as text, never as zero.
- Preview updates: group running version, release source and one keyboard-accessible check action. Keep status in wrapping plain text. Show offered version, download size and localized notes only after signature verification. Development copies show an explanation instead of a disabled action. Below verified notes, stack full-width download and dismissal buttons. After verification, replace these with one discard action and say explicitly that nothing was installed.
- Update simulation (test fixture only): center a modal sheet up to 480 px wide with 16 px gutters, 16 px padding and 12 px gaps. Use the card and text palette, a 22 px test heading, plain 14 px scrollable package details and separate full-width 44 px actions. Focus Cancel initially and after review arrives; Escape dismisses. Requesting permission never confirms installation. Show the complete SHA-256 without elision. A live design must also retain verified source, size, notes, restart and recovery advice.
- Sound inventory: outputs, inputs and app playback form separate groups with 22 px headings and 24 px between groups. Plain-text names wrap. Show default, muted and paused as words alongside gain. Keep read-only levels visually distinct from sliders.
- Settings row: title, optional help, working control. One primary action per surface; danger actions state consequence. Design hover, pressed, selected, focused, disabled and pending states, with a reason when disabled. Job progress shows uncertainty honestly; errors explain a next step and allow expanding details.
- Dialogs show scope, consequences, cancel/confirm and safe default focus. Display countdown has Revert/Keep actions; rollback survives UI loss. Announce state changes without reading each elapsed second. Tab follows visuals, arrows navigate groups, Escape rejects pending display trials, and close restores focus.
- Motion: 100 ms feedback fade, 160 ms expand, 200 ms page change; ease-out entry/ease-in exit. Reduced motion removes spatial movement and transitions. No autoplay or functionality dependent on blur.
