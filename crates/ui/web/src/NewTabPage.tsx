// Doxaiz's built-in new-tab page: a deliberately light, centered search and
// Tableau layout informed by Yandex Browser's public new-tab reference.
import { useEffect, useMemo, useState } from "react";
import { Favicon } from "./Favicon";
import { ProductMark } from "./ProductMark";
import { Search, SettingsIcon } from "./Icons";
import { applyAppearance, hostOf, send, subscribe, type TabItem, type UiState } from "./bridge";
import { t } from "./i18n";

export function NewTabPage() {
  const [state, setState] = useState<UiState | null>(null);
  const [query, setQuery] = useState("");
  useEffect(() => subscribe(setState), []);
  useEffect(() => {
    document.title = t("page.new_tab.title");
    send({ cmd: "get_state" }).then((next) => {
      applyAppearance(next.settings.appearance);
      setState(next);
    });
  }, []);

  const tiles = useMemo(() => (state?.private_space ? [] : state?.sidebar.favorite_list ?? [])
    .filter((tab) => /^https?:\/\//i.test(tab.url))
    .slice(0, 8), [state?.private_space, state?.sidebar.favorite_list]);
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    const value = query.trim();
    if (!value) return;
    // The same address normalization as the browser's address bar: URLs open
    // directly, while plain text uses the user's configured search engine.
    void send({ cmd: "navigate", url: value });
  };
  const openTile = (tab: TabItem) => void send({ cmd: "navigate", url: tab.url });

  return (
    <main className="newtab-page" aria-label={t("page.new_tab.title")}>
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

        {tiles.length > 0 ? (
          <section className="newtab-tableau" aria-label={t("page.new_tab.tableau")}>
            {tiles.map((tab) => (
              <button key={tab.id} className="newtab-tile" onClick={() => openTile(tab)} title={tab.title || hostOf(tab.url)}>
                <Favicon url={tab.url} />
                <span>{tab.title || hostOf(tab.url)}</span>
              </button>
            ))}
          </section>
        ) : (
          <div className="newtab-empty">{t("page.new_tab.empty_tableau")}</div>
        )}
      </div>

      {!state?.private_space && (
        <button
          className="newtab-customize"
          title={t("page.new_tab.customize")}
          aria-label={t("page.new_tab.customize")}
          onClick={() => void send({ cmd: "new_tab", url: "doxaiz://ui/settings#favorites" })}
        >
          <SettingsIcon width={16} height={16} />
          <span>{t("page.new_tab.customize")}</span>
        </button>
      )}
    </main>
  );
}
