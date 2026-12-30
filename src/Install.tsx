import { useEffect, useState } from "react";
import { Fields } from "./Library";
import { call, type Entry, type Preview, type Translate, mb } from "./api";
export default function Install({
  t,
  phase,
  ready,
  entry,
  index,
  close,
  run,
}: {
  t: Translate;
  phase: string;
  ready: () => void;
  entry: Entry;
  index: number;
  close: () => void;
  run: <T>(op: string, args: object) => Promise<T | undefined>;
}) {
  const [e, E] = useState(entry),
    [link, L] = useState(entry.link ?? ""),
    [expected, H] = useState(entry.expected ?? ""),
    [pre, P] = useState<Preview>(),
    [confirmed, C] = useState(false),
    [consent, A] = useState(false);
  useEffect(ready, []);
  const external = !!pre?.signature;
  return (
    <div className="overlay">
      <div className="modal" role="dialog" aria-modal="true">
        <h2>
          {t(
            external
              ? "External installer"
              : pre
                ? "Preview files"
                : e.asset
                  ? "Publisher release"
                  : "Install from Mod Hub",
          )}
        </h2>
        {!pre ? (
          <>
            {entry.link ? (
              <>
                <h3>{entry.title}</h3>
                <code>{entry.link}</code>
                <p>
                  {e.asset ? "GitHub" : "Mod Hub"} #{entry.asset ?? entry.id} ·{" "}
                  {entry.version || t("Compatibility unknown")}
                </p>
              </>
            ) : (
              <>
                <p>
                  {t(
                    "Choose a local file or paste a direct wgmods.net/media/ archive URL.",
                  )}
                </p>
                <Fields t={t} e={e} set={E} />
                <label>
                  {t("Optional direct archive URL")}
                  <input
                    value={link}
                    onChange={(x) => L(x.target.value.trim())}
                  />
                </label>
              </>
            )}
            <label>
              {t("Expected SHA-256 (optional)")}
              <input
                readOnly={!!e.asset}
                value={expected}
                onChange={(x) => H(x.target.value.trim())}
              />
            </label>
          </>
        ) : (
          <>
            <p>
              {e.title} · {pre.kind} ·{" "}
              {t(
                e.version
                  ? "Declared version matches"
                  : "Compatibility unknown",
              )}
            </p>
            <code>
              {pre.source}
              <br />
              {pre.game.root} · {pre.game.version}
              <br />
              SHA-256 · {pre.hash}
            </code>
            <p>{pre.signature || t("Unknown authenticity")}</p>
            {external ? (
              <p>
                {t(
                  "Privileges and destination are set by the installer. Select this game folder. External changes cannot be rolled back.",
                )}
              </p>
            ) : (
              <details open>
                <summary>
                  {t("Files")} · {pre.files.length}
                </summary>
                {pre.files.map((f) => (
                  <code key={f.path}>
                    {f.path} · {mb(f.size)}
                  </code>
                ))}
              </details>
            )}
            {pre.conflicts.map((c) => (
              <p className="warn" key={c}>
                {t("Conflict")} · {c}
              </p>
            ))}
            <label className="row">
              <input
                type="checkbox"
                checked={confirmed}
                onChange={(x) => C(x.target.checked)}
              />
              {t(
                e.asset
                  ? "I checked the publisher release, requirements, file layout and Fair Play compliance."
                  : "I checked the current Mod Hub listing, requirements, file layout and Fair Play compliance.",
              )}
            </label>
            {external && (
              <label className="row">
                <input
                  type="checkbox"
                  checked={consent}
                  onChange={(x) => A(x.target.checked)}
                />
                {t("I authorize running this exact installer.")}
              </label>
            )}
          </>
        )}
        <div className="row section">
          <button
            onClick={() => {
              if (pre) void call("discard");
              close();
            }}
          >
            {t("Cancel")}
          </button>
          <button
            onClick={() =>
              e.asset ? call("source", e) : call("hub", { id: e.id })
            }
          >
            {t("Source")}
          </button>
          <button onClick={() => call("policy")}>Fair Play</button>
          {!pre ? (
            <button
              className="primary"
              disabled={
                !e.title.trim() ||
                !e.id ||
                !["ready", "failure", "cancelled"].includes(phase)
              }
              onClick={async () => {
                const p = await run<Preview>("preview", {
                  ...e,
                  index,
                  link,
                  expected,
                });
                if (p) P(p);
              }}
            >
              {t(
                phase === "failure" || phase === "cancelled"
                  ? "Retry"
                  : link
                    ? "Download and inspect"
                    : "Choose package",
              )}
            </button>
          ) : (
            <button
              className="primary"
              disabled={
                !confirmed ||
                !!pre.conflicts.length ||
                (external &&
                  (!consent ||
                    !/^(Valid|NotSigned)(\r?\n|$)/.test(pre.signature)))
              }
              onClick={async () => {
                await run("install", { ...e, consent, confirmed });
                close();
              }}
            >
              {t("Install")}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
