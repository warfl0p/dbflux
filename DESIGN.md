---
version: alpha
name: DBFlux Desktop (fork)
description: >-
  The look of this fork of DBFlux, a keyboard-first database client built with
  GPUI. The reference is modern desktop tools such as Linear and Cursor, with
  DBeaver's conventions for working with a database: the sidebar and status
  bar on one neutral ground, the open document as one rounded darker card,
  sentence-case labels, real database logos, a blue accent used sparingly,
  and as little chrome as the task allows. Upstream's look
  (byzantine purple, 45 degree cut corners, floating islands, Archivo) is not
  the target here. Tokens below record the Dark palette at Default density,
  which is what ships. Source of truth is the `bolt` crate:
  crates/bolt/src/{tokens.rs,theme.rs,brand.rs,fonts.rs,colors/mod.rs}, with
  the accent supplied by crates/dbflux_components/src/theme.rs.
colors:
  desk: "#191A1B"
  background: "#121314"
  panel: "#191A1B"
  raised: "#232425"
  line: "#2B2C2E"
  line-2: "#3C3D40"
  row-divider: "#1F2021"
  strong: "#E4E4E6"
  foreground: "#CCCCCF"
  muted-foreground: "#9A9B9F"
  accent: "#7AA2F7"
  primary: "{colors.accent}"
  ring: "{colors.accent}"
  success: "#7BE0A0"
  info: "#6EA8FF"
  warning: "#FFC23D"
  danger: "#FF6B5E"
  cyan: "#6FD3D8"
  on-semantic: "#09090B"
  hover-wash: "rgba(255, 255, 255, 0.04)"
  alternating-row: "rgba(255, 255, 255, 0.035)"
  selected-item: "rgba(255, 255, 255, 0.08)"
  overlay: "rgba(18, 19, 20, 0.62)"
typography:
  body:
    fontFamily: "Ubuntu, Noto Sans, Cantarell, Archivo"
    fontSize: 13px
    fontWeight: 500
  label:
    fontFamily: "{typography.body.fontFamily}"
    fontSize: 11px
    fontWeight: 600
  code:
    fontFamily: JetBrains Mono
    fontSize: 13px
    fontWeight: 500
rounded:
  sm: 4px
  md: 6px
  lg: 8px
  full: 9999px
spacing:
  xs: 4px
  xxs: 6px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 24px
  card-inset: 6px
  control: 30px
  tree-row: 26px
  top-row: 35px
  sidebar-header: 35px
  filter-field: 26px
  status-bar: 24px
  grid-row: 27px
  grid-header: 30px
  menu-row: 26px
  rail-button: 28px
  palette-row: 24px
icons:
  ui: Material Symbols Outlined, weight 400 (resources/icons/ui)
  brands: full-color 32 px PNGs (resources/icons/brand-color), tinted SVG fallback (resources/icons/brand)
---

# DBFlux Desktop: the fork's look

This checkout is a fork whose look follows **modern desktop tools such as
Linear and Cursor**, not upstream DBFlux. How you work with a database follows
**DBeaver**: real database logos, results below or beside the editor. Pickers,
the command palette and keyboard behavior still follow VS Code. The approved
boards are `design/inset-card-overhaul-{dark,light}/`. This look is fork-only:
keep it out of upstream pull requests.

## Principles

1. **Ground and card.** The sidebar, activity rail and status bar sit on one
   neutral ground, and so does the header of the open document (title, context
   pickers, editor actions, bell). The document itself is one rounded card in
   the editor color below that header, inset 6 px from the window's right edge.
   There are no gaps or lines between panes.
2. **Calm, flat, neutral.** Panes are one flat gray. Regions are separated by a
   1 px line or a 1 px gap, never by shadow, gradient or a darker band. The only
   shadows are on floating things: menus, popovers, the command palette.
3. **The accent is rare.** Blue marks the focused input, the selected row of a
   picker, a primary button, a link, the caret. It is not used for section
   labels, selected tree rows, active rail buttons or decorative icons.
4. **Less chrome, more content.** Hide what VS Code hides: the document tab
   strip is off, a single result shows no result tab, footers and headers that
   only repeat information are removed. Give vertical space back to the
   document.
5. **Real logos, plain glyphs, no emoji.** Database and file brands use their
   own full-color logos, as in DBeaver. Interface glyphs are monochrome
   Material Symbols. An icon marks a state that needs attention (running,
   failed); idle states such as "Ready" or "0 background tasks" are plain text.
   Labels and titles are sentence case and drawn as written.
