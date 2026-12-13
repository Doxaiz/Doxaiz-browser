// Doxaiz's built-in new-tab page: a deliberately light, centered search and
// Tableau layout informed by Yandex Browser's public new-tab reference.
import { useEffect, useMemo, useRef, useState } from "react";
import { Favicon } from "./Favicon";
import { ProductMark } from "./ProductMark";
import { Plus, Search, SettingsIcon } from "./Icons";
import { applyAppearance, favoriteShows, hostOf, send, subscribe, type TabItem, type UiState } from "./bridge";
import { t } from "./i18n";

type TableauSize = "small" | "medium" | "large";
type TableauWidth = "narrow" | "standard" | "wide";
type TableauBackdrop = "bloom" | "sky" | "sand" | "plain";
type TableauLayout = { size: TableauSize; width: TableauWidth; backdrop: TableauBackdrop };
const TABLEAU_LAYOUT_KEY = "doxaiz-newtab-layout-v1";
const DEFAULT_LAYOUT: TableauLayout = { size: "medium", width: "standard", backdrop: "bloom" };

function savedLayout(): TableauLayout {
  try {
    const saved = JSON.parse(localStorage.getItem(TABLEAU_LAYOUT_KEY) ?? "null") as Partial<TableauLayout> | null;
    return {
      size: saved?.size === "small" || saved?.size === "large" ? saved.size : "medium",
      width: saved?.width === "narrow" || saved?.width === "wide" ? saved.width : "standard",
      backdrop: saved?.backdrop === "sky" || saved?.backdrop === "sand" || saved?.backdrop === "plain" ? saved.backdrop : "bloom",
    };
  } catch {
    return DEFAULT_LAYOUT;
  }
}

