import { useState } from "react";
import {
  Search,
  ArrowLeft,
  ExternalLink,
  RefreshCw,
  ChevronRight,
  Network,
  Radar,
  ListFilter,
  Shell,
  ChartNoAxesColumn,
  Clock,
  Flag,
  Trophy,
  Crosshair,
  ClipboardList,
  Focus,
} from "lucide-react";
import data from "./releases.json";
import { call, empty, type Entry, type Translate } from "./api";
const info: [string, typeof Search, string][] = [
  ["Garage", Network, "See vehicle roles directly on the tech tree."],
  ["Battle", Radar, "Customize how view range appears in battle."],
  ["Garage", ListFilter, "Filter the vehicles in your garage."],
  ["Battle", Shell, "Identify shell types in battle."],
  [
    "Progress",
    ChartNoAxesColumn,
    "Track progress toward your next research unlock.",
  ],
  ["Garage", Clock, "Keep track of remaining premium account time."],
  ["Progress", Flag, "Follow campaign objectives and mission progress."],
  ["Progress", Trophy, "Monitor progress through the Crucible."],
  ["Battle", Crosshair, "Adjust the aiming reticle for salvo fire."],
  ["Garage", ClipboardList, "Manage directives for your vehicles."],
  ["Battle", Focus, "Visualize gun dispersion with a custom reticle."],
];
const items = data.items
  .map((a) => {
    const [category, Icon, description] = info[a.id - 4000000001];
    return { ...empty, ...a, category, Icon, description };
  })
  .sort((a, b) => b.date.localeCompare(a.date));
export const variants = (id: number, version = "") =>
  items.filter((a) => a.id === id && (!version || a.version === version));
const versions = [...new Set(items.map((a) => a.version))].sort((a, b) =>
  b.localeCompare(a, undefined, { numeric: true }),
);
const filename = (a: (typeof items)[number]) => a.link.split("/").pop()!;
const date = (v: string) =>
  new Date(v).toLocaleDateString(undefined, {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
type Check = { downloads: number; time: string };
const pending = new Map<number, Promise<Check>>();
function refresh(a: (typeof items)[number]) {
  let request = pending.get(a.asset);
  if (!request) {
    request = call<{ downloads: number }>("recheck", {
      asset: a.asset,
      id: a.id,
    })
      .then((result) => {
        const check = { ...result, time: new Date().toISOString() };
        localStorage.setItem("asset-" + a.asset, JSON.stringify(check));
        return check;
      })
      .finally(() => pending.delete(a.asset));
    pending.set(a.asset, request);
  }
  return request;
}
export default function Discover({
  t,
  install,
  fail,
  version,
}: {
  t: Translate;
  install: (a: Entry) => void;
  fail: (s: string) => void;
  version?: string;
}) {
  const [query, Q] = useState(""),
    [cat, C] = useState(""),
    [ver, V] = useState(""),
    [sort, S] = useState("Recent"),
    [key, K] = useState(0),
    [loading, L] = useState(false);
  const selected = items.find((a) => a.asset === key);
  const rows = items
    .filter(
      (a) =>
        (!cat || cat === a.category) &&
        (!ver || a.version === ver) &&
        [a.title, a.author, a.category, a.description]
          .join(" ")
          .toLowerCase()
          .includes(query.trim().toLowerCase()),
    )
    .filter((a, i, list) => list.findIndex((x) => x.id === a.id) === i);
  if (sort === "A–Z") rows.sort((a, b) => a.title.localeCompare(b.title));
  const pick = (a: (typeof items)[number]) =>
    ver ? a : (variants(a.id, version)[0] ?? a);
  if (selected) {
    const a = selected;
    const cached: Check | null = JSON.parse(
      localStorage.getItem("asset-" + key) || "null",
    );
    return (
      <>
        <button className="bare section" onClick={() => K(0)}>
          <ArrowLeft />
          {t("Back")}
        </button>
        <section className="panel detail">
          <div className="row">
            <a.Icon />
            <div className="grow">
              <h2>{a.title}</h2>
              <p>
                {a.author} · {t(a.category)}
              </p>
            </div>
            <button
              onClick={() =>
                call("source", { id: a.id, asset: key }).catch(fail)
              }
            >
              {t("Source")} <ExternalLink />
            </button>
          </div>
          <p>{a.description}</p>
          <label>
            {t("Variants")}
            <select value={key} onChange={(e) => K(+e.target.value)}>
              {variants(a.id).map((v) => (
                <option key={v.asset} value={v.asset}>
                  WoT {v.version} · {filename(v)}
                </option>
              ))}
            </select>
          </label>
          <p>
            {t("Published")} {date(a.date)} · {Math.ceil(a.size / 1024)} KB ·
            GitHub #{key}
          </p>
          <code>SHA-256　{a.expected}</code>
          {version && version !== a.version && (
            <p className="warn">
              {t("Other version")} · {t("Current client")} {version}
            </p>
          )}
          <div className="row section">
            <button
              disabled={loading}
              onClick={() => {
                L(true);
                refresh(a)
                  .catch(fail)
                  .finally(() => L(false));
              }}
            >
              <RefreshCw />
              {t(loading ? "Working" : "Refresh")}
            </button>
            <p className="grow">
              {cached &&
                t("Checked") +
                  " " +
                  new Date(cached.time).toLocaleString() +
                  " · ↓ " +
                  cached.downloads}
            </p>
            <button className="primary" onClick={() => install(a)}>
              {t("Install")}
            </button>
          </div>
        </section>
      </>
    );
  }
  return (
    <>
      <div className="row section">
        <h2 className="grow">
          {t("Discover")} <small>{rows.length}</small>
        </h2>
        <p>
          {t("Catalog updated")} · {date(data.time)}
        </p>
      </div>
      <div className="row tools">
        <div className="search grow row">
          <Search />
          <input
            type="search"
            aria-label={t("Search title or author")}
            placeholder={t("Search title or author")}
            value={query}
            onChange={(e) => Q(e.target.value)}
          />
        </div>
        <select
          aria-label={t("Category")}
          value={cat}
          onChange={(e) => C(e.target.value)}
        >
          <option value="">{t("All categories")}</option>
          {["Garage", "Battle", "Progress"].map((v) => (
            <option key={v} value={v}>
              {t(v)}
            </option>
          ))}
        </select>
        <select
          aria-label={t("Game version")}
          value={ver}
          onChange={(e) => V(e.target.value)}
        >
          <option value="">{t("All versions")}</option>
          {versions.map((v) => (
            <option key={v}>{v}</option>
          ))}
        </select>
        <select
          aria-label="Sort"
          value={sort}
          onChange={(e) => S(e.target.value)}
        >
          <option value="Recent">{t("Recent")}</option>
          <option>A–Z</option>
        </select>
      </div>
      {!rows.length && (
        <div className="empty">
          {t("No matches")}
          <button
            onClick={() => {
              Q("");
              C("");
              V("");
            }}
          >
            {t("Reset")}
          </button>
        </div>
      )}
      {rows.map(pick).map((a) => (
        <div key={a.id} className="row listing">
          <button className="grow left" onClick={() => K(a.asset)}>
            <a.Icon />
            <div className="grow">
              <h3>{a.title}</h3>
              <p>
                {a.author} · {t(a.category)}
              </p>
            </div>
            <span className={a.version === version ? "match" : ""}>
              WoT {a.version}
            </span>
            <ChevronRight />
          </button>
          <button title={filename(a)} onClick={() => install(a)}>
            {t("Install")}
          </button>
        </div>
      ))}
    </>
  );
}
