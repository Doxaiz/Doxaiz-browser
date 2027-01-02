// The top bar (doxaiz://ui/topbar): with Settings → Appearance → Top bar
// on, it spans the window above the sidebar and the pages. Tabs occupy the
// first row; navigation, address and extensions occupy the second. Window
// buttons sit beside the tabs outside macOS. Empty space drags the window; a
// double-click there maximizes it.
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { AddressRow } from "./AddressRow";
import { Favicon } from "./Favicon";
import { record } from "./recorder";
import { Back, ChevronDown, Close, DownloadIcon, FolderIcon, Forward, Maximize, MenuIcon, Minus, Reload, SidebarIcon, Speaker, SpeakerOff, SplitIcon, UserIcon } from "./Icons";
import { UnreadCount } from "./UnreadCount";
import { PinnedExtensions, SLOT } from "./PinnedExtensions";
import { windowBackground } from "./backgrounds";
import { IS_LINUX, IS_MAC, accentCss, applyAppearance, dockedSide, findTab, hostOf, keyLabel, lookOf, onRecord, profileName, send, splitGroup, splitIds, subscribe, type Folder, type SidebarNode, type TabItem, type UiState } from "./bridge";
import type { MenuItem } from "./ContextMenu";
import { openMenuWindow } from "./menuWindow";
import { rich, t } from "./i18n";
import { keysHint } from "./settings/shortcutKeys";
import { dragging, dropTab, endDrag, indexAfterTaking, movedIds, startDrag } from "./dnd";
import { useSidebarShortcuts } from "./useSidebarShortcuts";

/** The least the address keeps beside pinned extensions, in points. */
const ADDRESS_MIN = 240;
/** What the navigation row holds besides the address and extensions: the
 * sidebar and navigation buttons, their gaps and the row's side padding. */
const RESERVED = 8 + 4 * SLOT + 3 * SLOT + 3 * 8 + 8;
const tabScrollBehavior = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth";