export function NewTabPage() {
  const [state, setState] = useState<UiState | null>(null);
  const [query, setQuery] = useState("");
  const [layout, setLayout] = useState<TableauLayout>(DEFAULT_LAYOUT);
  const [customizing, setCustomizing] = useState(false);
  const [addingTile, setAddingTile] = useState(false);
  const [tileAddress, setTileAddress] = useState("");
  const [tileTitle, setTileTitle] = useState("");
  const [tileError, setTileError] = useState<string | null>(null);
  const [tileSaving, setTileSaving] = useState(false);
  const customizePanelRef = useRef<HTMLDivElement>(null);
  const customizeButtonRef = useRef<HTMLButtonElement>(null);
  const addTileButtonRef = useRef<HTMLButtonElement>(null);
  useEffect(() => subscribe(setState), []);
  useEffect(() => setLayout(savedLayout()), []);
  useEffect(() => {
    document.title = t("page.new_tab.title");
    send({ cmd: "get_state" }).then((next) => {
      applyAppearance(next.settings.appearance);
      setState(next);
    });
  }, []);
  useEffect(() => {
    if (!customizing) return;
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Node)) return;
      if (customizePanelRef.current?.contains(target) || customizeButtonRef.current?.contains(target)) return;
      setCustomizing(false);
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      setCustomizing(false);
      customizeButtonRef.current?.focus();
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [customizing]);

  const activeSpace = state?.sidebar.spaces.find((space) => space.id === state.active_space);
  const isPrivate = !!state?.private_space && state.active_space === state.private_space;
  const tiles = useMemo(() => {
    if (!state || isPrivate) return [];
    return state.sidebar.favorite_list
      .filter((tab) => favoriteShows(state.sidebar, tab, state.active_space))
      .filter((tab) => /^https?:\/\//i.test(tab.url))
      .slice(0, 8);
  }, [state, isPrivate]);
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    const value = query.trim();
    if (!value) return;
    // The same address normalization as the browser's address bar: URLs open
    // directly, while plain text uses the user's configured search engine.
    void send({ cmd: "navigate", url: value });
  };
  const openTile = (tab: TabItem) => void send({ cmd: "navigate", url: tab.url });
  const addTile = async (event: React.FormEvent) => {
    event.preventDefault();
    const address = tileAddress.trim();
    if (!address || tileSaving) return;
    setTileSaving(true);
    setTileError(null);
    try {
      await send({
        cmd: "add_favorite",
        url: address,
        profile: activeSpace ? { id: activeSpace.profile_id } : undefined,
        title: tileTitle.trim() || undefined,
      });
      setTileAddress("");
      setTileTitle("");
      setAddingTile(false);
      addTileButtonRef.current?.focus();
    } catch (error) {
      setTileError(error instanceof Error ? error.message : String(error));
    } finally {
      setTileSaving(false);
    }
  };
  const cancelAddTile = () => {
    setAddingTile(false);
    setTileAddress("");
    setTileTitle("");
    setTileError(null);
    addTileButtonRef.current?.focus();
  };
  useEffect(() => {
    if (!isPrivate) return;
    setCustomizing(false);
    setAddingTile(false);
    setTileAddress("");
    setTileTitle("");
    setTileError(null);
  }, [isPrivate]);
  const updateLayout = (patch: Partial<TableauLayout>) => {
    setLayout((current) => {
      const next = { ...current, ...patch };
      try { localStorage.setItem(TABLEAU_LAYOUT_KEY, JSON.stringify(next)); } catch { /* Keep the page usable if storage is unavailable. */ }
      return next;
    });
  };

  return (
    <main className="newtab-page" data-backdrop={layout.backdrop} aria-label={t("page.new_tab.title")}>
      <div className="newtab-atmosphere" aria-hidden="true" />
      <div className="newtab-content">
        <div className="newtab-brand" aria-label="Doxaiz">
          <ProductMark size={34} />
          <span>Doxaiz</span>
        </div>
        <form className="newtab-search" role="search" onSubmit={submit}>
          <Search width={20} height={20} aria-hidden="true" />
          <input
            aria-label={t("page.new_tab.search_label")}
            placeholder={t("page.new_tab.search_placeholder")}
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            autoComplete="off"
            spellCheck={false}
          />
          {query && <button className="newtab-search-clear" type="button" aria-label={t("page.new_tab.clear_search")} onClick={() => setQuery("")}>×</button>}
        </form>

        {!isPrivate && (
          <section className="newtab-tableau-wrap" aria-label={t("page.new_tab.tableau")}>
            {tiles.length === 0 && <div className="newtab-empty">{t("page.new_tab.empty_tableau")}</div>}
            <div className="newtab-tableau" data-size={layout.size} data-width={layout.width}>
              {tiles.map((tab) => (
                <button key={tab.id} className="newtab-tile" onClick={() => openTile(tab)} title={tab.title || hostOf(tab.url)}>
                  <Favicon url={tab.url} />
                  <span>{tab.title || hostOf(tab.url)}</span>
                </button>
              ))}
              <button ref={addTileButtonRef} type="button" className="newtab-tile newtab-tile-add" title={t("page.new_tab.add_site")} onClick={() => { setAddingTile(true); setTileError(null); }}>
                <Plus width={22} height={22} />
                <span>{t("page.new_tab.add_site")}</span>
              </button>
            </div>
            {addingTile && (
              <form
                className="newtab-add-panel"
                aria-label={t("page.new_tab.add_site")}
                onSubmit={(event) => void addTile(event)}
                onKeyDown={(event) => {
                  if (event.key === "Escape") {
                    event.preventDefault();
                    cancelAddTile();
                  }
                }}
              >
                <strong>{t("page.new_tab.add_site")}</strong>
                <input className="field" value={tileAddress} onChange={(event) => setTileAddress(event.target.value)} placeholder={t("page.new_tab.site_address")} aria-label={t("page.new_tab.site_address")} autoFocus />
                <input className="field" value={tileTitle} onChange={(event) => setTileTitle(event.target.value)} placeholder={t("page.new_tab.site_name")} aria-label={t("page.new_tab.site_name")} />
                {tileError && <p className="newtab-add-error" role="alert">{tileError}</p>}
                <div className="newtab-add-actions">
                  <button type="button" className="btn sm ghost" onClick={cancelAddTile}>{t("common.cancel")}</button>
                  <button type="submit" className="btn sm primary" disabled={!tileAddress.trim() || tileSaving}>{tileSaving ? t("common.loading") : t("common.add")}</button>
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
                    <button key={backdrop} className="newtab-backdrop" data-backdrop={backdrop} data-active={layout.backdrop === backdrop || undefined} aria-label={t(`page.new_tab.backdrop_${backdrop}`)} aria-pressed={layout.backdrop === backdrop} title={t(`page.new_tab.backdrop_${backdrop}`)} onClick={() => updateLayout({ backdrop })} />
                  ))}
                </div>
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
            onClick={() => setCustomizing((open) => !open)}
          >
            <SettingsIcon width={16} height={16} />
            <span>{t("page.new_tab.customize")}</span>
          </button>
        </>
      )}
    </main>
  );
}