6. **Change only what was asked.** Do not swap in a named theme (Tokyo Night,
   One Dark, ...), shift the palette, or restyle neighbouring screens unless
   asked. A color change names the exact role and value it changes.

## Colors

### Dark (the shipped palette)

| Role | Value | Theme field / accessor | Use |
|---|---|---|---|
| ground / panel | `#191A1B` | `popover`, `sidebar`, `ChromeColors::desk` | the window ground: sidebar, activity rail, status bar, menus, modals |
| card / editor | `#121314` | `background`, `table`, `highlight_theme.style.editor_background` | the document card: the code editor, results, every open document |
| raised | `#232425` | `secondary` | secondary buttons, keycaps, chips |
| line | `#2B2C2E` | `border` | separators inside a pane, input edges |
| line-2 | `#3C3D40` | `input`, `muted` | control edges on raised surfaces, card and modal edges |
| row divider | `#1F2021` | `table_row_border` | grid row dividers |
| strong | `#E4E4E6` | `ChromeColors::strong` | titles, values, text on a selected picker row |
| body | `#CCCCCF` | `foreground` | body copy, labels of buttons |
| muted | `#9A9B9F` | `muted_foreground` | metadata, folders after a file name, section labels, inactive items |
| accent | `#7AA2F7` | `primary`, `ring`, `ChromeColors::tint` | focus border, caret, picker selection, primary button, links |
| success / info / warning / danger | `#7BE0A0` / `#6EA8FF` / `#FFC23D` / `#FF6B5E` | `success`, `info`, `warning`, `danger` | state only: connected, links and foreign keys, caution and primary keys, errors and production |

The user can override the accent in Settings; every rule above still holds
with their accent.

### Washes

| Wash | Dark | Where |
|---|---|---|
| hover | white 4 % | hovered rows, menu rows, ghost buttons |
| alternating row | white 3.5 % | every other grid row, visible across a wide grid |
| selected item | white 8 % (black 7 % on Light) | selected tree, sidebar and list row: a neutral lift, no accent bar, the row icon keeps its own color |
| selected grid row | accent wash (`table_active`) | the row holding the focused cell |
| picker selection | accent at 55 % (`PaletteMetrics::SELECTED_FILL_ALPHA`) | the selected row of the command palette, with strong text |
| scrim | `#121314` 62 % | behind modal dialogs only; quick pickers have none |

### Light

The Light palette (`Palette::light()` in `crates/bolt/src/theme.rs`) is still
upstream's lavender grays with the byzantine accent; it has not been reworked
toward VS Code Light yet. Keep it working, and do not restyle it unless asked.

## Typography

