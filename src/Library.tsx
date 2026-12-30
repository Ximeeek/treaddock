import { useEffect, useState } from "react";
import {
  Star,
  ExternalLink,
  BookmarkPlus,
  ChevronLeft,
  ChevronRight,
} from "lucide-react";
import { call, cats, empty, type Entry, type Translate } from "./api";
export function Fields({
  e,
  set,
  t,
  full = false,
}: {
  e: Entry;
  set: (x: Entry) => void;
  t: Translate;
  full?: boolean;
}) {
  const [link, L] = useState(e.id ? "https://wgmods.net/" + e.id + "/" : "");
  return (
    <>
      <label>
        {t("Mod Hub link")}
        <input
          required
          placeholder="https://wgmods.net/1234/"
          value={link}
          onChange={(x) => {
            const v = x.target.value.trim();
            L(v);
            set({
              ...e,
              id: Number(
                v.match(/^https:\/\/wgmods\.net\/(\d{1,9})\/?$/)?.[1] || 0,
              ),
            });
          }}
        />
      </label>
      <div className="pair">
        <label>
          {t("Title")}
          <input
            value={e.title}
            maxLength={100}
            onChange={(x) => set({ ...e, title: x.target.value })}
          />
        </label>
        <label>
          {t("Optional game version")}
          <input
            placeholder="2.x.x.x"
            value={e.version}
            onChange={(x) => set({ ...e, version: x.target.value.trim() })}
          />
        </label>
      </div>
      {full && (
        <>
          <div className="pair">
            <label>
              {t("Author")}
              <input
                value={e.author}
                onChange={(x) => set({ ...e, author: x.target.value })}
              />
            </label>
            <label>
              {t("Category")}
              <select
                value={e.category}
                onChange={(x) => set({ ...e, category: x.target.value })}
              >
                <option value="">—</option>
                {cats.map((c) => (
                  <option key={c} value={c}>
                    {t(c)}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <label>
            {t("Notes and changelog")}
            <textarea
              value={e.notes}
              onChange={(x) => set({ ...e, notes: x.target.value })}
            />
          </label>
        </>
      )}
    </>
  );
}
export default function Library({
  t,
  version,
  install,
  fail,
}: {
  t: Translate;
  version?: string;
  install: (e: Entry) => void;
  fail: (s: string) => void;
}) {
  const [rows, R] = useState<Entry[]>([]),
    [edit, E] = useState<Entry>(),
    [rev, B] = useState(0);
  const [filter, F] = useState({
    query: "",
    category: "",
    version: "",
    favorite: false,
    alpha: false,
    page: 0,
  });
  function change(x: Partial<typeof filter>) {
    F({ ...filter, page: 0, ...x });
  }
  useEffect(() => {
    let stale = false;
    const timer = setTimeout(
      () =>
        call<Entry[]>("page", { filter })
          .then((r) => {
            if (!stale) R(r);
          })
          .catch(fail),
      120,
    );
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  }, [filter, rev]);
  function save(entry: Entry) {
    call("save", { entry })
      .then(() => {
        E(undefined);
        B(rev + 1);
      })
      .catch(fail);
  }
  return (
    <>
      <div className="row panel">
        <div className="grow">
          <h3>{t("Live catalog in browser")}</h3>
          <p>
            {t(
              "Use Mod Hub for current versions, screenshots, verification and downloads. Saved entries below are local notes.",
            )}
          </p>
        </div>
        <button className="primary" onClick={() => call("hub").catch(fail)}>
          {t("Open Mod Hub")}
          <ExternalLink />
        </button>
      </div>
      <div className="row section">
        <h2 className="grow">{t("Saved mods")}</h2>
        <button onClick={() => E(empty)}>
          <BookmarkPlus />
          {t("Save mod")}
        </button>
      </div>
      <div className="row filters">
        <input
          className="grow"
          placeholder={t("Search title or author")}
          value={filter.query}
          onChange={(x) => change({ query: x.target.value })}
        />
        <select
          aria-label={t("Category")}
          value={filter.category}
          onChange={(x) => change({ category: x.target.value })}
        >
          <option value="">{t("All categories")}</option>
          {cats.map((c) => (
            <option key={c} value={c}>
              {t(c)}
            </option>
          ))}
        </select>
        <button onClick={() => change({ alpha: !filter.alpha })}>
          {filter.alpha ? "A–Z" : t("Recent")}
        </button>
        <button
          disabled={!version}
          aria-pressed={!!filter.version}
          onClick={() => change({ version: filter.version ? "" : version })}
        >
          {t("Current version")}
        </button>
        <button
          aria-pressed={filter.favorite}
          title={t("Favorites")}
          onClick={() => change({ favorite: !filter.favorite })}
        >
          <Star />
        </button>
      </div>
      {!rows.length && <p>{t("No saved matches")}</p>}
      {rows.slice(0, 24).map((e) => (
        <div className="row panel" key={e.id}>
          <button
            className="bare"
            title={t("Favorites")}
            aria-pressed={e.favorite}
            onClick={() => save({ ...e, favorite: !e.favorite })}
          >
            <Star fill={e.favorite ? "currentColor" : "none"} />
          </button>
          <button className="bare grow left" onClick={() => E(e)}>
            {e.title} · {e.author}
          </button>
          <small>
            {t(e.category)}　{e.version || t("Unknown")}
          </small>
          <button
            title={t("Source")}
            onClick={() => call("hub", { id: e.id }).catch(fail)}
          >
            <ExternalLink />
          </button>
          <button onClick={() => install(e)}>{t("Install")}</button>
        </div>
      ))}
      <div className="row section">
        <button
          disabled={!filter.page}
          onClick={() => change({ page: filter.page - 1 })}
        >
          <ChevronLeft />
        </button>
        {filter.page + 1}
        <button
          disabled={rows.length <= 24}
          onClick={() => change({ page: filter.page + 1 })}
        >
          <ChevronRight />
        </button>
      </div>
      {edit && (
        <div className="overlay">
          <div className="modal">
            <h2>{t("Save mod")}</h2>
            <Fields e={edit} t={t} set={E} full />
            <div className="row section">
              <button onClick={() => E(undefined)}>{t("Close")}</button>
              <button
                disabled={!edit.id}
                onClick={() => call("hub", { id: edit.id }).catch(fail)}
              >
                {t("Open source")}
              </button>
              <button
                className="primary"
                disabled={!edit.id || !edit.title.trim()}
                onClick={() => save(edit)}
              >
                {t("Save")}
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
