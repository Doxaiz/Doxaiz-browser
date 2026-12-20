// The top bar's pop-ups (doxaiz://ui/popup?kind=…): the site panel, the
// copy menu, an extension's menu, the list of extensions without an icon and the developer tools' panels, each in a window just below the top bar,
// which is too short to hold them; and the slim sidebar's menus (kind
// "menu", `menuWindow.tsx`) at the pointer. Closes on Esc, on a pick or when
// it loses the keyboard.
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { ContextMenu, type MenuItem, type MenuLeaf } from "./ContextMenu";
import { Archive, BookmarkIcon, DownloadIcon, HistoryIcon, Plus, SettingsIcon } from "./Icons";
import { DownloadsPopup } from "./DownloadsPopup";
import { EmulationPanel, TimezonePanel } from "./DevBar";
import { extensionMenu, moreExtensionsMenu } from "./PinnedExtensions";
import { SitePanel } from "./SitePanel";
import { menuOf, profileRow, tabMenu } from "./menus";
import type { RowContext, Section } from "./Rows";
import { treePlaces } from "./trees";
import { accentCss, applyAppearance, findTab, profileName, send, splitIds, subscribe, type LinkVariant, type MenuData, type MenuRowData, type SidebarNode, type UiState } from "./bridge";
import { t } from "./i18n";

const params = new URLSearchParams(location.search);
const KIND = params.get("kind");
const ID = params.get("id");
const IDS = params.get("ids");

const copy = (variant: LinkVariant) => () => void send({ cmd: "copy_link", variant, notify: true });
const COPY_ITEMS: MenuItem[] = [
  { label: t("page.copy_menu.link"), onClick: copy("clean") },
  { label: t("page.copy_menu.original"), onClick: copy("original") },
  { label: t("page.copy_menu.markdown"), onClick: copy("markdown") },
];

/** The rows of the slim sidebar's menu, each picked by sending its place back. */
function menuItems({ token, rows }: MenuData): MenuItem[] {
  const pick = (path: number[]) => () => void send({ cmd: "menu_pick", token, path });
  const leaf = (r: MenuRowData, path: number[]): MenuLeaf =>
    r.separator ? { separator: true } : { ...shown(r), tag: r.tag, checked: r.checked, selected: r.selected, disabled: r.disabled, danger: r.danger, confirm: r.confirm, onClick: pick(path) };
  return rows.map((r, top) => (r.items ? { ...shown(r), items: r.items.map((s, sub) => leaf(s, [top, sub])), filter: r.filter } : leaf(r, [top])));
}

/** What every row shows, its picture from markup. */
function shown(r: MenuRowData) {
  return { label: r.label ?? "", dot: r.dot, title: r.title, hint: r.hint, icon: r.icon ? <span style={{ display: "contents" }} dangerouslySetInnerHTML={{ __html: r.icon }} /> : undefined };
}

function hasTab(nodes: SidebarNode[], id: string): boolean {
  return nodes.some((node) => node.kind === "tab" ? node.id === id : hasTab(node.children, id));
}