| Family | Resolved from | Use |
|---|---|---|
| interface | the first installed of Ubuntu, Noto Sans, Cantarell (VS Code's Linux stack), then bundled Archivo, unless the user picked a family in Settings | everything a person reads as interface |
| mono | JetBrains Mono, or the user's editor font | data: grid cells, queries, identifiers, keys, numeric readouts |

The interface font is drawn at its regular weight only for variable faces, which
is why Adwaita Sans is not in the stack.

Text roles are the `Text` constructors in `bolt::primitives::text`; base size is
13 px.

| Role | Size | Weight | Notes |
|---|---|---|---|
| `Text::title` | 20 px | 700 | page and window titles |
| `Text::heading` | 18 px | 700 | dialog and section headings |
| `Text::body`, `Text::body_sm` | 13 / 12 px | 500 | interface copy |
| `Text::label` | 11 px | 600 | sentence case as written, no tracking, muted. Never accent-colored |
| `Text::caption` | 12 px | 500 | metadata, muted |
| `Text::code`, `Text::key_hint` | 13 / 12 px | 500 | mono |

View titles in the sidebar header ("Connections", the workspace name) are
sentence case.

Sizes are rems from `tokens::ui(px)` so they follow the interface size setting;
see AGENTS.md § Font Size Scaling.

## Shapes

- **Rounded.** Controls round at 4 px, tree rows and menus at 6 px, the
  document card, popovers and modals at 8 px (`Radii::SM/MD/LG`).
- **`Chamfer` draws rounded rectangles.** The `Chamfer` primitive and the
  `ChamferCut` tokens keep their names, but in this fork they paint a rounded
  rectangle with a radius of half the cut plus one, at most 8 px. Keep using
  them through `Button`, `Input`, `surface`, `Kbd` and friends; never paint
  45 degree cuts.
- **One card.** The document is `Island::card()`: the card color, an 8 px
  radius and a 1 px white 5 % edge, directly under the 35 px document header
  and `IslandMetrics::CARD_INSET` from the right of the window. The desk is the panel color, so other panes show
  no gap.
- **Data is square.** Grid cells, rows, code and charts have no radius.

## Shell

```mermaid
flowchart TB
    subgraph body["Window: the ground with one document card"]
        direction LR
        subgraph sidebar["Sidebar on the ground, 290 px, resizable"]
            rail["Activity rail: a row of 28 px buttons on the sidebar fill"]
            tree["View title, filter field, tree"]
        end
        top["Header on the ground, 35 px: active document title, context pickers, editor actions, notifications bell"]
        subgraph document["Document card, inset 6 px from the right"]
            doc["The active document; results below or beside, no tab for a single result"]
        end
    end
    status["Status bar, 24 px: flat items on the ground"]
    body --> status
```

- **No title bar.** There is no command-search box or top bar. A
  client-decorated Linux window keeps a bare strip for its window controls.
- **Activity rail** is a horizontal row of 28 px ghost buttons at the top of the
  sidebar, on the sidebar's fill, and it hides with the sidebar. The active
  button takes the neutral selected wash, not the accent.
- **Sidebar**: a 35 px header with the view title and a ghost `+` button; a
  26 px filter field on the raised fill with no icon or keycap and an accent
  border while focused; 26 px tree rows inset 6 px from the sidebar edges, with
  a 6 px radius, 16 px twisties and full-color database logos, and a neutral
  selected row.
- **Connection state** sits at the right end of a profile row. A failed
  connection shows "Failed" and a red dot, and the dot's tooltip holds the
  error. While the row is hovered, Retry and Edit ghost buttons replace the
  label. Errors never add rows to the tree.
- **Document tab strip is off.** The 35 px top row shows the active
  document's title, its context pickers drawn as breadcrumbs (no box until
  hovered, interface font), the run summary and file state, and at the right
  end the editor actions as ghost icon buttons, as VS Code's editor title
  actions (all through `PaneHandle::title_bar_actions`). The editor text starts
  at the pane's left edge. Documents are switched with Ctrl+Tab and opened with
  Ctrl+P. Test builds keep the strip for the close-prompt tests.
- **Status bar**, as VS Code's: 24 px, items side by side with no fill at rest
  and the hover wash when clickable, in the interface font. Only the connection
  item keeps a tone wash, so a production connection still stands out.
- **Results**: the toolbar above the grid holds the search field, Refresh,
  the below/beside switch, maximize and hide; the 30 px footer under it
  holds the view switch (Grid | Record | JSON | Chart: Record is a
  presentation of the grid, so it is a switch option, not a toggle
  button), the row count and read-only note as plain text, Export and the
  run time. The result tab row only appears with more than one result, its
  tabs as chips on the raised fill. A two-button switch puts the results
  below or beside the editor, as DBeaver's layout toggle; the choice is one
  setting for every query editor. Segmented switches have the same 2 px
  space around and between their 26 px segments, on the hover wash. The
  grid has a 30 px header in the interface font, muted, with the column
  type as a faint icon before the name (the type text in its tooltip) and a
  sort arrow only on the sorted column (on hover otherwise); 27 px rows with
  a vertical line between columns, as in DBeaver; numbers right-aligned in
  the grid's orange; true and false as a green check and a red cross; NULL
  faint italic. Design: `design/grid-type-icons-dark/`.
- **Editor top row**: breadcrumb pickers, the environment tag, the plain
  "Saved" / "Unsaved" state (the path in its tooltip), then Explain,
  History and More. There is no Run button: Ctrl+Enter runs, and Run is in
  More; Cancel appears only while a query runs. No production banner row:
  the tag marks production and dangerous statements still ask first.
- **Connecting** shows no toast: the row's dot and the status bar say it;
  a toast appears only when a connection hook left warnings.
- **Menus** (context menus, add menus, dropdown lists): 26 px rows, 4 px
  vertical padding, text only (a full-color logo keeps its slot, action
  glyphs are not drawn), the highlighted row on the neutral selected wash,
  the header caption in the interface font, danger rows in red.
- **Floating surfaces** (toasts, modals): the panel fill with a line edge,
  no colored stripe or edge. A toast leads with a tone dot; a plain dialog
  has no header icon, a danger dialog a red one and a red primary button.
- **Status markers** are 7 px round dots everywhere; the loading indicator
  is the turning loader glyph in the muted color.
- **Lists in documents and dialogs** (audit, key-value, tasks, SSO):
  the neutral selected wash, never an accent bar.
