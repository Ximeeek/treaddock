import { lazy, Suspense, useEffect, useState, useRef } from "react";
import {
  Home,
  Compass,
  Layers,
  ArrowDownToLine,
  Settings,
  Minus,
  Square,
  X,
  Plus,
  ChevronRight,
  Play,
  PackageOpen,
  ExternalLink,
  Box,
  RotateCcw,
  RefreshCw,
  ShieldCheck,
  HardDrive,
  Check,
} from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import {
  call,
  pl,
  empty,
  mb,
  type Entry,
  type Status,
  type Mod,
  type Release,
} from "./api";
import Discover from "./Discover";
import "./App.css";
const Library = lazy(() => import("./Library")),
  Install = lazy(() => import("./Install"));
const pages = ["Home", "Discover", "Installed", "Activity", "Settings"];
const icons = [Home, Compass, Layers, ArrowDownToLine, Settings];
const win = getCurrentWindow();
type Log = { time: string; name: string; error: boolean };
const read = (key: string, d: unknown) =>
  JSON.parse(localStorage.getItem(key) ?? JSON.stringify(d));
function App() {
  const [page, G] = useState(0),
    [saved, setSaved] = useState(false),
    [language, L] = useState(localStorage.lang || "en"),
    [state, S] = useState<Status | undefined>(read("cached", null)),
    [index, I] = useState(0),
    [loaded, D] = useState(false);
  type Phase =
    | "browsing"
    | "loading"
    | "ready"
    | "downloading"
    | "validating"
    | "success"
    | "failure"
    | "cancelled";
  const [total, setTotal] = useState(0);
  const [phase, transition] = useState<Phase>("browsing");
  const [busy, B] = useState(""),
    [bytes, N] = useState(0),
    [error, F] = useState(""),
    [entry, E] = useState<Entry>(),
    [days, K] = useState(Number(localStorage.days ?? 30));
  const [log, J] = useState<Log[]>(read("log", [])),
    [release, U] = useState<Release>(),
    [selected, M] = useState<Mod[]>([]);
  const [confirm, Q] = useState<{ title: string; fn: () => void }>();
  const t = (k: string) => (language === "pl" ? pl[k] || k : k);
  const game = state?.games[index],
    inv = state?.inventory;
  const mods = inv?.installed.filter((m) => m.root === game?.root) ?? [],
    current = mods.filter((m) => m.version === game?.version);
  const running = state?.running,
    blocked = !!busy || !loaded;
  const logAction = (name: string, error = false) =>
    J((old) => {
      const next = [
        { time: new Date().toLocaleString(), name, error },
        ...old,
      ].slice(0, 60);
      localStorage.log = JSON.stringify(next);
      return next;
    });
  function apply(s: Status) {
    S(s);
    D(true);
    I(
      Math.max(
        0,
        s.games.findIndex((g) => g.root === localStorage.game),
      ),
    );
    localStorage.cached = JSON.stringify({
      ...s,
      inventory: { ...s.inventory, installed: [], undo: null, pending: null },
    });
  }
  const refresh = () =>
    call<Status>("status")
      .then(apply)
      .catch((err) => {
        if (err !== "Busy") F(String(err));
      });
  async function run<T>(op: string, args: object = {}): Promise<T | undefined> {
    if (busy) return;
    if (op === "preview") transition("downloading");
    B(op);
    N(0);
    setTotal(0);
    F("");
    try {
      const result = await call<T>(op, args);
      if (op === "preview") transition(result ? "success" : "cancelled");
      if (op === "add" && result) apply(result as unknown as Status);
      if (["remove", "undo", "recover", "clean", "install"].includes(op))
        await refresh();

      if (op === "download") U((u) => ({ ...u, ready: true }));
      if (
        !["check", "add", "play"].includes(op) &&
        !(op === "preview" && !result)
      )
        logAction(
          result === "external"
            ? t("External installer exited. Changes unverified.")
            : t("Done") +
                " · " +
                op +
                " " +
                (("title" in args && args.title) || ""),
        );
      return result;
    } catch (e) {
      if (op === "preview")
        transition(e === "Cancelled" ? "cancelled" : "failure");
      F(String(e));
      logAction(
        t(e === "Cancelled" ? "Cancelled" : "Failed") + " · " + op + " · " + e,
        true,
      );
      return undefined;
    } finally {
      B("");
    }
  }
  const [checking, setChecking] = useState(false);
  const pause = useRef(false);
  pause.current = !!busy || !!entry || !!confirm;
  useEffect(() => {
    const onFocus = () => {
      if (!pause.current) void refresh();
    };
    window.addEventListener("focus", onFocus);
    const validating = listen("validating", () =>
      transition((prev) => (prev === "downloading" ? "validating" : prev)),
    );
    const sizes = listen<number>("update-size", (e) => setTotal(e.payload));
    const un = listen<number>("bytes", (e) => N(e.payload));
    refresh().then(() =>
      requestAnimationFrame(() =>
        requestAnimationFrame(() => void call("interactive")),
      ),
    );
    let timer: number,
      delay = 60000,
      ended = false;
    async function schedule() {
      if (ended) return;
      if (pause.current || document.hidden) {
        timer = window.setTimeout(schedule, 60000);
        return;
      }
      try {
        const result = await call<Release>("check");
        if (result.disabled) return;
        if (
          !ended &&
          result.version &&
          result.version !== localStorage.dismissed
        )
          U(result);
        delay = 6 * 3600000;
      } catch {
        delay = Math.min(delay * 2, 6 * 3600000);
      }
      if (!ended) timer = window.setTimeout(schedule, delay);
    }
    timer = window.setTimeout(schedule, 6000);
    return () => {
      window.removeEventListener("focus", onFocus);
      ended = true;
      clearTimeout(timer);
      validating.then((fn) => fn());
      sizes.then((fn) => fn());
      un.then((fn) => fn());
    };
  }, []);
  useEffect(() => {
    document.documentElement.lang = language;
    localStorage.lang = language;
  }, [language]);
  function navigate(n: number) {
    G(n);
    M([]);
    F("");
  }
  const install = (e: Entry = empty) => {
    if (busy) {
      F(t("Working"));
      return;
    }
    if (!game) {
      F(t("Select a client in Settings."));
      return;
    }
    transition("loading");
    E(e);
  };
  const policy = (
    <button className="bare" onClick={() => call("policy").catch(F)}>
      <ShieldCheck />
      {t("Check Fair Play rules")}
      <ExternalLink />
    </button>
  );
  const add = (
    <button onClick={() => run("add")}>
      <Plus />
      {t("Add game")}
    </button>
  );
  const installButton = (
    <button
      className={page === 0 ? "" : "primary"}
      disabled={blocked || running || !game}
      onClick={() => install()}
    >
      <Plus />
      {t("Install mod")}
    </button>
  );
  const remove = (items: Mod[]) =>
    Q({
      title:
        t("Remove") +
        " · " +
        items.map((m) => m.title + " " + m.version).join(", "),
      fn: async () => {
        for (const m of items) {
          if (
            (await run("remove", {
              index,
              id: m.id,
              version: m.version,
              title: m.title,
            })) === undefined
          )
            break;
        }
        M([]);
      },
    });
  const emptyView = (
    <div className="empty">
      <PackageOpen />
      <div className="grow">
        <h3>{t("No managed mods yet")}</h3>
        <p>{t("Preview a package before changing game files.")}</p>
      </div>
    </div>
  );
  return (
    <>
      <header data-tauri-drag-region="">
        <div className="brand" data-tauri-drag-region="">
          <img draggable={false} src="/mark.svg" alt="" />
          TREAD<span>DOCK</span>
        </div>
        <div className="grow" data-tauri-drag-region="" />
        <select
          aria-label={t("Language")}
          value={language}
          onChange={(x) => L(x.target.value)}
        >
          <option value="en">EN</option>
          <option value="pl">PL</option>
        </select>
        <button title={t("Minimize")} onClick={() => win.minimize()}>
          <Minus />
        </button>
        <button title={t("Maximize")} onClick={() => win.toggleMaximize()}>
          <Square />
        </button>
        <button title={t("Close")} onClick={() => win.close()}>
          <X />
        </button>
      </header>
      <nav inert={!!entry || (!!busy && busy !== "download") || !!confirm}>
        <div className="client">
          <h3>World of Tanks</h3>
          <p>
            <i className={game && !running ? "green" : ""} />{" "}
            {game ? game.realm + " · " + game.version : t("No client selected")}
          </p>
          <button
            className="primary wide"
            disabled={blocked || !!running || (!!game && !game.available)}
            onClick={() => (game ? run("play", { index }) : navigate(4))}
          >
            <Play fill="currentColor" />
            {t(
              running
                ? "Game running"
                : !game
                  ? "Select game"
                  : game.steam
                    ? "Play on Steam"
                    : "Open Game Center",
            )}
          </button>
        </div>
        {[0, 1, 2, 3, 4].map((i) => {
          const p = pages[i];
          const Icon = icons[i];
          return (
            <button
              key={p}
              aria-current={page === i ? "page" : undefined}
              onClick={() => navigate(i)}
            >
              <Icon />
              {t(p)}
              {i === 2 && <small>{mods.length}</small>}
            </button>
          );
        })}
      </nav>
      {release && (
        <div className="notice row" role="status">
          <ArrowDownToLine />
          <div className="grow">
            <strong>
              {release.version
                ? "TreadDock " + release.version
                : t("Up to date")}
            </strong>
            {busy === "download" ? (
              <span className="update-progress">
                {" · "}
                {t("downloading")} {mb(bytes)}
                {total > 0 && " / " + mb(total)}
                <progress
                  aria-label={t("downloading")}
                  max={total || 1}
                  value={total ? bytes : undefined}
                />
              </span>
            ) : (
              release.notes && (
                <details>
                  <summary>{t("Release notes")}</summary>
                  <p>{release.notes}</p>
                </details>
              )
            )}
          </div>
          {busy === "download" ? (
            <button onClick={() => invoke("cancel")}>{t("Cancel")}</button>
          ) : (
            <>
              {release.version &&
                (release.ready ? (
                  <button
                    className="primary"
                    disabled={
                      blocked ||
                      !!entry ||
                      !!confirm ||
                      running ||
                      !!inv?.pending
                    }
                    onClick={() =>
                      Q({
                        title: t("Restart TreadDock?"),
                        fn: () => run("restart", { consent: true }),
                      })
                    }
                  >
                    {t("Install and restart")}
                  </button>
                ) : (
                  <button
                    disabled={blocked || !!entry || !!confirm || checking}
                    onClick={() => run("download")}
                  >
                    {t("Download")}
                  </button>
                ))}
              <button
                className="bare"
                onClick={() => {
                  localStorage.dismissed = release.version || "";
                  U(undefined);
                }}
              >
                {t("Dismiss")}
              </button>
            </>
          )}
        </div>
      )}
      <main key={page} inert={!!confirm}>
        <article>
          {inv?.pending != null && (
            <div className="row panel warn">
              {t("Last operation needs recovery")}
              <button onClick={() => run("recover")}>{t("Recover")}</button>
            </div>
          )}
          {page === 0 ? (
            <>
              <section className="hero">
                <div className="kicker">
                  <i className={game && !running ? "green" : ""} />
                  {t(
                    !game
                      ? "No client selected"
                      : running
                        ? "Game running"
                        : "Client detected",
                  )}
                </div>
                <h1>World of Tanks</h1>
                <div className="meta">
                  {game
                    ? game.realm +
                      "　 /　 " +
                      game.version +
                      "　 #" +
                      game.build
                    : "PC　 /　 Windows"}
                </div>

                <div className="row">
                  {game ? (
                    <button onClick={() => navigate(2)}>
                      {t("Manage mods")}
                    </button>
                  ) : (
                    add
                  )}
                </div>
              </section>
              <div className="row section">
                <h2 className="grow">{t("Mod manager")}</h2>
                {installButton}
              </div>
              <div className="inventory">
                <div className="panel">
                  <div className="row">
                    <Layers />
                    <strong className="grow">
                      {t("Installed for this version")}
                    </strong>
                    <b>{current.length}</b>
                  </div>
                  {current.length
                    ? current.slice(0, 3).map((m) => (
                        <button
                          className="row bare"
                          key={m.id}
                          onClick={() => navigate(2)}
                        >
                          <Box />
                          {m.title}
                          <ChevronRight />
                        </button>
                      ))
                    : emptyView}
                </div>
              </div>
              <div className="row section">
                {policy}
                <div className="grow" />
                <button className="bare" onClick={() => navigate(3)}>
                  {t("Recent activity")}
                  <ChevronRight />
                </button>
              </div>
            </>
          ) : page === 1 ? (
            <div className="row tabs">
              <h2>{t("Discover")}</h2>
              <button aria-pressed={!saved} onClick={() => setSaved(false)}>
                {t("Catalog")}
              </button>
              <button aria-pressed={saved} onClick={() => setSaved(true)}>
                {t("Saved mods")}
              </button>
              <div className="grow" />
            </div>
          ) : (
            <div className="row heading">
              <h2 className="grow">{t(pages[page])}</h2>
              {page === 2 && installButton}
              {page === 4 && add}
            </div>
          )}
          <Suspense fallback={<p>…</p>}>
            {page === 1 && !saved && (
              <Discover
                installed={current.map((m) => m.id)}
                t={t}
                install={install}
                fail={F}
                version={game?.version}
              />
            )}
            {page === 1 && saved && localStorage.lastSelection && (
              <Recent t={t} install={install} />
            )}
            {page === 1 && saved && (
              <Library
                t={t}
                fail={F}
                version={game?.version}
                install={install}
              />
            )}
            {entry && (
              <Install
                t={t}
                index={index}
                entry={entry}
                phase={phase}
                ready={() =>
                  transition((prev) => (prev === "loading" ? "ready" : prev))
                }
                close={() => {
                  E(undefined);
                  transition("browsing");
                  F("");
                }}
                run={run}
              />
            )}
          </Suspense>
          {page === 2 && (
            <>
              <p>
                {t("Manual and external files stay outside this inventory.")}
              </p>
              <div className="row section">
                {inv?.undo && (
                  <button
                    onClick={() =>
                      Q({
                        title:
                          t("Undo last change") +
                          " · " +
                          (inv.undo?.new || inv.undo?.old)?.title +
                          " · " +
                          (inv.undo?.new || inv.undo?.old)?.root +
                          " — " +
                          t(
                            "Check the current listing and Fair Play rules before restoring files.",
                          ),
                        fn: () => run("undo", { confirmed: true }),
                      })
                    }
                  >
                    <RotateCcw />
                    {t("Undo last change")}
                  </button>
                )}
                {!!selected.length && (
                  <button onClick={() => remove(selected)}>
                    {t("Remove selected")} ({selected.length})
                  </button>
                )}
              </div>
              {!mods.length && emptyView}
              {mods.map((m) => (
                <div className="row panel" key={m.id + m.version}>
                  <input
                    type="checkbox"
                    aria-label={m.title}
                    checked={selected.includes(m)}
                    onChange={(x) =>
                      M(
                        x.target.checked
                          ? [...selected, m]
                          : selected.filter((a) => a !== m),
                      )
                    }
                  />
                  <div className="grow">
                    <h3>{m.title}</h3>
                    <p>
                      {m.version} ·{" "}
                      {t(
                        m.version === game?.version
                          ? "Installed"
                          : "Other version",
                      )}
                    </p>
                    <details>
                      <summary>
                        {t("Files")} · {m.files.length}
                      </summary>
                      <code>SHA-256 · {m.hash}</code>
                      {m.files.map((f) => (
                        <code key={f.path}>{f.path}</code>
                      ))}
                    </details>
                  </div>
                  {m.id < 1000000000 && (
                    <>
                      <button
                        title={t("Source")}
                        onClick={() => call("hub", { id: m.id }).catch(F)}
                      >
                        <ExternalLink />
                      </button>
                      <button
                        onClick={() =>
                          install({ ...empty, id: m.id, title: m.title })
                        }
                      >
                        {t("Update")}
                      </button>
                    </>
                  )}
                  <button onClick={() => remove([m])}>{t("Remove")}</button>
                </div>
              ))}
            </>
          )}
          {page === 3 &&
            (!log.length ? (
              <div className="empty">
                <ArrowDownToLine />
                <div>
                  <h3>{t("No activity yet")}</h3>
                  <p>
                    {t("Downloads and changes to your mods will appear here.")}
                  </p>
                </div>
              </div>
            ) : (
              log.map((a, i) => (
                <div className="row panel" key={i}>
                  {a.error ? <X /> : <Check />}
                  <span className="grow">{a.name}</span>
                  <small>{a.time}</small>
                </div>
              ))
            ))}
          {page === 4 && (
            <>
              <div className="row section">
                <h3 className="grow">{t("Game installations")}</h3>
                <button onClick={refresh}>
                  <RefreshCw />
                  {t("Refresh")}
                </button>
              </div>
              {state?.games.map((g, i) => (
                <button
                  key={g.root}
                  className="row panel wide left"
                  aria-pressed={i === index}
                  onClick={() => {
                    I(i);
                    localStorage.game = g.root;
                  }}
                >
                  <HardDrive />
                  <div className="grow">
                    {g.realm} · {g.steam ? "Steam" : "Game Center"} ·{" "}
                    {g.version} #{g.build}
                    <p>{g.root}</p>
                  </div>
                  {index === i && <Check />}
                </button>
              ))}
              <div className="row panel">
                <div className="grow">
                  <h3>
                    {t("Object cache")} · {mb(state?.size || 0)}
                  </h3>
                  <p>{t("Days to keep unused files")}</p>
                </div>
                <select
                  aria-label={t("Days to keep unused files")}
                  value={days}
                  onChange={(x) => {
                    K(+x.target.value);
                    localStorage.days = x.target.value;
                  }}
                >
                  {[0, 7, 30, 90].map((n) => (
                    <option key={n}>{n}</option>
                  ))}
                </select>
                <button onClick={() => run("clean", { days })}>
                  {t("Clear unused")}
                </button>
              </div>
              <div className="row panel">
                <h3 className="grow">
                  {t("Application updates")} · {state?.version}
                </h3>
                <button
                  disabled={checking || !!busy}
                  onClick={async () => {
                    setChecking(true);
                    try {
                      U(await call<Release>("check"));
                    } catch (err) {
                      F(String(err));
                    } finally {
                      setChecking(false);
                    }
                  }}
                >
                  {checking ? t("Checking…") : t("Check for updates")}
                </button>
              </div>
              {policy}
              <p className="legal">
                {t("Independent companion")} ·{" "}
                {t("Not affiliated with Wargaming")}
              </p>
            </>
          )}
        </article>
      </main>
      {confirm && (
        <div className="overlay">
          <div className="modal">
            <h3>{confirm.title}</h3>
            <div className="row section">
              <button onClick={() => Q(undefined)}>{t("Cancel")}</button>
              <button
                className="primary"
                onClick={() => {
                  Q(undefined);
                  confirm.fn();
                }}
              >
                {t("Confirm")}
              </button>
            </div>
          </div>
        </div>
      )}
      {busy && busy !== "download" && (
        <div className="overlay">
          <div role="status" className="modal row">
            <b className="grow">
              {t("Working")} · {t(busy === "preview" ? phase : busy)} ·{" "}
              {mb(bytes)}
            </b>
            {["preview", "download", "install"].includes(busy) && (
              <button onClick={() => invoke("cancel")}>{t("Cancel")}</button>
            )}
          </div>
        </div>
      )}
      {error && (
        <div className="toast row" role="alert">
          <div className="grow">{error}</div>
          <button title={t("Close")} onClick={() => F("")}>
            <X />
          </button>
        </div>
      )}
    </>
  );
}
export default App;

function Recent({
  t,
  install,
}: {
  t: (s: string) => string;
  install: (e: Entry) => void;
}) {
  const e = read("lastSelection", null);
  return (
    <div className="row panel">
      <div className="grow">
        <h3>{e.title}</h3>
        <p>
          {t("Last selection")} · {new Date(e.time).toLocaleString()} ·{" "}
          {e.version || t("Compatibility unknown")}
        </p>
      </div>
      <button onClick={() => install({ ...empty, ...e })}>
        {t("Install")}
      </button>
    </div>
  );
}