export function TopBar() {
  const [state, setState] = useState<UiState | null>(null);
  useEffect(() => subscribe(setState), []);
  useEffect(() => {
    send({ cmd: "get_state" }).then((s) => window.__magnetite?.setState(s));
  }, []);
  useSidebarShortcuts(false, () => {});
  useEffect(() => onRecord(() => void record()), []);
  // The window's width in points: how many pinned extensions fit depends on it.
  const [width, setWidth] = useState(window.innerWidth);
  const [dropTarget, setDropTarget] = useState<{ id: string; side: "left" | "right" } | null>(null);
  const tabListRef = useRef<HTMLDivElement>(null);
  const menuButtonRef = useRef<HTMLButtonElement>(null);
  const downloadsButtonRef = useRef<HTMLButtonElement>(null);
  const profileButtonRef = useRef<HTMLButtonElement>(null);
  const [tabScroll, setTabScroll] = useState({ left: false, right: false });
  const [selectedTabs, setSelectedTabs] = useState<ReadonlySet<string>>(new Set());
  const selectionAnchor = useRef<string | null>(null);
  const selectionSpace = useRef<string | null>(null);
  const flattenTabs = (nodes: SidebarNode[]): TabItem[] => nodes.flatMap((node) => node.kind === "tab" ? [node] : flattenTabs(node.children));
  const activeSpace = state?.active_space;
  const currentSpace = state?.sidebar.spaces.find((item) => item.id === activeSpace);
  const tabIdsKey = currentSpace ? [...flattenTabs(currentSpace.pinned), ...currentSpace.today].map((tab) => tab.id).join("\u0000") : "";
  useEffect(() => {
    if (!activeSpace) return;
    const changedSpace = selectionSpace.current !== null && selectionSpace.current !== activeSpace;
    selectionSpace.current = activeSpace;
    if (changedSpace) {
      selectionAnchor.current = null;
      setSelectedTabs(new Set());
      return;
    }
    const available = new Set(tabIdsKey ? tabIdsKey.split("\u0000") : []);
    setSelectedTabs((current) => {
      const kept = [...current].filter((id) => available.has(id));
      if (kept.length !== current.size) selectionAnchor.current = null;
      return kept.length === current.size ? current : new Set(kept);
    });
  }, [activeSpace, tabIdsKey]);
  const updateTabScroll = useCallback(() => {
    const list = tabListRef.current;
    if (!list) return;
    const next = { left: list.scrollLeft > 1, right: list.scrollLeft + list.clientWidth < list.scrollWidth - 1 };
    setTabScroll((current) => current.left === next.left && current.right === next.right ? current : next);
  }, []);
  useEffect(() => {
    const measure = () => setWidth(window.innerWidth);
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  }, []);
  useLayoutEffect(() => {
    const list = tabListRef.current;
    if (!list) return;
    const observer = new ResizeObserver(updateTabScroll);
    observer.observe(list);
    for (const tab of Array.from(list.children)) observer.observe(tab);
    updateTabScroll();
    return () => observer.disconnect();
  }, [updateTabScroll, width]);
  useLayoutEffect(() => updateTabScroll());
  useLayoutEffect(() => {
    const list = tabListRef.current;
    const active = list?.querySelector<HTMLElement>(".topbar-tab[data-active]");
    if (!list || !active) return;
    const listRect = list.getBoundingClientRect();
    const tabRect = active.getBoundingClientRect();
    const left = tabRect.left - listRect.left + list.scrollLeft;
    const right = left + tabRect.width;
    const target = left < list.scrollLeft ? left : right > list.scrollLeft + list.clientWidth ? right - list.clientWidth : null;
    if (target !== null) list.scrollTo({ left: target, behavior: tabScrollBehavior() });
  }, [state?.active_tab, width, tabScroll.left, tabScroll.right]);
  const appearance = state?.settings.appearance;
  useLayoutEffect(() => {
    if (appearance) applyAppearance(appearance);
  }, [appearance]);
  // Its pop-ups are windows of their own (`TopBarPopup.tsx`): nothing opens in here.
  const openMenu = useCallback(() => {}, []);

  if (!state) return <div className="h-full" />;
  const activeRt = state.active_tab ? state.runtime[state.active_tab] : undefined;
  // Back, forward and reload act on the page in front: the peek while one is open.
  const frontRt = state.peek ? state.peek.runtime : activeRt;
  const activeItem = state.active_tab ? findTab(state, state.active_tab) : null;
  // Focus rings take the active space's colour, as in the sidebar.
  const space = state.sidebar.spaces.find((s) => s.id === state.active_space);
  const currentProfile = state.sidebar.profiles.find((p) => p.id === space?.profile_id);
  const currentProfileName = profileName(currentProfile) ?? t("sidebar.profile.fallback");
  const pinnedTabs = space ? flattenTabs(space.pinned) : [];
  const todayTabs = space?.today ?? [];
  // Split rows have group-aware drag handling in the sidebar; don't reorder one
  // of their cells as though it were an independent tab from this strip.
  const splitTabIds = new Set(state.splits.flatMap((split) => splitIds(split)));
  const tabs = [...pinnedTabs, ...todayTabs];
  // One roving tab stop for the strip: arrows switch pages, while Tab leaves
  // the strip for the address row or the other browser controls.
  const tabFocusId = tabs.find((tab) => tab.id === state.active_tab)?.id ?? tabs[0]?.id;
  // A compact count on the first visible cell keeps split pairs recognizable
  // in the tab strip, borrowing the glanceable group counters of Yandex tabs.
  const tabIds = new Set(tabs.map((tab) => tab.id));
  const todayIds = new Set(todayTabs.map((tab) => tab.id));
  const splitCounts = new Map<string, number>();
  const splitDragGroups = new Map<string, string[]>();
  const countedSplitIds = new Set<string>();
  for (const split of state.splits) {
    for (const id of splitIds(split)) {
      if (countedSplitIds.has(id)) continue;
      const group = splitGroup(state, split, id);
      if (group.length < 2) continue;
      group.forEach((member) => countedSplitIds.add(member));
      const visible = group.filter((member) => tabIds.has(member));
      if (visible.length < 2) continue;
      const lead = visible[0]!;
      splitCounts.set(lead, visible.length);
      // Today split pages can move together from the strip; pinned pages stay
      // fixed, and a split cell is never offered as an independent drag.
      if (group.every((member) => todayIds.has(member))) splitDragGroups.set(lead, group);
    }
  }
  // Extensions that would squeeze the address wait behind the button at the
  // end of the icons. Lengths on the page grow with the text size: the one
  // this render's state asks for, which `applyAppearance` sets after it.
  const zoom = state.settings.appearance.text_scale / 100;
  const room = Math.max(0, Math.floor((width / zoom - RESERVED - ADDRESS_MIN) / SLOT));
  const openBrowserMenu = () => {
    const button = menuButtonRef.current;
    if (!button) return;
    const rect = button.getBoundingClientRect();
    const menuWidth = 304;
    void send({
      cmd: "top_bar_popup",
      popup: "browser_menu",
      x: Math.max(0, Math.round(rect.right - menuWidth)),
      y: Math.round(rect.bottom + 4),
      width: menuWidth,
      height: 292,
    });
  };
  const openDownloadsPopup = () => {
    const button = downloadsButtonRef.current;
    if (!button) return;
    const rect = button.getBoundingClientRect();
    const popupWidth = 360;
    void send({
      cmd: "top_bar_popup",
      popup: "downloads",
      x: Math.max(0, Math.round(rect.right - popupWidth)),
      y: Math.round(rect.bottom + 4),
      width: popupWidth,
      height: 420,
    });
  };
  const openTabMenu = (event: React.MouseEvent, tab: TabItem) => {
    event.preventDefault();
    const popupWidth = 300;
    void send({
      cmd: "top_bar_popup",
      popup: "tab_menu",
      id: tab.id,
      x: Math.max(0, Math.round(event.clientX - popupWidth / 2)),
      y: Math.round(event.clientY),
      width: popupWidth,
      height: 460,
    });
  };
  const openSelectedTabsMenu = (event: React.MouseEvent, ids: string[]) => {
    event.preventDefault();
    const popupWidth = 300;
    setSelectedTabs(new Set());
    selectionAnchor.current = null;
    void send({
      cmd: "top_bar_popup",
      popup: "selected_tabs",
      ids: ids.join(","),
      x: Math.max(0, Math.round(event.clientX - popupWidth / 2)),
      y: Math.round(event.clientY),
      width: popupWidth,
      height: 112,
    });
  };
  const openProfilePopup = () => {
    const button = profileButtonRef.current;
    if (!button) return;
    const rect = button.getBoundingClientRect();
    const popupWidth = 300;
    void send({
      cmd: "top_bar_popup",
      popup: "profile",
      x: Math.max(0, Math.round(rect.right - popupWidth)),
      y: Math.round(rect.bottom + 4),
      width: popupWidth,
      height: 220,
    });
  };
  const scrollTabs = (direction: -1 | 1) => {
    const list = tabListRef.current;
    if (list) list.scrollBy({ left: direction * Math.max(144, list.clientWidth * 0.72), behavior: tabScrollBehavior() });
  };
  // The bookmarks bar (Settings → Appearance): the active space's bookmarks
  // in a row under the address. A folder's menu opens in a window of its
  // own (menuWindow): this page is too short to hold one.
  const bookmarksOn = state.settings.appearance.bookmarks_bar;
  const barBookmarks = state.sidebar.spaces.find((space) => space.id === state.active_space)?.bookmarks ?? [];
  // A folder inside a folder opens the next menu in its place: menu rows
  // nest one level only, the menu window takes the rest.
  const folderMenuPos = useRef({ x: 0, y: 0 });
  const bookmarkItems = (nodes: SidebarNode[]): MenuItem[] =>
    nodes.map((node) =>
      node.kind === "folder"
        ? {
            label: node.title,
            icon: <FolderIcon width={16} height={16} />,
            disabled: node.children.length === 0,
            onClick: () => openMenuWindow(folderMenuPos.current.x, folderMenuPos.current.y, bookmarkItems(node.children)),
          }
        : {
            label: node.title || hostOf(node.url),
            icon: <Favicon url={node.url} />,
            onClick: () => void send({ cmd: "open_bookmark", id: node.id }),
          },
    );
  const openFolderMenu = (event: React.MouseEvent<HTMLButtonElement>, folder: Folder) => {
    const rect = event.currentTarget.getBoundingClientRect();
    folderMenuPos.current = { x: rect.left, y: rect.bottom };
    openMenuWindow(rect.left, rect.bottom, bookmarkItems(folder.children));
  };
  const bookmarksBar = bookmarksOn ? (
    <div className="topbar-bookmarks">
      {barBookmarks.map((node) =>
        node.kind === "folder" ? (
          <button
            key={node.id}
            type="button"
            className="topbar-bookmark no-drag"
            title={node.title}
            disabled={node.children.length === 0}
            onClick={(event) => openFolderMenu(event, node)}
          >
            <FolderIcon width={15} height={15} />
            <span>{node.title}</span>
            {node.children.length > 0 && <ChevronDown width={12} height={12} />}
          </button>
        ) : (
          <button
            key={node.id}
            type="button"
            className="topbar-bookmark no-drag"
            title={node.title ? `${node.title} · ${node.url}` : node.url}
            onClick={(event) => void send({ cmd: "open_bookmark", id: node.id, background: IS_MAC ? event.metaKey : event.ctrlKey })}
            onAuxClick={(event) => event.button === 1 && void send({ cmd: "open_bookmark", id: node.id, background: true })}
          >
            <Favicon url={node.url} />
            <span>{node.title || hostOf(node.url)}</span>
          </button>
        ),
      )}
    </div>
  ) : null;
  return (
    <div
      className="topbar titlebar-drag"
      style={{ ["--space" as string]: accentCss(space?.accent), ["--space-soft" as string]: accentCss(space?.accent, 0.14), ["--bg" as string]: state.chrome, ...windowBackground("topbar", state.chrome, state.active_space, lookOf(state.settings.appearance, state.active_space), dockedSide(state.settings.appearance), space?.accent) }}
      onDoubleClick={(e) => e.target === e.currentTarget && send({ cmd: "window_maximize" })}
      // Chromium does not tell which part of the window a press went to (`page_keyboard.rs`).
      onPointerDownCapture={() => IS_LINUX && send({ cmd: "bar_pressed" })}
    >
      {/* Yandex-style order: tabs above the navigation and address row. */}
      <div className="topbar-tabs titlebar-drag" data-tab-style={appearance?.top_bar_tab_style ?? "pills"} data-tab-width={appearance?.top_bar_tab_width ?? "standard"} style={{ paddingLeft: IS_MAC ? 86 : 8, paddingRight: IS_MAC ? 0 : 8 }} role="toolbar" aria-label={t("sidebar.tabs_on_top.label")}>
        {tabScroll.left && (
          <button className="topbar-tab-scroll no-drag" aria-label={t("sidebar.tabs_on_top.scroll_left")} title={t("sidebar.tabs_on_top.scroll_left")} onClick={() => scrollTabs(-1)}>
            <Back width={14} height={14} />
          </button>
        )}
        <div
          ref={tabListRef}
          className="topbar-tab-list"
          role="tablist"
          aria-label={t("sidebar.tabs_on_top.label")}
          aria-orientation="horizontal"
          onScroll={updateTabScroll}
          onWheel={(e) => {
            const list = tabListRef.current;
            if (!list || list.scrollWidth <= list.clientWidth || Math.abs(e.deltaY) <= Math.abs(e.deltaX)) return;
            e.preventDefault();
            list.scrollBy({ left: e.deltaY, behavior: "auto" });
          }}
        >
          {tabs.map((tab, index) => {
            const movingSplit = splitDragGroups.get(tab.id);
            const movable = index >= pinnedTabs.length && (!splitTabIds.has(tab.id) || !!movingSplit);
            return (
            <div
              key={tab.id}
              className="topbar-tab no-drag"
              data-active={state.active_tab === tab.id || undefined}
              data-selected={selectedTabs.has(tab.id) || undefined}
              data-pinned={index < pinnedTabs.length || undefined}
              data-split={splitTabIds.has(tab.id) || undefined}
              data-section-start={index === pinnedTabs.length && pinnedTabs.length > 0 && todayTabs.length > 0 || undefined}
              data-drop-before={dropTarget?.id === tab.id && dropTarget.side === "left" || undefined}
              data-drop-after={dropTarget?.id === tab.id && dropTarget.side === "right" || undefined}
              draggable={movable}
              onDragStart={(e) => movable && startDrag(e, movingSplit ? { kind: "tab", id: tab.id, pair: true, group: movingSplit } : { kind: "tab", id: tab.id })}
              onDragEnd={() => { endDrag(); setDropTarget(null); }}
              onDragOver={(e) => {
                const d = dragging();
                if (index < pinnedTabs.length || splitTabIds.has(tab.id) || d?.kind !== "tab" || d.id === tab.id) return;
                e.preventDefault();
                const rect = e.currentTarget.getBoundingClientRect();
                setDropTarget({ id: tab.id, side: e.clientX < rect.left + rect.width / 2 ? "left" : "right" });
              }}
              onDragLeave={(e) => !e.currentTarget.contains(e.relatedTarget as Node) && setDropTarget(null)}
              onContextMenu={(e) => {
                if (selectedTabs.has(tab.id) && selectedTabs.size > 1) {
                  openSelectedTabsMenu(e, tabs.filter((item) => selectedTabs.has(item.id)).map((item) => item.id));
                } else {
                  setSelectedTabs(new Set());
                  selectionAnchor.current = null;
                  openTabMenu(e, tab);
                }
              }}
              onDrop={(e) => {
                if (index < pinnedTabs.length || splitTabIds.has(tab.id)) return;
                e.preventDefault();
                const d = dragging();
                if (d?.kind === "tab" && d.id !== tab.id) {
                  const rect = e.currentTarget.getBoundingClientRect();
                  const side = e.clientX < rect.left + rect.width / 2 ? "left" : "right";
                  const target = todayTabs.findIndex((item) => item.id === tab.id) + (side === "right" ? 1 : 0);
                  const at = indexAfterTaking(todayTabs, movedIds(d), target);
                  if (space) dropTab(d, { space: space.id, section: "today", index: at });
                }
                setDropTarget(null);
                endDrag();
              }}
            >
              <button
                className="topbar-tab-title"
                role="tab"
                aria-label={[
                  tab.title || hostOf(tab.url),
                  ...(splitCounts.has(tab.id) ? [t("sidebar.tabs_on_top.split_count", { count: splitCounts.get(tab.id)! })] : []),
                  ...(selectedTabs.has(tab.id) ? [t("sidebar.tabs_on_top.selected")] : []),
                ].join(", ")}
                aria-selected={state.active_tab === tab.id}
                tabIndex={tabFocusId === tab.id ? 0 : -1}
                title={[
                  tab.title || hostOf(tab.url),
                  ...(tab.title && hostOf(tab.url) !== tab.title ? [hostOf(tab.url)] : []),
                  ...(splitCounts.has(tab.id) ? [t("sidebar.tabs_on_top.split_count", { count: splitCounts.get(tab.id)! })] : []),
                ].join("\n")}
                onClick={(event) => {
                  const index = tabs.findIndex((item) => item.id === tab.id);
                  const modifier = IS_MAC ? event.metaKey : event.ctrlKey;
                  if (modifier) {
                    selectionAnchor.current = tab.id;
                    setSelectedTabs((current) => {
                      const next = new Set(current);
                      if (!next.delete(tab.id)) next.add(tab.id);
                      return next;
                    });
                    return;
                  }
                  if (event.shiftKey) {
                    const anchor = tabs.findIndex((item) => item.id === (selectionAnchor.current ?? state.active_tab));
                    const start = anchor < 0 ? index : anchor;
                    const range = tabs.slice(Math.min(start, index), Math.max(start, index) + 1).map((item) => item.id);
                    selectionAnchor.current = tabs[start]?.id ?? tab.id;
                    setSelectedTabs(new Set(range));
                    return;
                  }
                  if (selectedTabs.size) {
                    setSelectedTabs(new Set());
                    selectionAnchor.current = null;
                  }
                  send({ cmd: "activate_tab", id: tab.id });
                }}
                onKeyDown={(event) => {
                  if (event.key === "Escape" && selectedTabs.size) {
                    event.preventDefault();
                    setSelectedTabs(new Set());
                    selectionAnchor.current = null;
                    return;
                  }
                  const index = tabs.findIndex((item) => item.id === tab.id);
                  let next = index;
                  if (event.key === "ArrowRight") next = (index + 1) % tabs.length;
                  else if (event.key === "ArrowLeft") next = (index - 1 + tabs.length) % tabs.length;
                  else if (event.key === "Home") next = 0;
                  else if (event.key === "End") next = tabs.length - 1;
                  else return;
                  event.preventDefault();
                  const target = tabs[next];
                  const button = tabListRef.current?.querySelectorAll<HTMLButtonElement>(".topbar-tab-title")[next];
                  button?.focus();
                  if (target && target.id !== tab.id) void send({ cmd: "activate_tab", id: target.id });
                }}
                onAuxClick={(e) => e.button === 1 && send({ cmd: "close_tab", id: tab.id })}
              >
                <Favicon url={tab.url} src={state.runtime[tab.id]?.favicon} loading={state.runtime[tab.id]?.loading} />
                {splitCounts.has(tab.id) && <span className="topbar-tab-group-count" aria-hidden="true">{splitCounts.get(tab.id)}</span>}
                <span className="topbar-tab-label">{tab.title || hostOf(tab.url)}</span>
                <UnreadCount count={state.runtime[tab.id]?.unread_count} />
              </button>
              {state.runtime[tab.id]?.loading && <span className="topbar-tab-progress" aria-hidden="true" />}
              {((state.runtime[tab.id]?.media?.playing && !state.runtime[tab.id]?.media?.silent) || state.runtime[tab.id]?.muted) && (
                <button
                  className="topbar-tab-audio no-drag"
                  aria-label={state.runtime[tab.id]?.muted ? t("sidebar.tab_row.unmute") : t("sidebar.tab_row.mute")}
                  title={state.runtime[tab.id]?.muted ? t("sidebar.tab_row.unmute") : t("sidebar.tab_row.mute")}
                  onClick={() => send({ cmd: "set_muted", id: tab.id, muted: !state.runtime[tab.id]?.muted })}
                >
                  {state.runtime[tab.id]?.muted ? <SpeakerOff width={14} height={14} /> : <Speaker width={14} height={14} />}
                </button>
              )}
              <button className="topbar-tab-close" aria-label={t("sidebar.tabs_on_top.close", { title: tab.title || hostOf(tab.url) })} title={t("sidebar.tabs_on_top.close", { title: tab.title || hostOf(tab.url) })} onClick={() => send({ cmd: "close_tab", id: tab.id })}>×</button>
            </div>
            );
          })}
        </div>
        {tabScroll.right && (
          <button className="topbar-tab-scroll no-drag" aria-label={t("sidebar.tabs_on_top.scroll_right")} title={t("sidebar.tabs_on_top.scroll_right")} onClick={() => scrollTabs(1)}>
            <Forward width={14} height={14} />
          </button>
        )}
        <button className="topbar-tab-new no-drag" title={t("common.new_tab")} aria-label={t("common.new_tab")} onClick={() => send({ cmd: "shortcut", shortcut: "new_tab" })}>+</button>
        {!IS_MAC && (
          <div className="topbar-window-buttons no-drag">
            <button className="ib no-drag" onClick={() => send({ cmd: "window_minimize" })} title={t("page.top_bar.minimize")} aria-label={t("page.top_bar.minimize")}><Minus /></button>
            <button className="ib no-drag" onClick={() => send({ cmd: "window_maximize" })} title={t("page.top_bar.maximize")} aria-label={t("page.top_bar.maximize")}><Maximize /></button>
            <button className="ib no-drag window-close" onClick={() => send({ cmd: "window_close" })} title={t("common.close")} aria-label={t("common.close")}><Close /></button>
          </div>
        )}
      </div>
      <div className="topbar-controls">
        <div className="flex shrink-0 items-center gap-0.5 pl-2">
          <button className="ib no-drag" disabled={!frontRt?.can_go_back} onClick={() => send({ cmd: "go_back" })} onAuxClick={(e) => e.button === 1 && send({ cmd: "open_history_tab", step: -1 })} title={t("page.top_bar.back", { keys: keyLabel("⌘[", "Alt+←") })}><Back /></button>
          <button className="ib no-drag" disabled={!frontRt?.can_go_forward} onClick={() => send({ cmd: "go_forward" })} onAuxClick={(e) => e.button === 1 && send({ cmd: "open_history_tab", step: 1 })} title={t("page.top_bar.forward", { keys: keyLabel("⌘]", "Alt+→") })}><Forward /></button>
          <button className="ib no-drag" disabled={!activeItem && !state.peek} onClick={() => send(frontRt?.loading ? { cmd: "stop" } : { cmd: "reload" })} onAuxClick={(e) => e.button === 1 && send({ cmd: "open_history_tab", step: 0 })} title={frontRt?.loading ? t("page.top_bar.stop") : t("page.top_bar.reload", { keys: keyLabel("⌘R") })}>{frontRt?.loading ? <Close /> : <Reload />}</button>
          <button className="ib no-drag ml-1.5" aria-pressed={state.sidebar_visible} onClick={() => send({ cmd: "toggle_sidebar" })} title={`${state.sidebar_visible ? t("page.top_bar.hide_sidebar") : t("page.top_bar.show_sidebar")}${keysHint(state.keys, "toggle_sidebar")}`}><SidebarIcon /></button>
        </div>

        {/* The address, or the peek's controls in the same place so nothing moves. */}
        <div className="topbar-address">
          {state.peek ? (
            <div className="urlbar no-drag" data-peek>
              <span className="min-w-0 flex-1 truncate">{rich("page.top_bar.peek", { muted: (s) => <span className="text-[var(--muted)]">{s}</span>, title: state.peek.title || hostOf(state.peek.url) })}</span>
              <button className="h-6 shrink-0 rounded-md bg-ink/10 px-2 text-[12px] font-medium hover:bg-ink/15" title={t("page.top_bar.keep_title", { keys: keyLabel("⌘O") })} onClick={() => send({ cmd: "peek_to_tab" })}>{t("page.top_bar.keep")}</button>
              <button className="ib sm shrink-0" title={t("page.top_bar.open_split")} aria-label={t("page.top_bar.open_split")} onClick={() => send({ cmd: "peek_to_split" })}><SplitIcon width={14} height={14} /></button>
              <button className="ib sm shrink-0" title={t("page.top_bar.close_peek")} onClick={() => send({ cmd: "close_peek" })}><Close width={14} height={14} /></button>
            </div>
          ) : (
            <AddressRow state={state} item={activeItem} rt={activeRt} onEdit={() => send({ cmd: "open_palette", mode: activeItem ? "navigate" : "new" })} openMenu={openMenu} popups />
          )}
        </div>

        <div className="flex shrink-0 items-center gap-0.5 pr-2">
          <PinnedExtensions state={state} openMenu={openMenu} room={room} />
          <button
            ref={profileButtonRef}
            className="topbar-profile no-drag"
            aria-label={currentProfileName}
            aria-haspopup="menu"
            title={currentProfileName}
            onClick={openProfilePopup}
            style={{ backgroundColor: accentCss(currentProfile?.color, 0.18), color: accentCss(currentProfile?.color) }}
          >
            {currentProfile ? currentProfileName.slice(0, 1).toUpperCase() : <UserIcon width={16} height={16} />}
          </button>
          <button ref={downloadsButtonRef} className="ib no-drag" aria-label={t("sidebar.library_button.downloads")} title={t("sidebar.library_button.downloads")} onClick={openDownloadsPopup}><DownloadIcon /></button>
          <button ref={menuButtonRef} className="ib no-drag" aria-label={t("page.top_bar.menu")} title={t("page.top_bar.menu")} onClick={openBrowserMenu}><MenuIcon /></button>
        </div>
      </div>
      {bookmarksBar}
    </div>
  );
}
