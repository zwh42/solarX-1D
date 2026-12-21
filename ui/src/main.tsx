import { useState, useRef, useEffect } from "react";
import { createRoot } from "react-dom/client";
import {
  Play,
  FolderOpen,
  Save,
  Download,
  CheckCircle2,
  Layers,
  Square,
  X,
  History,
  Activity,
} from "lucide-react";
import example from "../../examples/junction.yaml?raw";
import mark from "../../docs/figures/mark.svg";
import { Editor } from "./Editor";
import { Graph, type Mode } from "./Graph";
import {
  type Device,
  type Run,
  type Entry,
  type Probe,
  compute,
  save,
  show,
  csv,
  layers,
  snapshot,
  spectralCsv,
  cancel,
} from "./model";
import "./style.css";
const pretty = (v: unknown) => JSON.stringify(v, null, 2);
const metrics = [
  ["jsc_ma_cm2", "Jsc", "mA/cm²"],
  ["voc_v", "Voc", "V"],
  ["ff_pct", "FF", "%"],
  ["pce_pct", "PCE", "%"],
];
const modes: Mode[] = ["jv", "power", "bands", "density", "rates", "eqe"];
function App() {
  const [cn, chinese] = useState(navigator.language.startsWith("zh"));
  const t = (en: string, zh: string) => (cn ? zh : en);
  const [d, device] = useState<Device>(),
    [idx, set] = useState(0);
  const [history, runs] = useState<Entry[]>([]),
    [id, select] = useState(0),
    [extra, overlay] = useState<number[]>([]);
  const [busy, working] = useState(false),
    [error, fail] = useState(""),
    [dirty, stale] = useState(false);
  const [mode, view] = useState<Mode>("jv"),
    [full, expand] = useState(false),
    [probes, response] = useState<Probe[]>([]);
  const [menu, toggle] = useState(false),
    [draft, type] = useState("");
  const picker = useRef<HTMLInputElement>(null),
    editor = useRef<HTMLDialogElement>(null);
  const number = useRef(0),
    stop = useRef(false);
  const current = history.find((e) => e.id === id),
    r = current?.run;
  const compare = history.filter((e) => extra.includes(e.id) && id !== e.id);
  const spatial = ["bands", "density", "rates"].includes(mode);
  const dynamic = !!r?.device.physics?.transient;
  const pt = r?.curve[r.profile.index];
  function edit(s: Device) {
    device(s);
    stale(true);
    fail("");
  }
  function restore(e: Entry) {
    device(e.run.device);
    set(0);
    select(e.id);
    stale(false);
    fail("");
    overlay([]);
    response([]);
    view("jv");
    expand(false);
  }
  async function task(f: () => Promise<void>) {
    if (busy) return;
    working(true);
    fail("");
    stop.current = false;
    try {
      await f();
    } catch (e) {
      fail(stop.current ? t("Cancelled", "已取消") : String(e));
    } finally {
      working(false);
    }
  }
  async function run(input: Device) {
    const result = await compute<Run>("run", input);
    if (stop.current) return;
    const entry = { id: ++number.current, run: result };
    runs((old) => [entry, ...old].slice(0, 12));
    restore(entry);
  }
  function load(text: string, auto = false) {
    return task(async () => {
      const input = await compute<Device>("check", text);
      if (stop.current) return;
      editor.current?.close();
      edit(input);
      set(0);
      if (auto) await run(input);
    });
  }
  useEffect(() => {
    void load(example, true);
  }, []);
  useEffect(() => {
    document.documentElement.lang = cn ? "zh-CN" : "en";
  }, [cn]);
  function sweep(end: number, count: number) {
    void task(async () => {
      const ids: number[] = [];
      const start = d!.layers[idx].thickness_nm;
      for (let j = 0; j < count && !stop.current; j++) {
        const val = start + ((end - start) * j) / (count - 1);
        await run({
          ...d!,
          layers: d!.layers.map((l, i) =>
            i === idx ? { ...l, thickness_nm: val } : l,
          ),
        });
        ids.push(number.current);
        set(idx);
        overlay(ids.slice(0, -1).slice(-4));
      }
    });
  }
  function change(m: Mode) {
    view(m);
    if (m === "eqe" && !probes.length && r?.device.spectrum.length)
      void task(async () => response(await compute<Probe[]>("eqe", r.device)));
  }
  const alert = error && (
    <div role="alert">
      {error}
      <button aria-label={t("Dismiss", "关闭")} onClick={() => fail("")}>
        <X />
      </button>
    </div>
  );
  return (
    <>
      <header>
        <img src={mark} alt="" width={36} />
        <h1>SolarX-1D</h1>
        <span className="name">{d?.name}</span>
        <button
          className="mobile"
          aria-expanded={menu}
          onClick={() => toggle(!menu)}
        >
          <Layers />
          {t("Edit", "编辑")}
        </button>
        <button className="lang" onClick={() => chinese(!cn)}>
          {cn ? "EN" : "中文"}
        </button>
        <input
          hidden
          type="file"
          accept=".yaml,.yml,.json"
          ref={picker}
          onChange={async (e) => {
            const f = e.target.files?.[0];
            e.target.value = "";
            if (f)
              try {
                if (f.size > 1048576) throw Error("Max 1 MiB");
                await load(await f.text());
              } catch (e) {
                fail(String(e));
              }
          }}
        />
        <button
          aria-label={t("Open", "打开")}
          disabled={busy}
          onClick={() => picker.current?.click()}
        >
          <FolderOpen />
          <span>{t("Open", "打开")}</span>
        </button>
        <button
          aria-label={t("Save device", "保存器件")}
          disabled={busy || !d}
          onClick={() => save("device.json", pretty(d))}
        >
          <Save />
          <span>{t("Save", "保存")}</span>
        </button>
        {busy ? (
          <button
            className="run"
            onClick={() => {
              stop.current = true;
              void cancel().catch((e) => fail(String(e)));
            }}
          >
            <Square />
            {t("Cancel", "取消")}
          </button>
        ) : (
          <button
            className="run"
            disabled={!d}
            onClick={() => {
              toggle(false);
              void task(() => run(d!));
            }}
          >
            <Play />
            {t("Run", "运行")}
            <span>{t("simulation", "模拟")}</span>
          </button>
        )}
      </header>
      <div className="workspace">
        <aside className={menu ? "open" : ""}>
          {d && (
            <Editor
              {...{ d, idx, set, edit, busy, cn, sweep }}
              open={() => {
                type(pretty(d));
                editor.current?.showModal();
              }}
            />
          )}
        </aside>
        <main>
          {alert}
          <div className="line status" aria-live="polite">
            <h2>
              {r
                ? "#" + String(id).padStart(2, "0") + "  /  " + r.device.name
                : t("Simulation", "仿真")}
            </h2>
            {busy ? (
              <small>{t("Computing…", "正在计算…")}</small>
            ) : dirty ? (
              <small className="warn">
                {r
                  ? t(
                      "Inputs changed · previous result",
                      "输入已变更 · 仍显示上次结果",
                    )
                  : t("Ready to run", "等待运行")}
              </small>
            ) : (
              r && (
                <small>
                  <CheckCircle2 />
                  {t("Converged", "已收敛")}
                </small>
              )
            )}
          </div>
          {r && current ? (
            <>
              <div className="metrics">
                {dynamic
                  ? [
                      [t("Duration", "总时长"), r.curve.at(-1)?.time_s, "s"],
                      [t("Steps", "步数"), r.curve.length - 1, ""],
                      ["J₀", r.curve[0].current_ma_cm2, "mA/cm²"],
                      [
                        t("Final J", "末态 J"),
                        r.curve.at(-1)?.current_ma_cm2,
                        "mA/cm²",
                      ],
                    ].map(([label, value, units]) => (
                      <div key={label}>
                        <label>{label}</label>
                        <strong>{+Number(value).toPrecision(5)}</strong>{" "}
                        <small>{units}</small>
                      </div>
                    ))
                  : metrics.map(([k, l, u]) => (
                      <div key={k}>
                        <label>{l}</label>
                        <strong>
                          {show(r.metrics[k], k === "voc_v" ? 3 : 2)}
                        </strong>{" "}
                        <small>{u}</small>
                      </div>
                    ))}
              </div>
              {dynamic && (
                <p>
                  {t(
                    "Time scan in acquisition order. Steady-state efficiency and EQE are unavailable.",
                    "按采样顺序绘制瞬态扫描，暂不计算稳态效率和 EQE。",
                  )}
                </p>
              )}
              {!dynamic && r.metrics.pce_pct == null && (
                <p className="warn">
                  {t(
                    "Missing efficiency. Check illumination, sign and scan coverage of both axes.",
                    "无法计算效率，请检查光照、方向和两个轴截点的覆盖范围。",
                  )}
                </p>
              )}
              <section>
                <nav>
                  {modes.map((m, i) => (
                    <button
                      key={m}
                      disabled={busy || (dynamic && m === "eqe")}
                      aria-pressed={m === mode}
                      onClick={() => change(m)}
                    >
                      {
                        [
                          "J–V",
                          "P–V",
                          t("Bands", "能带"),
                          t("Carriers", "载流子"),
                          t("Rates", "产生与复合"),
                          "EQE",
                        ][i]
                      }
                    </button>
                  ))}
                </nav>
                <div className="plotbody">
                  <div className="options">
                    {spatial ? (
                      <label>
                        {t("Profile", "剖面")}{" "}
                        <select
                          disabled={busy}
                          value={r.profile.index}
                          onChange={(e) => {
                            const index = Number(e.target.value);
                            void task(async () => {
                              const result = await compute<Run>(
                                "run",
                                r.device,
                                index,
                              );
                              runs((old) =>
                                old.map((a) =>
                                  a.id === id ? { ...a, run: result } : a,
                                ),
                              );
                            });
                          }}
                        >
                          {r.curve.map((p, i) => (
                            <option key={i} value={i}>
                              Vj {show(p.junction_v, 4)} V{" "}
                              {p.time_s != null &&
                                " · " + +p.time_s.toPrecision(5) + " s"}
                            </option>
                          ))}
                        </select>
                      </label>
                    ) : mode === "eqe" ? (
                      <button
                        className="plain"
                        disabled={!probes.length || busy}
                        onClick={() =>
                          save("spectrum-" + id + ".csv", spectralCsv(probes))
                        }
                      >
                        <Download />
                        EQE / IQE CSV · 1 W/m²
                      </button>
                    ) : (
                      <label>
                        <input
                          type="checkbox"
                          checked={full}
                          onChange={(e) => expand(e.target.checked)}
                        />
                        {t("Full scan", "完整扫描")}
                      </label>
                    )}
                  </div>
                  <Graph {...{ current, mode, compare, full, probes, cn }} />
                </div>
                <div className="line foot">
                  <small>
                    {r.device.temperature_k} K · {+r.incident_w_m2.toFixed(3)}{" "}
                    W/m² · {r.curve.length} {t("points", "点")}
                  </small>
                  <button
                    disabled={busy || (mode === "eqe" && !probes.length)}
                    onClick={() =>
                      save(
                        "report-" + id + ".html",
                        snapshot(
                          [
                            current,
                            ...(mode === "jv" || mode === "power"
                              ? compare
                              : []),
                          ],
                          cn,
                          mode === "eqe" ? probes : [],
                        ),
                      )
                    }
                  >
                    <Download />
                    HTML
                  </button>
                  <button
                    disabled={mode === "eqe" && !probes.length}
                    onClick={() =>
                      save(
                        "run-" + id + (mode === "eqe" ? "-eqe" : "") + ".json",
                        pretty(
                          mode === "eqe" ? { device: r.device, probes } : r,
                        ),
                      )
                    }
                  >
                    <Download />
                    JSON
                  </button>
                  <button onClick={() => save("curve-" + id + ".csv", csv(r))}>
                    <Download />
                    J–V CSV
                  </button>
                </div>
              </section>
              <details className="diag">
                <summary>
                  <Activity />
                  {t("Solver diagnostics", "求解诊断")} ·{" "}
                  {t("max ΔJ", "最大 ΔJ")}{" "}
                  {Math.max(
                    ...r.curve.map((p) => p.diagnostics.spread_a_m2),
                  ).toExponential(2)}{" "}
                  A/m²
                </summary>
                <p>
                  Vj {show(pt?.junction_v, 4)} V · {t("iterations", "迭代")}{" "}
                  {pt?.diagnostics.iterations} · {t("residual", "残差")}{" "}
                  {pt?.diagnostics.residual.toExponential(2)} ·{" "}
                  {pt?.diagnostics.equation} [{pt?.diagnostics.worst_cell}]
                </p>
                <p>{r.device.source}</p>
                <code>{r.digest}</code>
                <button
                  className="plain"
                  onClick={() => save("layers-" + id + ".csv", layers(r))}
                >
                  <Download />
                  {t("Layer table CSV", "分层转录表 CSV")}
                </button>
              </details>
              <div className="line recent">
                <h2>
                  <History />
                  {t("Run history", "运行记录")}
                </h2>
                <small>
                  {t("Select up to 4 curves to compare", "最多叠加 4 条曲线")}
                </small>
              </div>
              <div className="table">
                <table>
                  <thead>
                    <tr>
                      <th>{t("Plot", "叠图")}</th>
                      <th>{t("Restore device", "恢复器件")}</th>
                      <th>nm</th>
                      <th>Jsc</th>
                      <th>Voc</th>
                      <th>FF %</th>
                      <th>PCE %</th>
                    </tr>
                  </thead>
                  <tbody>
                    {history.map((e) => (
                      <tr key={e.id} className={id === e.id ? "current" : ""}>
                        <td>
                          <input
                            aria-label={"#" + e.id}
                            type="checkbox"
                            disabled={
                              id === e.id ||
                              (!extra.includes(e.id) && extra.length >= 4)
                            }
                            checked={id === e.id || extra.includes(e.id)}
                            onChange={(ev) => {
                              overlay(
                                ev.target.checked
                                  ? [...extra, e.id]
                                  : extra.filter((i) => i !== e.id),
                              );
                              if (mode !== "power") view("jv");
                            }}
                          />
                        </td>
                        <td>
                          <button disabled={busy} onClick={() => restore(e)}>
                            #{String(e.id).padStart(2, "0")} ·{" "}
                            {e.run.device.name}
                          </button>
                        </td>
                        <td>
                          {
                            +e.run.device.layers
                              .reduce((a, b) => a + b.thickness_nm, 0)
                              .toPrecision(6)
                          }
                        </td>
                        {metrics.map(([k]) => (
                          <td key={k}>{show(e.run.metrics[k], 3)}</td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </>
          ) : (
            <div className="placeholder">
              {busy
                ? t("Preparing device…", "正在准备器件…")
                : t("Open a device and press Run.", "打开器件后点击运行。")}
            </div>
          )}
        </main>
      </div>
      <dialog ref={editor}>
        <h2>{t("Device definition", "器件定义")}</h2>
        <textarea
          aria-label="JSON"
          spellCheck="false"
          value={draft}
          onChange={(e) => type(e.target.value)}
        />
        {alert}
        <div className="line">
          <button onClick={() => editor.current?.close()}>
            {t("Close", "关闭")}
          </button>
          <button className="run" disabled={busy} onClick={() => load(draft)}>
            {t("Validate & apply", "校验并应用")}
          </button>
        </div>
      </dialog>
    </>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
