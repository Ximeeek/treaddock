import { useEffect, useRef, useState } from "react";
import {
  ArrowLeft,
  ArrowDownToLine,
  Search,
  Star,
  ImageOff,
  FolderInput,
  BookmarkPlus,
  CloudOff,
  ChevronRight,
  Check,
} from "lucide-react";
import {
  call,
  cats,
  empty,
  type Entry,
  type Translate,
  type Query,
} from "./api";

type Variant = {
  release: string;
  version: string;
  link: string;
  expected: string;
};
type Mod = {
  id: number;
  title: string;
  author: string;
  categories: string[];
  rating?: number;
  thumbnail: string;
  screenshots: string[];
  description: string;
  changelog: string;
  variants: Variant[];
  query: Query;
};
type Page = {
  items: Mod[];
  versions: string[];
  more: boolean;
  source: string;
  stale: boolean;
  unavailable?: boolean;
};
const initial: Query = {
  text: "",
  version: "",
  category: "",
  order: "Popular",
  page: 0,
};
const loads = new Map<string, Promise<string>>();
function Artwork({ url, title }: { url: string; title: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const [src, set] = useState<string>();
  useEffect(() => {
    set(undefined);
    if (!url) return;
    let active = true;
    const observer = new IntersectionObserver(
      ([item]) => {
        if (!item.isIntersecting) {
          set(undefined);
          return;
        }
        let job = loads.get(url);
        if (!job) {
          job = call<string>("artwork", { link: url }).finally(() =>
            loads.delete(url),
          );
          loads.set(url, job);
        }
        job
          .then((data) => {
            if (active) set(data);
          })
          .catch(() => {
            if (active) set("");
          });
      },
      { rootMargin: "180px" },
    );
    observer.observe(ref.current!);
    return () => {
      active = false;
      observer.disconnect();
    };
  }, [url]);
  return (
    <span className="art" ref={ref}>
      {src ? (
        <img
          src={src}
          alt={title}
          decoding="async"
          loading="lazy"
          onError={() => set("")}
        />
      ) : (
        (!url || src === "") && <ImageOff />
      )}
    </span>
  );
}
function preferred(m: Mod, version?: string) {
  return Math.max(
    0,
    m.variants.findIndex((v) => v.version === version),
  );
}
function Detail({
  m,
  version,
  t,
  back,
  install,
  fail,
  stale,
  tracked,
}: {
  m: Mod;
  version?: string;
  t: Translate;
  back: () => void;
  install: (e: Entry) => void;
  fail: (s: string) => void;
  stale: boolean;
  tracked: boolean;
}) {
  const [index, select] = useState(preferred(m, m.query.version || version));
  const [photo, show] = useState(0);
  const [saved, save] = useState(false);
  const v = m.variants[index];
  const mismatch = !!version && v?.version !== version;
  const gallery = m.screenshots.length ? m.screenshots : [m.thumbnail];
  const entry = {
    ...empty,
    id: m.id,
    title: m.title,
    author: m.author,
    category: m.categories[0] || "",
    version: v?.version || "",
  };
  return (
    <>
      <button className="bare back" onClick={back}>
        <ArrowLeft />
        {t("Back")}
      </button>
      <section className="detail">
        <div>
          <Artwork url={gallery[photo]} title={m.title} />
          {gallery.length > 1 && (
            <div className="gallery row">
              {gallery.map((url, i) => (
                <button
                  key={i}
                  aria-pressed={i === photo}
                  onClick={() => show(i)}
                  aria-label={String(i + 1)}
                >
                  <Artwork url={url} title={m.title} />
                </button>
              ))}
            </div>
          )}
        </div>
        <div>
          <small>
            {t(stale ? "Offline" : "Source")} · {t(m.query.source || "WG Mods")}
            {" · #"}
            {m.id}
          </small>
          <h2>{m.title}</h2>
          <p>{m.author}</p>
          <p>{m.categories.map(t).join(" / ")}</p>
          {v ? (
            <>
              <label>
                {t("Variants")}
                <select value={index} onChange={(e) => select(+e.target.value)}>
                  {m.variants.map((a, i) => (
                    <option key={i} value={i}>
                      {a.release}　/　WoT {a.version}　/　
                      {a.link.split("?")[0].split("/").pop()}
                    </option>
                  ))}
                </select>
              </label>
              {mismatch && (
                <p className="warn">
                  {t("Other version")} · {t("Current client")} {version}
                </p>
              )}
              <div className="row section">
                <button
                  className="primary"
                  disabled={mismatch || stale}
                  onClick={() => install({ ...entry, ...v, query: m.query })}
                >
                  <ArrowDownToLine />
                  {t(tracked ? "Update" : "Install")}
                </button>
                <button
                  disabled={saved}
                  onClick={() =>
                    call("bookmark", { entry })
                      .then(() => save(true))
                      .catch(fail)
                  }
                >
                  {saved ? <Check /> : <BookmarkPlus />}
                  {t(saved ? "Saved" : "Save mod")}
                </button>
              </div>
            </>
          ) : (
            <p>{t("No package available")}</p>
          )}
        </div>
      </section>
      {m.description && <p className="prose">{m.description}</p>}
      {m.changelog && (
        <>
          <h3>{t("Release notes")}</h3>
          <p className="prose">{m.changelog}</p>
        </>
      )}
    </>
  );
}

export default function Discover({
  t,
  version,
  install,
  fail,
  installed,
}: {
  t: Translate;
  version?: string;
  install: (e: Entry) => void;
  fail: (s: string) => void;
  installed: number[];
}) {
  const [q, set] = useState(initial);
  const [data, update] = useState<Page>();
  const [error, F] = useState("");
  const [busy, B] = useState(true);
  const [rev, refresh] = useState(0);
  const [current, open] = useState<Mod>();
  const position = useRef(0);
  function change(diff: Partial<Query>) {
    B(true);
    set({ ...q, page: 0, ...diff });
  }
  useEffect(() => {
    let active = true;
    F("");
    B(true);
    const timer = setTimeout(
      () =>
        call<Page>("browse", { query: q })
          .then((p) => {
            if (!active) return;
            const rows = (p.items || []).map((m) => ({
              ...m,
              query: { ...q, source: p.source },
            }));
            update((prev) => {
              const before = q.page ? prev?.items || [] : [];
              const ids = new Set(before.map((m) => m.id));
              return {
                ...p,
                stale: p.stale || !!(q.page && prev?.stale),
                items: before.concat(rows.filter((m) => !ids.has(m.id))),
              };
            });
          })
          .catch((err) => {
            if (active) F(String(err));
          })
          .finally(() => {
            if (active) B(false);
          }),
      q.text ? 210 : 0,
    );
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [q, rev]);
  const load = (
    <button
      className={data?.unavailable ? "primary" : ""}
      onClick={() =>
        call<boolean>("import")
          .then((ok) => {
            if (ok) {
              set({ ...initial });
              open(undefined);
            }
          })
          .catch(fail)
      }
    >
      <FolderInput />
      {t("Import catalog")}
    </button>
  );
  if (current)
    return (
      <Detail
        m={current}
        tracked={installed.includes(current.id)}
        t={t}
        stale={!!data?.stale}
        version={version}
        install={install}
        fail={fail}
        back={() => {
          open(undefined);
          requestAnimationFrame(() =>
            document.querySelector("main")?.scrollTo(0, position.current),
          );
        }}
      />
    );
  if (error)
    return (
      <div className="empty">
        <CloudOff />
        <p className="grow">{error}</p>
        <button onClick={() => refresh(rev + 1)}>{t("Retry")}</button>
        {load}
      </div>
    );
  if (data?.unavailable)
    return (
      <section className="unavailable">
        <CloudOff />
        <h2>{t("Live catalog unavailable")}</h2>
        <p>
          {t(
            "WG Mods has no confirmed public feed for TreadDock. You can still use saved mods or import a trusted TreadDock JSON file.",
          )}
        </p>
        <div className="row">{load}</div>
      </section>
    );
  if (!data) return <p>{t("Loading Mod Hub…")}</p>;
  return (
    <>
      <div className="tools row">
        <h2>{t("Discover")}</h2>
        <div className="search grow">
          <Search />
          <input
            type="search"
            maxLength={120}
            value={q.text}
            aria-label={t("Search title or author")}
            placeholder={t("Search title or author")}
            onChange={(e) => change({ text: e.target.value })}
          />
        </div>
        <select
          aria-label={t("Category")}
          value={q.category}
          onChange={(e) => change({ category: e.target.value })}
        >
          <option value="">{t("All categories")}</option>
          {cats.map((c) => (
            <option key={c} value={c}>
              {t(c)}
            </option>
          ))}
        </select>
        <select
          aria-label={t("Game version")}
          value={q.version}
          onChange={(e) => change({ version: e.target.value })}
        >
          <option value="">{t("All versions")}</option>
          {data.versions?.map((v) => (
            <option key={v} value={v}>
              WoT {v}
            </option>
          ))}
        </select>
      </div>
      <div className="sort row">
        {["Popular", "New", "Updated", "A–Z"].map((order) => (
          <button
            key={order}
            aria-pressed={order === q.order}
            onClick={() => change({ order })}
          >
            {t(order)}
          </button>
        ))}
        <small className="grow" role="status">
          {data.stale ? t("Offline") : t(data.source)}
          {" · "}
          {busy ? "…" : data.items.length + " " + t("loaded")}
        </small>
      </div>
      <section className="grid" aria-busy={busy}>
        {data.items.map((m) => {
          const v = m.variants[preferred(m, q.version || version)];
          const compatible = v && v.version === version;
          function detail() {
            position.current = document.querySelector("main")!.scrollTop;
            open(m);
            document.querySelector("main")!.scrollTop = 0;
          }
          return (
            <div className="listing" key={m.id}>
              <button className="cover" onClick={detail}>
                <Artwork
                  url={m.thumbnail || m.screenshots[0]}
                  title={m.title}
                />
                {m.rating != null && (
                  <span className="rating">
                    <Star fill="currentColor" />
                    {m.rating.toFixed(1)}
                  </span>
                )}
                <strong title={m.title}>{m.title}</strong>
                <span className="byline">{m.author}</span>
              </button>
              <small className="tags" title={m.categories.map(t).join(", ")}>
                {m.categories.map(t).join("  /  ")}
              </small>
              <div className="row action">
                <div className="grow">
                  {v && (
                    <>
                      <small title={v.release}>{v.release}</small>
                      <span className={compatible ? "match" : ""}>
                        WoT {v.version}
                        {m.variants.length > 1
                          ? "  +" + (m.variants.length - 1)
                          : ""}
                      </span>
                    </>
                  )}
                </div>
                <button
                  onClick={() =>
                    v && m.variants.length === 1 && compatible && !data.stale
                      ? install({
                          ...empty,
                          ...v,
                          title: m.title,
                          id: m.id,
                          author: m.author,
                          query: m.query,
                        })
                      : detail()
                  }
                >
                  {t(
                    v && m.variants.length === 1 && compatible && !data.stale
                      ? installed.includes(m.id)
                        ? "Update"
                        : "Install"
                      : "Details",
                  )}
                  <ChevronRight />
                </button>
              </div>
            </div>
          );
        })}
      </section>
      {!busy && !data.items.length && (
        <div className="empty">
          {t("No matches")}
          <button onClick={() => change(initial)}>{t("Reset")}</button>
        </div>
      )}
      <div className="row section">
        {data.more && (
          <button disabled={busy} onClick={() => change({ page: q.page + 1 })}>
            {t("Load more")}
          </button>
        )}
        <span className="grow" />
        {data.source === "Local export" && load}
      </div>
    </>
  );
}
