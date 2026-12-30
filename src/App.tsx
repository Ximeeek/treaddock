import { lazy, Suspense, useEffect, useState, useRef } from "react";
import {
  Home,
  ArrowLeft,
  Search,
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
  const [page, G] = useState(1),
    [saved, setSaved] = useState(false),
    [language, L] = useState(localStorage.lang || "en"),
    [state, S] = useState<Status | undefined>(read("cached", null)),
    [index, I] = useState(0),
    [loaded, D] = useState(false);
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
    B(op);
    N(0);
    F("");
    try {
      const result = await call<T>(op, args);
      if (op === "add" && result) apply(result as unknown as Status);
      if (["remove", "undo", "recover", "clean", "install"].includes(op))
        await refresh();
      if (op === "check") U(result as Release);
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
      F(String(e));
      logAction(t("Failed") + " · " + op + " · " + e, true);
      return undefined;
    } finally {
      B("");
    }
  }
  const pause = useRef(false);
  pause.current = !!busy || !!entry || !!release?.ready || !!confirm;
  useEffect(() => {
    const onFocus = () => {
      if (!pause.current) void refresh();
    };
    window.addEventListener("focus", onFocus);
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
        if (result.version && result.version !== localStorage.dismissed)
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
    if (!game) {
      navigate(4);
      F(t("Select a client in Settings."));
      return;
    }
    E(e);
  };
  const [query, setQuery] = useState("");
  const host = useRef<HTMLDivElement>(null);
  const visible = page === 1 && !saved && !entry && !busy && !confirm && !error;
  const latest = useRef(install);
  latest.current = install;
  const queue = useRef(Promise.resolve());
  function portal(command: string) {
    const box = host.current?.getBoundingClientRect();
    queue.current = queue.current
      .then(() =>
        call<void>("portal", {
          command,
          title: query,
          top: Math.round(box?.top ?? 0),
          height: Math.round(box?.height ?? 0),
        }),
      )
      .catch((e) => F(String(e)));
  }
  useEffect(() => {
    const off = listen<Entry | null>("selection", ({ payload }) => {
      if (!payload) {
        F(t("Open a listing and choose a direct Mod Hub package."));
        return;
      }
      if (!pause.current) {
        localStorage.lastSelection = JSON.stringify({
          ...payload,
          time: Date.now(),
        });
        latest.current({ ...empty, ...payload });
      }
    });
    return () => {
      void off.then((f) => f());
    };
  }, [language]);
  useEffect(() => {
    if (!visible || !host.current) return;
    const observer = new ResizeObserver(() => portal("show"));
    observer.observe(host.current);
    return () => {
      observer.disconnect();
      portal("hide");
    };
  }, [visible]);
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
      className="primary"
      disabled={blocked || running}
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
        <p>{t("Get a package from Mod Hub, then preview its files here.")}</p>
      </div>
      <button onClick={() => navigate(1)}>
        {t("Browse mods")}
        <ChevronRight />
      </button>
    </div>
  );
  return (
    <>
      <header data-tauri-drag-region="">
        <div className="brand" data-tauri-drag-region="">
          <img src="/mark.svg" alt="" />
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
      <nav>
        {[1, 0, 2, 3, 4].map((i) => {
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
      <main key={page} className={page === 1 && !saved ? "live" : ""}>
        <article>
          {inv?.pending != null && (
            <div className="row panel warn">
              {t("Last operation needs recovery")}
              <button onClick={() => run("recover")}>{t("Recover")}</button>
            </div>
          )}
          {release && (
            <div className="row panel">
              <div className="grow">
                {release.disabled
                  ? t("No signing key or update feed configured.")
                  : release.version
                    ? "TreadDock " + release.version
                    : t("Up to date")}
                <p>{release.notes}</p>
              </div>
              {release.version &&
                (release.ready ? (
                  <button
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
                  <button onClick={() => run("download")}>
                    {t("Download")}
                  </button>
                ))}
              <button
                onClick={() => {
                  localStorage.dismissed = release.version || "";
                  U(undefined);
                }}
              >
                {t("Dismiss")}
              </button>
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
                {game && <p>{game.root}</p>}
                <div className="row">
                  {game ? (
                    <button
                      className="primary play"
                      disabled={blocked || !game.available || running}
                      onClick={() => run("play", { index })}
                    >
                      <Play fill="currentColor" />
                      {t(game.steam ? "Play on Steam" : "Open Game Center")}
                    </button>
                  ) : (
                    add
                  )}
                  <button onClick={() => navigate(2)}>
                    {t("Manage mods")}
                  </button>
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
              <button aria-pressed={!saved} onClick={() => setSaved(false)}>
                Mod Hub
              </button>
              <button aria-pressed={saved} onClick={() => setSaved(true)}>
                {t("Saved mods")}
              </button>
              {!saved && (
                <form
                  className="search grow row"
                  onSubmit={(ev) => {
                    ev.preventDefault();
                    portal(query.trim() ? "search" : "home");
                  }}
                >
                  <input
                    value={query}
                    maxLength={120}
                    onChange={(ev) => setQuery(ev.target.value)}
                    type="search"
                    placeholder={t("Search Mod Hub")}
                    aria-label={t("Search Mod Hub")}
                  />
                  <button title={t("Search Mod Hub")}>
                    <Search />
                  </button>
                </form>
              )}
              {!saved && (
                <>
                  <span> wgmods.net </span>
                  <button title={t("Back")} onClick={() => portal("back")}>
                    <ArrowLeft />
                  </button>
                  <button title={t("Refresh")} onClick={() => portal("reload")}>
                    <RefreshCw />
                  </button>
                  <button
                    title={t("Home")}
                    onClick={() => {
                      setQuery("");
                      portal("home");
                    }}
                  >
                    <Home />
                  </button>
                </>
              )}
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
              <div ref={host} className="viewport">
                <Compass />
                <p>{t("Loading Mod Hub…")}</p>
              </div>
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
                close={() => E(undefined)}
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
                  <button onClick={() => call("hub", { id: m.id }).catch(F)}>
                    <ExternalLink />
                  </button>
                  <button
                    onClick={() =>
                      install({ ...empty, id: m.id, title: m.title })
                    }
                  >
                    {t("Update")}
                  </button>
                  <button onClick={() => remove([m])}>{t("Remove")}</button>
                </div>
              ))}
            </>
          )}
          {page === 3 &&
            (!log.length ? (
              <div className="empty">
                <ArrowDownToLine />
                {t("No activity yet")}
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
                <button onClick={() => run("check")}>
                  {t("Check for updates")}
                </button>
              </div>
              {policy}
            </>
          )}
        </article>
      </main>
      <footer>
        <i className={game ? "green" : ""} />
        {game ? game.realm + "　" + game.version : t("No client selected")}
        <div className="grow" />
        {t("Independent companion")}　 /　 {t("Not affiliated with Wargaming")}
      </footer>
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
      {busy && (
        <div className="overlay">
          <div role="status" className="modal row">
            <b className="grow">
              {t("Working")} · {busy} · {mb(bytes)}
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
          <button onClick={() => F("")}>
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