- **Builder rails**: sections are muted headings with no icon or card edge;
  SQL keyword headings stay uppercase.
- **Windows**: the settings section and the connection manager sit on the
  card, their navigation on the ground; wizard steps are round badges in
  neutral colors.
- **Settings**: the navigation is a VS Code list: 26 px rows, the neutral
  selected wash and strong text on the active section, no accent bar or
  accent icon.

## Pickers: the command palette

The palette (`bolt::command_palette`) is VS Code's quick input, for Ctrl+P (Go
to file), Ctrl+Shift+P (commands), Ctrl+Tab (open editors) and Ctrl+R (recent
workspaces):

- a 600 px card 40 px below the top of the window, 6 px padding, 6 px corners,
  the large shadow, and **no scrim**;
- a 28 px query field with a 1 px accent border, 13 px text, and a placeholder
  that names the `>` and `@` scopes. No search icon, counter, `Esc` keycap or
  footer;
- 24 px rows: icon, name, muted folder after it, then right-aligned the
  qualifier, keycaps and, on the first row of a group, the group name
  ("Recently opened", "Commands"). A group after the first starts under a
  1 px line. No header rows;
- the selected row filled with the accent at 55 % and strong text;
- Ctrl+P lists recently opened files first, Ctrl+Tab lists open editors in
  most recently used order and opens the selection when Ctrl is released.

A new picker reuses this palette with its own `PaletteSection` and items; it
does not build another overlay.

## Icons

- **Interface glyphs** are Material Symbols Outlined at weight 400
  (`resources/icons/ui`, Apache-2.0), drawn monochrome in the muted or body
  color. Files keep their old Lucide names, so code refers to `AppIcon`
  variants, never paths.
- **Brands** (databases, languages) are full-color PNGs in
  `resources/icons/brand-color`, rendered at 32 px from devicon originals and
  drawn untinted. A brand whose original is unreadable on the dark sidebar
  (MariaDB, InfluxDB) keeps its tinted glyph from `resources/icons/brand`.
- Every icon is declared once in the `app_icons!` table in
  `crates/dbflux_components/src/icons/mod.rs`.

## Focus and selection

- Focus shows after keyboard input only, as the `bolt` focus ring in the
  accent. The palette's query field always shows its accent border.
- Selection is a fill, never a ring: neutral in trees and lists, accent in
  pickers and the data grid.

## Components

Build screens from `bolt` and `dbflux_components` components (`Button`,
`Input`, `Dropdown`, `Checkbox`, `Kbd`, `Badge`, `Text`, `surface`,
`menu_frame`, `ListRow`, `DataTable`, `ResultPanel`, `Modal`, `EmptyState`,
...). The full component map and the Bolt/product boundary are in
[docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md). A new visual need becomes a
token in `crates/bolt/src/tokens.rs` or a component, never a local style; the
style guardrail tests reject raw colors, bare spacing literals and pixel text
sizes.

Button choice follows VS Code: toolbar and row actions are **ghost** buttons;
a dialog has at most one primary button; the run button in the editor is a
ghost.

## Do's and Don'ts

- Do compare with VS Code before and after a visual change, and look at a
  screenshot of the running app before calling it done (see AGENTS.md §
  Verifying UI Changes with UI Automation).
- Do read colors from theme roles and `ChromeColors`, sizes from `tokens.rs`,
  text from `Text` roles.
- Do remove chrome that repeats information shown elsewhere.
- Don't add a scrim, a section header row or a footer to a picker.
- Don't color section labels, selected tree rows or rail buttons with the
  accent.
- Don't paint 45 degree cuts, floating islands, hairline pane outlines or
  shadows between panes.
- Don't uppercase labels or titles, and don't use Archivo, extra-bold or
  tracked labels.
- Don't use emoji, or the upstream purple mark, in the interface.
- Don't write Title Case labels in the locale files: sentence case, except
  product names (Parameter Store, Secrets Manager) and macOS menu items.
- Don't introduce a new palette, accent or named theme unasked.
- Don't change the syntax highlighting colors (`SyntaxColors::dark()` /
  `light()` in `crates/bolt/src/tokens.rs`, the keyword color from the
  accent tint) as part of any style work. They change only when a task asks
  for exactly that.
- Don't branch on the theme name in a component; read the role.

## Upstream references

Upstream's design canvas and its boards (`Isl*`, `P1*`, `AppByz*`) describe the
byzantine, cut-corner look. Use them for what a screen contains, not for how it
looks.