export function TopBarPopup() {
  const [state, setState] = useState<UiState | null>(null);
  const [menu, setMenu] = useState<MenuData | null>(null);
  const root = useRef<HTMLDivElement>(null);
  const close = useCallback(() => void send({ cmd: "palette_close" }), []);
  useEffect(() => subscribe(setState), []);
  useEffect(() => {
    document.documentElement.dataset.window = "";
    send({ cmd: "get_state" }).then((s) => window.__magnetite?.setState(s));
    if (KIND === "menu") void send({ cmd: "get_menu" }).then(setMenu);
  }, []);
  const appearance = state?.settings.appearance;
  useLayoutEffect(() => {
    if (appearance) applyAppearance(appearance);
  }, [appearance]);
  // Focus rings take the active space's colour, as in the sidebar.
  const accent = state && accentCss(state.sidebar.spaces.find((s) => s.id === state.active_space)?.accent);
  useLayoutEffect(() => {
    if (accent) document.documentElement.style.setProperty("--space", accent);
  }, [accent]);
  // The window fits what it shows (the site panel's rows change with the page).
  useLayoutEffect(() => {
    const el = root.current;
    if (!el) return;
    const fit = () => void send({ cmd: "palette_resize", height: Math.ceil(el.getBoundingClientRect().height) });
    const watch = new ResizeObserver(fit);
    watch.observe(el);
    return () => watch.disconnect();
  }, [state !== null]);

  if (!state) return null;
  if (KIND === "site") {
    const item = state.active_tab ? findTab(state, state.active_tab) : null;
    if (!item) return null;
    return (
      <div ref={root}>
        <SitePanel state={state} item={item} rt={state.runtime[item.id]} onClose={close} inWindow />
      </div>
    );
  }
  if (KIND === "profile") {
    const space = state.sidebar.spaces.find((s) => s.id === state.active_space);
    const profile = state.sidebar.profiles.find((p) => p.id === space?.profile_id);
    const name = profileName(profile) ?? t("sidebar.profile.fallback");
    const items = menuOf({ belongs: [profileRow(
      state.sidebar.profiles.filter((p) => !p.ephemeral),
      space?.profile_id,
      (p) => space && void send({ cmd: "set_space_profile", id: space.id, profile: p.id }),
      { title: t("sidebar.space_menu.new_profile"), run: () => void send({ cmd: "open_palette", mode: "new_profile" }) },
    )] });
    return (
      <div ref={root} className="profile-popup">
        <div className="browser-menu-profile">
          <span className="browser-menu-avatar" style={{ backgroundColor: accentCss(profile?.color, 0.18), color: accentCss(profile?.color) }}>{name.slice(0, 1).toUpperCase()}</span>
          <span className="browser-menu-profile-name">{name}</span>
        </div>
        <ContextMenu x={0} y={0} items={items} onClose={close} />
      </div>
    );
  }
  if (KIND === "tab_menu") {
    const space = state.sidebar.spaces.find((s) => s.id === state.active_space);
    const tab = findTab(state, ID ?? undefined);
    if (!space || !tab || (!space.today.some((item) => item.id === tab.id) && !hasTab(space.pinned, tab.id))) return null;
    const section: Section = hasTab(space.pinned, tab.id) ? "pinned" : "today";
    const onScreen = new Set(state.panes.length > 1 ? state.panes : state.active_tab ? [state.active_tab] : []);
    const inSplit = new Set(state.splits.flatMap(splitIds));
    const ctx: RowContext = {
      state,
      spaceId: space.id,
      openMenu: () => {},
      renaming: null,
      setRenaming: () => {},
      newProfileFor: (tabId) => void send({ cmd: "open_palette", mode: "new_profile", tab: tabId }),
      splitAt: new Map(),
      inSplit,
      pickIcon: () => {},
      slim: false,
      selection: { ids: new Set(), toggle: () => {}, extend: () => {}, clear: () => {}, click: () => false },
      trees: treePlaces(space.today, onScreen),
    };
    const items = tabMenu(ctx, tab, section, { x: 0, y: 0 }).filter((item) => "separator" in item || item.label !== t("common.rename"));
    return (
      <div ref={root}>
        <ContextMenu x={0} y={0} items={items} onClose={close} />
      </div>
    );
  }
  if (KIND === "selected_tabs") {
    const space = state.sidebar.spaces.find((s) => s.id === state.active_space);
    if (!space) return null;
    const pinnedIds = (nodes: SidebarNode[]): string[] => nodes.flatMap((node) => node.kind === "tab" ? [node.id] : pinnedIds(node.children));
    const available = new Set([...space.today.map((tab) => tab.id), ...pinnedIds(space.pinned)]);
    const ids = [...new Set((IDS ?? "").split(",").filter((id) => available.has(id)))];
    const tabs = ids.flatMap((id) => {
      const tab = findTab(state, id);
      return tab ? [tab] : [];
    });
    if (tabs.length < 2) return null;
    const items: MenuItem[] = [
      { label: t("sidebar.tabs_on_top.close_selected", { count: tabs.length }), danger: true, onClick: () => void send({ cmd: "close_tabs", ids: tabs.map((tab) => tab.id) }) },
      { label: t("sidebar.tabs_on_top.copy_selected", { count: tabs.length }), onClick: () => void navigator.clipboard?.writeText(tabs.map((tab) => tab.url).join("\n")) },
    ];
    return <div ref={root}><ContextMenu x={0} y={0} items={items} onClose={close} /></div>;
  }
  if (KIND === "downloads") return <DownloadsPopup />;
  if (KIND === "browser_menu") {
    const run = (shortcut: string) => () => void send({ cmd: "shortcut", shortcut });
    const items: MenuItem[] = [
      { label: t("common.new_tab"), icon: <Plus width={16} height={16} />, onClick: run("new_tab") },
      { separator: true },
      { label: t("sidebar.library_button.bookmarks"), icon: <BookmarkIcon width={16} height={16} />, onClick: run("bookmarks") },
      { label: t("sidebar.library_button.history"), icon: <HistoryIcon width={16} height={16} />, onClick: run("history") },
      { label: t("sidebar.library_button.downloads"), icon: <DownloadIcon width={16} height={16} />, onClick: run("downloads") },
      { label: t("sidebar.library_button.archive"), icon: <Archive width={16} height={16} />, onClick: run("archive") },
      { separator: true },
      { label: t("common.settings"), icon: <SettingsIcon width={16} height={16} />, onClick: run("settings") },
    ];
    const profileId = state.sidebar.spaces.find((s) => s.id === state.active_space)?.profile_id;
    const profile = state.sidebar.profiles.find((p) => p.id === profileId);
    return (
      <div ref={root} className="browser-menu-popup">
        <div className="browser-menu-profile">
          <span className="browser-menu-avatar">{(profile?.name || "D").slice(0, 1).toUpperCase()}</span>
          <span className="browser-menu-profile-name">{profile?.name || t("sidebar.profile.fallback")}</span>
        </div>
        <ContextMenu x={0} y={0} items={items} onClose={close} />
      </div>
    );
  }
  if (KIND === "emulate" || KIND === "timezone") {
    const emulation = state.active_tab ? state.runtime[state.active_tab]?.dev.emulation : undefined;
    if (!emulation) return null;
    const Panel = KIND === "emulate" ? EmulationPanel : TimezonePanel;
    return (
      <div ref={root}>
        <Panel emulation={emulation} onClose={close} />
      </div>
    );
  }
  const extension = KIND === "extension" ? state.extensions.find((e) => e.id === ID) : undefined;
  // The top bar names the extensions its button lists, in its order.
  const rest = KIND === "extensions" ? (ID?.split(",") ?? []).flatMap((id) => state.extensions.find((e) => e.id === id) ?? []) : [];
  if (KIND === "menu" && !menu) return null;
  const items = KIND === "menu" && menu ? menuItems(menu) : KIND === "copy" ? COPY_ITEMS : KIND === "extensions" ? moreExtensionsMenu(rest) : extension ? extensionMenu(extension, "Top Bar") : [];
  return (
    <div ref={root}>
      <ContextMenu x={0} y={0} items={items} onClose={close} />
    </div>
  );
}
