// The top bar's compact downloads menu: recent files, their progress and a
// path to the full downloads page, in the same style as the browser's other
// small toolbar pop-ups.
import { useEffect, useState } from "react";
import { CLEAR_TITLE, DownloadList } from "./DownloadsView";
import { DownloadIcon } from "./Icons";
import { onDownloads, send, type DownloadEntry } from "./bridge";
import { t } from "./i18n";

const ALL_DOWNLOADS = "doxaiz://ui/downloads";

export function DownloadsPopup() {
  const [items, setItems] = useState<DownloadEntry[] | null>(null);

  useEffect(() => {
    let received = false;
    const stop = onDownloads((next) => {
      received = true;
      setItems(next);
    });
    void send({ cmd: "downloads" }).then((next) => {
      if (!received) setItems(next.items);
    });
    return stop;
  }, []);

  const clearable = (items ?? []).some((item) => item.status !== "in_progress");
  return (
    <section className="downloads-popup" aria-label={t("library.downloads.title")}>
      <header className="downloads-popup-head">
        <span><DownloadIcon width={17} height={17} />{t("library.downloads.title")}</span>
        {clearable && <button className="downloads-popup-clear" title={CLEAR_TITLE} onClick={() => void send({ cmd: "clear_downloads" })}>{t("common.clear")}</button>}
      </header>
      <div className="downloads-popup-list">
        {items === null && <div className="downloads-popup-empty">{t("common.loading")}</div>}
        {items?.length === 0 && <div className="downloads-popup-empty">{t("library.downloads.empty")}</div>}
        {items && items.length > 0 && <DownloadList items={items.slice(0, 8)} />}
      </div>
      <footer className="downloads-popup-foot">
        <button onClick={() => void send({ cmd: "new_tab", url: ALL_DOWNLOADS })}>
          {t("library.downloads.all")}
        </button>
      </footer>
    </section>
  );
}
