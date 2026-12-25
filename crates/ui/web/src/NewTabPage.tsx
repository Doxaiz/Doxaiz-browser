// Doxaiz's built-in new-tab page: a centered search and Tableau layout
// informed by Yandex Browser's public new-tab reference.
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { Favicon } from "./Favicon";
import { storeImage, userImageUrl } from "./backgrounds";
import { BookmarkIcon, Close, Dots, DownloadIcon, HistoryIcon, Plus, Search, SettingsIcon } from "./Icons";
import { ContextMenu, type MenuItem } from "./ContextMenu";
import { menuOf } from "./menus";
import { applyAppearance, favoriteShows, hostOf, lookOf, send, subscribe, type TabItem, type UiState } from "./bridge";
import { t } from "./i18n";
import { clampRestoreIndex, moveIndexInFullOrder, visiblePosition, type TileSide } from "./favoriteOrder";
import { COMPACT_TABLEAU_TILES, DEFAULT_LAYOUT, expandsOnWheel, parseLayoutJson, readLayout, serializeLayout, TABLEAU_LAYOUT_KEY, type TableauBackdrop, type TableauLayout, type TableauView } from "./newTabLayout";

export function NewTabPage() {
  const [state, setState] = useState<UiState | null>(null);
  const [query, setQuery] = useState("");
  const [layout, setLayout] = useState<TableauLayout>(readLayout);
  const [customizing, setCustomizing] = useState(false);
  const [tableauExpanded, setTableauExpanded] = useState(false);
  const [backgroundError, setBackgroundError] = useState<string | null>(null);
  const [addingTile, setAddingTile] = useState(false);
  const [editingTile, setEditingTile] = useState<TabItem | null>(null);
  const [tileAddress, setTileAddress] = useState("");
  const [tileTitle, setTileTitle] = useState("");
  const [tileError, setTileError] = useState<string | null>(null);
  const [tileSaving, setTileSaving] = useState(false);
  const [now, setNow] = useState(() => new Date());
  const [draggedTile, setDraggedTile] = useState<string | null>(null);
  const [tileDrop, setTileDrop] = useState<{ id: string; side: TileSide } | null>(null);
  const [reorderAnnouncement, setReorderAnnouncement] = useState("");
  const [moveError, setMoveError] = useState<string | null>(null);
  const [tileMenu, setTileMenu] = useState<{ id: string; x: number; y: number; items: MenuItem[] } | null>(null);
  const [removedTile, setRemovedTile] = useState<{ url: string; displayTitle: string; title?: string; profileId: string; favoriteIndex: number } | null>(null);
  // An undo in flight: a second click must not restore the tile twice.
  const [undoing, setUndoing] = useState(false);
  const customizePanelRef = useRef<HTMLDivElement>(null);
  const customizeButtonRef = useRef<HTMLButtonElement>(null);
  const searchInputRef = useRef<HTMLInputElement>(null);
  const backgroundInputRef = useRef<HTMLInputElement>(null);
  const addTileButtonRef = useRef<HTMLButtonElement>(null);
  const addTilePanelRef = useRef<HTMLFormElement>(null);
  const tableauRef = useRef<HTMLDivElement>(null);
  const customizationWasOpenRef = useRef(false);
  const closeCustomization = useCallback((restoreFocus = false) => {
    setCustomizing(false);
    setAddingTile(false);
    setEditingTile(null);
    setTileAddress("");
    setTileTitle("");
    setTileError(null);
    setBackgroundError(null);
    if (restoreFocus) customizeButtonRef.current?.focus();
  }, []);
  useEffect(() => subscribe(setState), []);
  // Keep text size and density in sync when Settings changes them while this
  // page is open. The initial get_state below handles the first paint; these
  // values also have to follow later state pushes.
  const textScale = state?.settings.appearance.text_scale;
  const density = state?.settings.appearance.density;
  useLayoutEffect(() => {
    if (textScale !== undefined && density !== undefined) {
      applyAppearance({ text_scale: textScale, density });
    }
  }, [textScale, density]);
  useEffect(() => {
    let timer = 0;
    const updateClock = () => {
      const current = new Date();
      setNow(current);
      const untilNextMinute = 60_000 - current.getSeconds() * 1_000 - current.getMilliseconds();
      timer = window.setTimeout(updateClock, untilNextMinute);
    };
    updateClock();
    return () => window.clearTimeout(timer);
  }, []);
  useEffect(() => {
    // While an undo runs, hold the countdown: a failed attempt re-arms it
    // when `undoing` clears.
    if (!removedTile || undoing) return;
    const timer = window.setTimeout(() => setRemovedTile(null), 7000);
    return () => window.clearTimeout(timer);
  }, [removedTile, undoing]);
  useEffect(() => {
    if (!moveError) return;
    const timer = window.setTimeout(() => setMoveError(null), 7000);
    return () => window.clearTimeout(timer);
  }, [moveError]);
  // Another open new-tab page changed the saved layout: follow it, so the
  // settings stay the same across pages. The `storage` event fires only in
  // other documents, never in the one that wrote.
  useEffect(() => {
    const onStorage = (event: StorageEvent) => {
      if (event.key !== null && event.key !== TABLEAU_LAYOUT_KEY) return;
      setLayout(parseLayoutJson(event.newValue));
    };
    window.addEventListener("storage", onStorage);
    return () => window.removeEventListener("storage", onStorage);
  }, []);
  useEffect(() => {
    const justOpened = customizing && !customizationWasOpenRef.current;
    customizationWasOpenRef.current = customizing;
    if (!justOpened || addingTile || editingTile) return;
    const frame = window.requestAnimationFrame(() => {
      customizePanelRef.current?.querySelector<HTMLElement>("button:not(:disabled)")?.focus();
    });
    return () => window.cancelAnimationFrame(frame);
  }, [customizing, addingTile, editingTile]);
  useEffect(() => {
    document.title = t("page.new_tab.title");
    send({ cmd: "get_state" }).then((next) => {
      // Outside the browser (plain Vite dev) there is no host and the reply
      // is empty: keep the page usable without a state instead of throwing
      // on the missing settings.
      if (!next.settings) return;
      applyAppearance(next.settings.appearance);
      setState(next);
    });
  }, []);
  useEffect(() => {
    if (!customizing) return;
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Node)) return;
      if (
        customizePanelRef.current?.contains(target) ||
        customizeButtonRef.current?.contains(target) ||
        addTileButtonRef.current?.contains(target) ||
        addTilePanelRef.current?.contains(target) ||
        (target instanceof Element && target.closest(".newtab-tile-menu, .newtab-tile-remove, .newtab-undo-toast, .menu"))
      ) return;
      closeCustomization();
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      closeCustomization(true);
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [customizing, closeCustomization]);

  const activeSpace = state?.sidebar.spaces.find((space) => space.id === state.active_space);
  const spaceLook = state ? lookOf(state.settings.appearance, state.active_space) : undefined;
  const spaceBackgroundUrl = activeSpace && spaceLook?.empty_image != null
    ? userImageUrl("empty", activeSpace.id, spaceLook.empty_image)
    : null;
  const activeBackdrop: TableauBackdrop = layout.backdrop === "space" && !spaceBackgroundUrl ? "bloom" : layout.backdrop;
  const isPrivate = !!state?.private_space && state.active_space === state.private_space;
  const locale = document.documentElement.lang || undefined;
  const timeLabel = new Intl.DateTimeFormat(locale, {
    hour: "2-digit",
    minute: "2-digit",
    ...(layout.clockFormat === "locale" ? {} : { hourCycle: layout.clockFormat === "12h" ? "h12" : "h23" }),
  }).format(now);
  const dateLabel = new Intl.DateTimeFormat(locale, layout.dateFormat === "long"
    ? { weekday: "long", year: "numeric", month: "long", day: "numeric" }
    : { weekday: "short", month: "short", day: "numeric" }).format(now);
  const tiles = useMemo(() => {
    if (!state || isPrivate) return [];
    return state.sidebar.favorite_list
      .filter((tab) => favoriteShows(state.sidebar, tab, state.active_space))
      .filter((tab) => /^https?:\/\//i.test(tab.url));
  }, [state, isPrivate]);
  // Yandex's compact Tableau reveals the remaining tiles by scrolling up;
  // keep the explicit button as a discoverable alternative for touch and
  // keyboard users. React registers `wheel` as a passive listener, where
  // preventDefault is refused and the page would scroll along, so this is a
  // native non-passive listener on the Tableau itself.
  useEffect(() => {
    const node = tableauRef.current;
    if (!node) return;
    const onWheel = (event: WheelEvent) => {
      if (!expandsOnWheel(layout.view, tableauExpanded, customizing, tiles.length, event.deltaY)) return;
      event.preventDefault();
      setTableauExpanded(true);
    };
    node.addEventListener("wheel", onWheel, { passive: false });
    return () => node.removeEventListener("wheel", onWheel);
    // The div itself unmounts when the Tableau is hidden or a private space
    // is open, so those toggle the listener with the rest.
  }, [layout.view, layout.showTableau, tableauExpanded, customizing, tiles.length, isPrivate]);
  const clearSearch = () => {
    setQuery("");
    searchInputRef.current?.focus();
  };
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    const value = query.trim();
    if (!value) return;
    // The same address normalization as the browser's address bar: URLs open
    // directly, while plain text uses the user's configured search engine.
    void send({ cmd: "navigate", url: value });
  };
  const openTile = (tab: TabItem) => void send({ cmd: "navigate", url: tab.url });
  const removeTile = async (tab: TabItem) => {
    if (!activeSpace) return;
    setAddingTile(false);
    setEditingTile(null);
    setTileAddress("");
    setTileTitle("");
    setTileError(null);
    // The add tile only exists while customizing; from the tile menu alone
    // fall back to the customize button so focus does not drop to the body.
    (addTileButtonRef.current ?? customizeButtonRef.current)?.focus();
    try {
      await send({ cmd: "move_tab", id: tab.id, space: activeSpace.id, section: "today", index: 0 });
      setRemovedTile({ url: tab.url, displayTitle: tab.title || hostOf(tab.url), title: tab.custom_title ? tab.title : undefined, profileId: activeSpace.profile_id, favoriteIndex: Math.max(0, state?.sidebar.favorite_list.findIndex((favorite) => favorite.id === tab.id) ?? 0) });
    } catch {
      // A failed move leaves the favorite in place; do not offer a false undo.
    }
  };
  const undoRemoveTile = async () => {
    if (!removedTile || undoing) return;
    setUndoing(true);
    try {
      const added = await send({ cmd: "add_favorite", url: removedTile.url, profile: { id: removedTile.profileId }, title: removedTile.title });
      // Favorites may have changed since the removal: the original index can
      // now sit past the end of the list, so restore clamped into it.
      const length = state?.sidebar.favorite_list.length ?? removedTile.favoriteIndex;
      await send({ cmd: "move_favorite", id: added.id, index: clampRestoreIndex(removedTile.favoriteIndex, length) });
      (addTileButtonRef.current ?? customizeButtonRef.current)?.focus();
      setRemovedTile(null);
    } catch {
      // Keep the undo available so the user can retry while it is still visible.
    } finally {
      setUndoing(false);
    }
  };
  const openTileMenu = (event: React.MouseEvent, tab: TabItem) => {
    event.preventDefault();
    const items = menuOf({
      page: [
        { label: t("commandBar.hints.open_new_tab"), onClick: () => send({ cmd: "new_tab", url: tab.url }) },
        { label: t("library.bookmarks.open_in_background"), onClick: () => send({ cmd: "new_tab", url: tab.url, background: true }) },
        { label: t("sidebar.tab_menu.copy_link"), onClick: () => navigator.clipboard?.writeText(tab.url) },
      ],
      edit: [
        { label: t("page.new_tab.move_tile_earlier"), disabled: tiles.findIndex((tile) => tile.id === tab.id) <= 0, onClick: () => {
          const index = tiles.findIndex((tile) => tile.id === tab.id);
          const target = tiles[index - 1];
          if (target) reorderTile(tab.id, target.id, "before");
        } },
        { label: t("page.new_tab.move_tile_later"), disabled: tiles.findIndex((tile) => tile.id === tab.id) >= tiles.length - 1, onClick: () => {
          const index = tiles.findIndex((tile) => tile.id === tab.id);
          const target = tiles[index + 1];
          if (index >= 0 && target) reorderTile(tab.id, target.id, "after");
        } },
        { label: t("common.rename"), onClick: () => { setCustomizing(true); setAddingTile(false); setEditingTile(tab); setTileAddress(""); setTileTitle(tab.custom_title ? tab.title : ""); setTileError(null); } },
        { label: t("sidebar.tab_menu.duplicate_favorite"), onClick: () => send({ cmd: "duplicate_favorite", id: tab.id }) },
      ],
      remove: activeSpace && [{ label: t("sidebar.tab_menu.remove_from_favorites"), danger: true, onClick: () => removeTile(tab) }],
    });
    const rect = event.currentTarget.getBoundingClientRect();
    setTileMenu({ id: tab.id, x: event.clientX || rect.right, y: event.clientY || rect.top, items });
  };
  function reorderTile(id: string, targetId: string, side: TileSide) {
    if (!state) return;
    // Favorite order is shared across spaces and profiles. Anchor the moved
    // tile to the target's position in that full order, not just the visible
    // subset on this Tableau (favoriteOrder.ts keeps that math testable).
    const fullOrder = state.sidebar.favorite_list.map((tab) => tab.id);
    const index = moveIndexInFullOrder(fullOrder, id, targetId, side);
    if (index == null) return;
    const visibleOrder = tiles.filter((tile) => tile.id !== id).map((tile) => tile.id);
    const position = visiblePosition(visibleOrder, targetId, side);
    const moved = tiles.find((tile) => tile.id === id);
    void send({ cmd: "move_favorite", id, index }).then(
      () => {
        setMoveError(null);
        if (position != null && moved) {
          setReorderAnnouncement(t("page.new_tab.tile_moved", { title: moved.title || hostOf(moved.url), position, count: tiles.length }));
        }
      },
      () => {
        // The tile stays where it was; say so instead of leaving the
        // announcement silent or claiming a move that did not happen.
        setReorderAnnouncement("");
        setMoveError(t("page.new_tab.move_failed"));
      },
    );
  }
  const addTile = async (event: React.FormEvent) => {
    event.preventDefault();
    const address = tileAddress.trim();
    if ((!editingTile && !address) || tileSaving) return;
    setTileSaving(true);
    setTileError(null);
    try {
      if (editingTile) {
        await send({ cmd: "rename_tab", id: editingTile.id, title: tileTitle.trim() });
        setEditingTile(null);
      } else {
        await send({
          cmd: "add_favorite",
          url: address,
          profile: activeSpace ? { id: activeSpace.profile_id } : undefined,
          title: tileTitle.trim() || undefined,
        });
        setTileAddress("");
        setAddingTile(false);
      }
      setTileTitle("");
      (addTileButtonRef.current ?? customizeButtonRef.current)?.focus();
    } catch (error) {
      setTileError(error instanceof Error ? error.message : String(error));
    } finally {
      setTileSaving(false);
    }
  };
  const cancelAddTile = () => {
    setAddingTile(false);
    setEditingTile(null);
    setTileAddress("");
    setTileTitle("");
    setTileError(null);
    (addTileButtonRef.current ?? customizeButtonRef.current)?.focus();
  };
  const beginAddTile = () => {
    setCustomizing(true);
    setEditingTile(null);
    setAddingTile(true);
    setTileAddress("");
    setTileTitle("");
    setTileError(null);
  };
  useEffect(() => {
    // The menu and drag state name tiles of the space that was current;
    // they must not survive a switch to another space.
    setTableauExpanded(false);
    setTileMenu(null);
    setDraggedTile(null);
    setTileDrop(null);
    setMoveError(null);
  }, [state?.active_space]);
  useEffect(() => {
    if (!isPrivate) return;
    setCustomizing(false);
    setAddingTile(false);
    setEditingTile(null);
    setTileAddress("");
    setTileTitle("");
    setTileError(null);
    setReorderAnnouncement("");
    setMoveError(null);
    setTileMenu(null);
  }, [isPrivate, state?.active_space]);
  const updateLayout = (patch: Partial<TableauLayout>) => {
    setLayout((current) => {
      const next = { ...current, ...patch };
      try { localStorage.setItem(TABLEAU_LAYOUT_KEY, serializeLayout(next)); } catch { /* Keep the page usable if storage is unavailable. */ }
      return next;
    });
  };
  const setTableauView = (view: TableauView) => {
    setTableauExpanded(false);
    updateLayout({ view });
  };
  const visibleTiles = layout.view === "compact" && !tableauExpanded && !customizing
    ? tiles.slice(0, COMPACT_TABLEAU_TILES)
    : tiles;
  const quickActionOptions = [
    { label: t("sidebar.library_button.history"), command: "history", Icon: HistoryIcon, enabled: layout.showHistory, toggle: () => updateLayout({ showHistory: !layout.showHistory }) },
    { label: t("sidebar.library_button.bookmarks"), command: "bookmarks", Icon: BookmarkIcon, enabled: layout.showBookmarks, toggle: () => updateLayout({ showBookmarks: !layout.showBookmarks }) },
    { label: t("sidebar.library_button.downloads"), command: "downloads", Icon: DownloadIcon, enabled: layout.showDownloads, toggle: () => updateLayout({ showDownloads: !layout.showDownloads }) },
  ] as const;
  const quickActions = quickActionOptions.filter(({ enabled }) => enabled);
  const allQuickLinksVisible = quickActionOptions.every(({ enabled }) => enabled);
  const toggleAllQuickLinks = () => {
    const show = !allQuickLinksVisible;
    updateLayout({ showHistory: show, showBookmarks: show, showDownloads: show });
  };
  const visibilityOptions = [
    { label: t("page.new_tab.show_clock"), enabled: layout.showClock, toggle: () => updateLayout({ showClock: !layout.showClock }) },
    { label: t("page.new_tab.show_date"), enabled: layout.showDate, toggle: () => updateLayout({ showDate: !layout.showDate }) },

    { label: t("page.new_tab.show_tableau"), enabled: layout.showTableau, toggle: () => {
      if (layout.showTableau) {
        setAddingTile(false);
        setEditingTile(null);
        setTileAddress("");
        setTileTitle("");
        setTileError(null);
      }
      updateLayout({ showTableau: !layout.showTableau });
    } },
  ] as const;

  return (
    <main className="newtab-page" data-backdrop={activeBackdrop} aria-label={t("page.new_tab.title")}>
      <div
        className="newtab-atmosphere"
        aria-hidden="true"
        style={activeBackdrop === "space" && spaceBackgroundUrl ? {
          backgroundImage: `linear-gradient(180deg, color-mix(in srgb, var(--surface-2) 12%, transparent), color-mix(in srgb, var(--surface-2) 38%, transparent)), url("${spaceBackgroundUrl}")`,
          backgroundSize: "cover",
          backgroundPosition: "center",
          backgroundRepeat: "no-repeat",
        } : undefined}
      />
      <div className="newtab-content">
        {(layout.showClock || layout.showDate) && (
          <div className="newtab-clock">
            {layout.showClock && <time dateTime={now.toISOString()}>{timeLabel}</time>}
            {layout.showDate && <span>{dateLabel}</span>}
          </div>
        )}
        <form className="newtab-search" role="search" onSubmit={submit}>
          <Search width={20} height={20} aria-hidden="true" />
          <input
            ref={searchInputRef}
            aria-label={t("page.new_tab.search_label")}
            placeholder={t("page.new_tab.search_placeholder")}
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            onKeyDown={(event) => {
              if (event.key !== "Escape" || !query) return;
              event.preventDefault();
              event.stopPropagation();
              clearSearch();
            }}
            autoFocus
            autoComplete="off"
            spellCheck={false}
          />
          {query && <button className="newtab-search-clear" type="button" aria-label={t("page.new_tab.clear_search")} onClick={clearSearch}>×</button>}
        </form>
        {quickActions.length > 0 && (
          <nav className="newtab-quick-actions" aria-label={t("sidebar.library_button.label")}>
            {quickActions.map(({ label, command, Icon }) => (
              <button key={command} type="button" className="newtab-quick-action" onClick={() => send({ cmd: "shortcut", shortcut: command })}>
                <span className="newtab-quick-icon" aria-hidden="true"><Icon width={16} height={16} /></span>
                <span>{label}</span>
              </button>
            ))}
          </nav>
        )}

        {!isPrivate && layout.showTableau && (
          <section className="newtab-tableau-wrap" aria-label={t("page.new_tab.tableau")}>
            <span className="sr-only" role="status" aria-live="polite" aria-atomic="true">{reorderAnnouncement}</span>
            {moveError && <p className="newtab-add-error" role="alert">{moveError}</p>}
            {tiles.length === 0 && (
              <div className="newtab-empty">
                <span>{t("page.new_tab.empty_tableau")}</span>
                {!customizing && (
                  <button type="button" className="newtab-empty-action" onClick={beginAddTile}>
                    <Plus width={15} height={15} aria-hidden="true" />
                    {t("page.new_tab.add_site")}
                  </button>
                )}
              </div>
            )}
            <div
              ref={tableauRef}
              className="newtab-tableau"
              data-size={layout.size}
              data-width={layout.width}
            >
              {visibleTiles.map((tab) => (
                <div key={tab.id} className="newtab-tile-item" data-editing={customizing || undefined}>
                <button
                  className="newtab-tile"
                  draggable
                  aria-keyshortcuts="Alt+Shift+ArrowLeft Alt+Shift+ArrowRight"
                  data-dragging={draggedTile === tab.id || undefined}
                  data-drop-before={tileDrop?.id === tab.id && tileDrop.side === "before" || undefined}
                  data-drop-after={tileDrop?.id === tab.id && tileDrop.side === "after" || undefined}
                  onClick={() => openTile(tab)}
                  onContextMenu={(event) => openTileMenu(event, tab)}
                  onKeyDown={(event) => {
                    if (!event.altKey || !event.shiftKey || (event.key !== "ArrowLeft" && event.key !== "ArrowRight")) return;
                    const index = tiles.findIndex((tile) => tile.id === tab.id);
                    const direction = event.key === "ArrowLeft" ? -1 : 1;
                    const target = tiles[index + direction];
                    event.preventDefault();
                    if (target) reorderTile(tab.id, target.id, direction < 0 ? "before" : "after");
                  }}
                  onDragStart={(event) => {
                    event.dataTransfer.effectAllowed = "move";
                    event.dataTransfer.setData("text/plain", tab.id);
                    setDraggedTile(tab.id);
                  }}
                  onDragOver={(event) => {
                    if (!draggedTile || draggedTile === tab.id) return;
                    event.preventDefault();
                    event.dataTransfer.dropEffect = "move";
                    const rect = event.currentTarget.getBoundingClientRect();
                    const side = event.clientX < rect.left + rect.width / 2 ? "before" : "after";
                    setTileDrop((current) => current?.id === tab.id && current.side === side ? current : { id: tab.id, side });
                  }}
                  onDragLeave={(event) => {
                    if (!event.currentTarget.contains(event.relatedTarget as Node)) setTileDrop(null);
                  }}
                  onDrop={(event) => {
                    event.preventDefault();
                    const id = event.dataTransfer.getData("text/plain") || draggedTile;
                    const rect = event.currentTarget.getBoundingClientRect();
                    const side = event.clientX < rect.left + rect.width / 2 ? "before" : "after";
                    if (id) reorderTile(id, tab.id, side);
                    setDraggedTile(null);
                    setTileDrop(null);
                  }}
                  onDragEnd={() => { setDraggedTile(null); setTileDrop(null); }}
                  title={`${tab.title || hostOf(tab.url)} · ${t("page.new_tab.tile_reorder_hint")}`}
                >
                  <Favicon url={tab.url} />
                  <span>{tab.title || hostOf(tab.url)}</span>
                </button>
                {customizing && activeSpace && (
                  <>
                  <button
                    type="button"
                    className="newtab-tile-menu"
                    aria-label={`${t("common.more")}: ${tab.title || hostOf(tab.url)}`}
                    aria-haspopup="menu"
                    aria-expanded={tileMenu?.id === tab.id}
                    title={t("common.more")}
                    onClick={(event) => openTileMenu(event, tab)}
                  >
                    <Dots width={13} height={13} aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    className="newtab-tile-remove"
                    aria-label={`${t("sidebar.tab_menu.remove_from_favorites")}: ${tab.title || hostOf(tab.url)}`}
                    title={t("sidebar.tab_menu.remove_from_favorites")}
                    onClick={() => removeTile(tab)}
                  >
                    <Close width={13} height={13} aria-hidden="true" />
                  </button>
                  </>
                )}
                </div>
              ))}
              {customizing && (
                <div className="newtab-tile-item newtab-tile-add-item">
                  <button ref={addTileButtonRef} type="button" className="newtab-tile newtab-tile-add" title={t("page.new_tab.add_site")} onClick={beginAddTile}>
                    <Plus width={22} height={22} />
                    <span>{t("page.new_tab.add_site")}</span>
                  </button>
                </div>
              )}
            </div>
            {layout.view === "compact" && tiles.length > COMPACT_TABLEAU_TILES && !customizing && (
              <button type="button" className="newtab-tableau-toggle" aria-expanded={tableauExpanded} onClick={() => setTableauExpanded((expanded) => !expanded)}>
                {tableauExpanded ? t("page.new_tab.show_fewer_tiles") : t("page.new_tab.show_all_tiles", { count: tiles.length })}
              </button>
            )}
            {(addingTile || editingTile) && (
              <form
                ref={addTilePanelRef}
                className="newtab-add-panel"
                aria-label={editingTile ? t("common.rename") : t("page.new_tab.add_site")}
                onSubmit={(event) => void addTile(event)}
                onKeyDown={(event) => {
                  if (event.key === "Escape") {
                    event.preventDefault();
                    event.stopPropagation();
                    cancelAddTile();
                  }
                }}
              >
                <strong>{editingTile ? t("common.rename") : t("page.new_tab.add_site")}</strong>
                {!editingTile && <input className="field" value={tileAddress} onChange={(event) => { setTileAddress(event.target.value); setTileError(null); }} placeholder={t("page.new_tab.site_address")} aria-label={t("page.new_tab.site_address")} autoFocus maxLength={2048} disabled={tileSaving} />}
                <input className="field" value={tileTitle} onChange={(event) => { setTileTitle(event.target.value); setTileError(null); }} placeholder={t("page.new_tab.site_name")} aria-label={t("page.new_tab.site_name")} autoFocus={!!editingTile} maxLength={80} disabled={tileSaving} />
                {tileError && <p className="newtab-add-error" role="alert">{tileError}</p>}
                <div className="newtab-add-actions">
                  <button type="button" className="btn sm ghost" onClick={cancelAddTile}>{t("common.cancel")}</button>
                  <button type="submit" className="btn sm primary" disabled={(!editingTile && !tileAddress.trim()) || tileSaving}>{tileSaving ? t("common.loading") : editingTile ? t("common.save") : t("common.add")}</button>
                </div>
              </form>
            )}
          </section>
        )}
      </div>

      {!isPrivate && (
        <>
          {customizing && (
            <div ref={customizePanelRef} id="newtab-customize-panel" className="newtab-customize-panel" role="dialog" aria-modal="false" aria-label={t("page.new_tab.customize")}>
              <div className="newtab-setting">
                <span>{t("page.new_tab.visible_blocks")}</span>
                <div className="newtab-visibility-list">
                  {visibilityOptions.map(({ label, enabled, toggle }) => (
                    <button key={label} type="button" className="newtab-visibility-option" aria-pressed={enabled} onClick={toggle}>
                      <span>{label}</span>
                      <span className="newtab-switch" data-on={enabled || undefined} aria-hidden="true"><i /></span>
                    </button>
                  ))}
                </div>
              </div>
              <div className="newtab-setting">
                <div className="newtab-setting-heading">
                  <span>{t("page.new_tab.show_quick_actions")}</span>
                  <button type="button" className="newtab-setting-action" onClick={toggleAllQuickLinks}>
                    {allQuickLinksVisible ? t("page.new_tab.hide_all_quick_links") : t("page.new_tab.show_all_quick_links")}
                  </button>
                </div>
                <div className="newtab-visibility-list">
                  {quickActionOptions.map(({ label, enabled, toggle }) => (
                    <button key={label} type="button" className="newtab-visibility-option" aria-pressed={enabled} onClick={toggle}>
                      <span>{label}</span>
                      <span className="newtab-switch" data-on={enabled || undefined} aria-hidden="true"><i /></span>
                    </button>
                  ))}
                </div>
              </div>
              <div className="newtab-setting">
                <span>{t("page.new_tab.clock_format")}</span>
                <div className="newtab-segment">
                  {(["locale", "12h", "24h"] as const).map((format) => (
                    <button key={format} type="button" aria-pressed={layout.clockFormat === format} data-active={layout.clockFormat === format || undefined} onClick={() => updateLayout({ clockFormat: format })}>
                      {t(`page.new_tab.clock_${format}`)}
                    </button>
                  ))}
                </div>
              </div>
              <div className="newtab-setting">
                <span>{t("page.new_tab.date_format")}</span>
                <div className="newtab-segment">
                  {(["short", "long"] as const).map((format) => (
                    <button key={format} type="button" aria-pressed={layout.dateFormat === format} data-active={layout.dateFormat === format || undefined} onClick={() => updateLayout({ dateFormat: format })}>
                      {t(`page.new_tab.date_${format}`)}
                    </button>
                  ))}
                </div>
              </div>
              <div className="newtab-setting">
                <span>{t("page.new_tab.tableau_view")}</span>
                <div className="newtab-segment">
                  {(["full", "compact"] as const).map((view) => (
                    <button key={view} type="button" aria-pressed={layout.view === view} data-active={layout.view === view || undefined} onClick={() => setTableauView(view)}>
                      {t(`page.new_tab.view_${view}`)}
                    </button>
                  ))}
                </div>
              </div>
              <div className="newtab-setting">
                <span>{t("page.new_tab.tile_size")}</span>
                <div className="newtab-segment">
                  {(["small", "medium", "large"] as const).map((size) => (
                    <button key={size} aria-pressed={layout.size === size} data-active={layout.size === size || undefined} onClick={() => updateLayout({ size })}>
                      {t(`page.new_tab.size_${size}`)}
                    </button>
                  ))}
                </div>
              </div>
              <div className="newtab-setting">
                <span>{t("page.new_tab.tableau_width")}</span>
                <div className="newtab-segment">
                  {(["narrow", "standard", "wide"] as const).map((width) => (
                    <button key={width} aria-pressed={layout.width === width} data-active={layout.width === width || undefined} onClick={() => updateLayout({ width })}>
                      {t(`page.new_tab.width_${width}`)}
                    </button>
                  ))}
                </div>
              </div>
              <div className="newtab-setting">
                <span>{t("page.new_tab.background")}</span>
                <div className="newtab-backdrops" role="group" aria-label={t("page.new_tab.background")}>
                  {(["bloom", "sky", "sand", "plain"] as const).map((backdrop) => (
                    <button key={backdrop} className="newtab-backdrop" data-backdrop={backdrop} data-active={activeBackdrop === backdrop || undefined} aria-label={t(`page.new_tab.backdrop_${backdrop}`)} aria-pressed={activeBackdrop === backdrop} title={t(`page.new_tab.backdrop_${backdrop}`)} onClick={() => updateLayout({ backdrop })} />
                  ))}
                  {spaceBackgroundUrl && (
                    <button
                      className="newtab-backdrop"
                      data-backdrop="space"
                      data-active={activeBackdrop === "space" || undefined}
                      aria-label={t("page.new_tab.backdrop_space")}
                      aria-pressed={activeBackdrop === "space"}
                      title={t("page.new_tab.backdrop_space")}
                      style={{ backgroundImage: `url("${spaceBackgroundUrl}")`, backgroundSize: "cover", backgroundPosition: "center" }}
                      onClick={() => updateLayout({ backdrop: "space" })}
                    />
                  )}
                </div>
                {activeSpace && (
                  <div className="flex flex-wrap items-center gap-2">
                    <button type="button" className="btn sm" onClick={() => backgroundInputRef.current?.click()}>
                      {spaceBackgroundUrl ? t("page.new_tab.change_background") : t("page.new_tab.choose_background")}
                    </button>
                    {spaceBackgroundUrl && (
                      <button type="button" className="btn sm ghost" onClick={() => void storeImage("empty", activeSpace.id, null, 2880).then(() => setBackgroundError(null), (error: unknown) => setBackgroundError(error instanceof Error ? error.message : t("page.new_tab.background_error")))}>
                        {t("page.new_tab.remove_background")}
                      </button>
                    )}
                    <input
                      ref={backgroundInputRef}
                      className="hidden"
                      type="file"
                      accept="image/*"
                      aria-label={t("page.new_tab.choose_background")}
                      onChange={(event) => {
                        const file = event.target.files?.[0];
                        event.target.value = "";
                        if (!file || !activeSpace) return;
                        void storeImage("empty", activeSpace.id, file, 2880).then(
                          () => {
                            setBackgroundError(null);
                            updateLayout({ backdrop: "space" });
                          },
                          (error: unknown) => setBackgroundError(error instanceof Error ? error.message : t("page.new_tab.background_error")),
                        );
                      }}
                    />
                    {backgroundError && <span className="newtab-add-error" role="alert">{backgroundError}</span>}
                  </div>
                )}
              </div>
              <div className="newtab-customize-footer">
                <button type="button" className="btn sm ghost" onClick={() => updateLayout(DEFAULT_LAYOUT)}>{t("page.new_tab.reset_layout")}</button>
                <button type="button" className="btn sm primary" onClick={() => closeCustomization(true)}>{t("common.done")}</button>
              </div>
            </div>
          )}
          <button
            ref={customizeButtonRef}
            className="newtab-customize"
            title={t("page.new_tab.customize")}
            aria-label={t("page.new_tab.customize")}
            aria-expanded={customizing}
            aria-controls="newtab-customize-panel"
            aria-haspopup="dialog"
            onClick={() => customizing ? closeCustomization() : setCustomizing(true)}
          >
            <SettingsIcon width={16} height={16} />
            <span>{t("page.new_tab.customize")}</span>
          </button>
        </>
      )}
      {!isPrivate && removedTile && (
        <div className="newtab-undo-toast">
          <span role="status" aria-live="polite">{t("page.new_tab.tile_removed", { title: removedTile.displayTitle })}</span>
          <button type="button" className="btn sm ghost" disabled={undoing} onClick={() => void undoRemoveTile()}>{t("page.new_tab.undo")}</button>
        </div>
      )}
      {tileMenu && <ContextMenu x={tileMenu.x} y={tileMenu.y} items={tileMenu.items} onClose={() => setTileMenu(null)} />}
    </main>
  );
}
