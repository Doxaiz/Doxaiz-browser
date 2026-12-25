# New tab page

Doxaiz's own new tab page: a centred search over a choice of backdrops,
the clock and date, quick links, and the Tableau — the favourite sites of
the space in front. It is an original Doxaiz screen laid out after the
configurable new tabs of modern browsers, reusing no third-party page,
artwork or code. The address is `doxaiz://ui/newtab`.

## Opening

- New Tab (`Cmd+T`, File → New Tab, the New Tab row, "+" → New Tab) opens
  it when Settings → Tabs and archive → "New Tab opens" is "New tab page"
  (the default) or the profile has no extension that replaces the new tab
  page; an extension's page wins when chosen (`extensions.md`, "New tab
  page").
- An internal page is a singleton per space (`tabs.rs`,
  `open_url_below`): an open new tab page comes to the front instead of
  piling up copies.
- The private space opens the page too, with the Tableau, the customize
  button and the undo notice hidden (below).

## The page

- **Search** has the keyboard on open; the page's title is "New tab".
  Enter opens what is typed: an address as it is, plain text as a search
  with the engine of Settings → Search — the same normalisation as the
  address bar (`navigate`). Esc clears a typed query.
- **Clock and date** sit under the search, each behind its own switch. The
  time format is auto (the system's), 12-hour or 24-hour; the date format
  short (weekday, month, day) or long (weekday, date, month, year). The
  clock is set on the minute.
- **Text size and density** follow Settings → Appearance, including changes
  made while this page is open; later state updates apply them without a
  reload.
- **Quick links** — history, bookmarks, downloads — each switchable on its
  own; a click opens the sidebar's view of it, showing the sidebar first
  when it is hidden (`shortcut`). "Show all" / "Hide all" move them
  together.
- **Tableau** lists the favorites that show in the active space
  (`favorite_shows`), of http(s) addresses only. With none, the empty state
  offers "Add site".

## Customize

The button at the bottom right ("Customize Tableau") opens a panel of
independent settings. They are saved on the device in localStorage under
`doxaiz-newtab-layout-v1`, follow every open new tab page (the `storage`
event), and are neither synced nor per space:

- Show on new tab: clock, date, favorite sites — each its own switch.
- Quick links: each of the three, with "Show all" / "Hide all".
- Time format (auto, 12-hour, 24-hour) and date format (short, long).
- Tableau view: full, or compact — six tiles, the rest revealed by
  scrolling up over the Tableau or by "Show all N sites"; "Show fewer"
  folds it back.
- Tile size (small, medium, large) and Tableau width (narrow, standard,
  wide).
- Background: four gradients — the first follows the system's dark mode —
  or the space's own photo ("Choose a photo…", stored with the space,
  scaled to at most 2880 px; "Remove photo" drops it). Without a photo the
  space choice falls back to the first gradient.
- "Reset settings" restores the defaults. A layout saved before the quick
  links were split into three keeps them all on (migration).

Esc closes an open add or rename form first and the panel after it; a
click outside does the same. "Done" closes the panel and returns the
keyboard to the button.

## Tableau interactions

- Click opens the site in the current tab.
- Right-click, or the ⋯ on a tile while the panel is open, opens the tile
  menu: open in a new tab, open in the background, copy link, move earlier,
  move later, rename, duplicate, remove from favorites.
- Reordering: drag a tile onto another, or Alt+Shift+← / → on a focused
  tile. Favorites keep one order across spaces and profiles, so a move is
  anchored to the tile's place in that full order, not just the visible
  subset; the screen reader hears "Moved <title> to position <n> of <m>".
  A move the app refuses shows "Could not move the tile" and leaves the
  order as it was.
- While the panel is open every tile also shows ⋯ and ✕, and an "Add site"
  tile ends the row: add by address (a name is optional) or rename in
  place. The app's own error shows under the field, and a save in flight
  disables the form.

## Removing and undo

- Remove (menu or ✕) moves the favorite to Today of the space in front.
  A notice offers Undo for seven seconds; a failed removal offers none.
- Undo puts the site back at its old place in the favorite order, clamped
  to the list as it is now, one attempt at a time: while it runs the
  button is disabled, and a failure keeps the notice for a retry.
- The notice is hidden in the private space.

## Not built yet

- Layouts per space or per profile: the settings are one per device.
- A photo backdrop of the page's own; only the space's photo is offered.
- Quick links beyond history, bookmarks and downloads (the archive,
  pinned tabs).
- Dragging tiles by touch; the menu's move earlier / move later is the
  touch path.

Code: `crates/ui/web/src/NewTabPage.tsx` with the pure helpers
`newTabLayout.ts` and `favoriteOrder.ts` (unit tests in `*.test.mjs`, run
by `scripts/test.sh ui`); `crates/app/src/app/shortcuts.rs` (`new_tab`),
`tabs.rs` (`open_url_below`, internal-page singletons) and
`state/settings.rs` (`new_tab_opens`).
