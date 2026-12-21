import { useState } from "react";
import { ArrowUp, ArrowDown, Plus, Trash2, Braces } from "lucide-react";
import type { Device, Layer } from "./model";
const colors = ["#38a59d", "#506caa", "#dc9355", "#864d86", "#537782"];
function Stack({ device, selected }: { device: Device; selected: number }) {
  const layers = device.layers;
  const thick = layers.reduce((s, l) => s + Math.max(0, l.thickness_nm), 0);
  let offset = 0;
  return (
    <svg viewBox="0 0 290 148" className="stack" aria-hidden="true">
      {Array.from({ length: 4 }, (_, i) => (
        <path
          key={i}
          transform={"translate(" + (98 + i * 26) + " 3)"}
          d="M0 0l-16 24m0-8v8l8-3"
          fill="none"
          stroke="#ee722e"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      ))}
      {layers.map((l, i) => {
        const h =
            64 *
            (0.45 / layers.length +
              0.55 *
                (thick
                  ? Math.max(l.thickness_nm, 0) / thick
                  : 1 / layers.length)),
          y = offset + 29;
        offset += h;
        return (
          <g key={i} transform={"translate(35 " + y + ")"} fill={colors[i % 5]}>
            {i === 0 && (
              <>
                <path d="M0 26L65 0l142 16-65 26Z" />
                <path d="M0 26L65 0l142 16-65 26Z" fill="white" opacity=".19" />
                {Array.from({ length: 9 }, (_, j) => (
                  <path
                    key={j}
                    d={"M" + (8 + j * 15) + " " + (27 + j * 1.68) + "l65-26"}
                    stroke="#fff"
                    strokeWidth="1.5"
                    opacity=".7"
                  />
                ))}
              </>
            )}
            <path d={"M0 26l142 16v" + h + "l-142-16Z"} />
            <path d={"M142 42l65-26v" + h + "l-65 26Z"} />
            <path
              d={"M142 42l65-26v" + h + "l-65 26Z"}
              fill="#101934"
              opacity=".32"
            />
            <path
              d="M0 26l142 16 65-26"
              fill="none"
              stroke="white"
              strokeWidth=".85"
            />
            {i === selected && (
              <path
                d={"M13 " + (26 + h / 2) + "h-29"}
                stroke="#14253a"
                strokeWidth="2"
              />
            )}
            {i === selected && (
              <circle
                cx={13}
                cy={26 + h / 2}
                r={4}
                fill="#14253a"
                stroke="white"
              />
            )}
          </g>
        );
      })}
    </svg>
  );
}
function Num({
  label,
  value,
  on,
}: {
  label: string;
  value: number;
  on: (x: number) => void;
}) {
  return (
    <label>
      {label}
      <input
        type="number"
        step="any"
        value={
          Number.isFinite(value)
            ? Math.abs(value) >= 1e8
              ? value.toExponential()
              : value
            : ""
        }
        onChange={(e) => on(e.target.valueAsNumber)}
      />
    </label>
  );
}
import type { Settings } from "./model";
const capture = {
  donor: false,
  electron_cm3_s: 1e-8,
  hole_cm3_s: 1e-8,
  offset_ev: 0,
};
const materialOptions = [
  [
    "narrowing",
    "Band gap narrowing",
    "带隙收窄",
    { energy_ev: 0.006, reference_cm3: 1e17 },
  ],
  [
    "mobility",
    "Mobility",
    "迁移率",
    {
      min_n_cm2_vs: 1,
      min_p_cm2_vs: 1,
      dopant_cm3: 1e17,
      injection_cm3: 1e17,
      gamma: 0.7,
      delta: 1,
    },
  ],
  [
    "auger",
    "Auger enhancement",
    "俄歇增强",
    { amplitude: 2, injection_cm3: 1e17, dopant_cm3: 1e18 },
  ],
  ["defect", "Charged bulk trap", "带电体缺陷", { density_cm3: 1e13, capture }],
  [
    "right_defect",
    "Right sheet trap",
    "右侧界面陷阱",
    { density_cm2: 1e9, capture },
  ],
  [
    "right_emission",
    "Right thermionic transfer",
    "右侧热发射",
    { electron_cm_s: 1e6, hole_cm_s: 1e6 },
  ],
  [
    "right_tunnel",
    "Right WKB path · requires emission",
    "右侧 WKB 隧穿 · 需启用热发射",
    {
      width_nm: 1,
      electron_ev: 0.2,
      hole_ev: 0.4,
      electron_mass_ratio: 0.3,
      hole_mass_ratio: 0.5,
      electron_cm_s: 1e7,
      hole_cm_s: 1e7,
    },
  ],
  [
    "ions",
    "Mobile ions · transient only",
    "移动离子 · 仅瞬态",
    { density_cm3: 1e14, diffusion_cm2_s: 1e-8, sign: 1 },
  ],
] as const;
const deviceOptions = [
  [
    "front",
    "Front contact",
    "前接触",
    { electron_cm_s: 1e7, hole_cm_s: 1e3, barrier_ev: null },
  ],
  [
    "rear",
    "Rear contact",
    "背接触",
    { electron_cm_s: 3e3, hole_cm_s: 1e7, barrier_ev: null },
  ],
  ["optics", "Reflectance", "反射率", { front: 0.04, rear: 0.85 }],
  [
    "coherent",
    "Coherent films · omit mirrors",
    "相干薄膜 · 请关闭反射率",
    { incident_n: 1, exit_n: 1.5 },
  ],
  [
    "coating",
    "Coating · coherent only",
    "减反膜 · 仅相干模式",
    { index_n: 2, thickness_nm: 75 },
  ],
  ["adaptive", "Mesh refinement", "网格加密", { passes: 2, threshold_kt: 1 }],
  ["transient", "Time scan", "瞬态扫描", { dt_s: 1e-4, reverse: true }],
  ["fermi_dirac", "Fermi–Dirac statistics", "费米–狄拉克统计", true],
] as const;
function Advanced({
  cn,
  layer,
  value,
  update,
  last,
}: {
  cn: boolean;
  layer?: boolean;
  value?: Settings;
  update: (s: Settings) => void;
  last?: boolean;
}) {
  const v = value ?? {};
  function controls(
    s: Settings,
    change: (x: Settings) => void,
  ): React.ReactNode {
    return Object.entries(s).map(([key, item]) => {
      const set = (x: Settings[string]) => change({ ...s, [key]: x });
      if (item && typeof item === "object")
        return (
          <div key={key} className="grid wide">
            {controls(item, set)}
          </div>
        );
      if (typeof item === "boolean")
        return (
          <label key={key} className="wide">
            <input type="checkbox" checked={item} onChange={() => set(!item)} />
            {key === "reverse"
              ? cn
                ? "回扫"
                : "Return sweep"
              : cn
                ? "施主型"
                : "Donor"}
          </label>
        );
      if (key === "barrier_ev")
        return (
          <label key={key} className="wide">
            {cn ? "电子势垒 · eV" : "Electron barrier · eV"}
            <input
              type="number"
              step="any"
              value={item ?? ""}
              placeholder={cn ? "电中性" : "Neutral"}
              onChange={(e) =>
                set(e.target.value === "" ? null : e.target.valueAsNumber)
              }
            />
          </label>
        );
      return <Num key={key} label={key} value={Number(item)} on={set} />;
    });
  }
  return (
    <details className="advanced">
      <summary>
        {layer
          ? cn
            ? "材料与界面"
            : "Material and interfaces"
          : cn
            ? "高级物理"
            : "Advanced physics"}
      </summary>
      <p>
        {cn
          ? "勾选后填入合成示例值。请按器件修改，单位见字段名。"
          : "Enabling a model fills in illustrative values. Adjust them for your device. Field names include units."}
      </p>
      {(layer ? materialOptions : deviceOptions).map(([k, en, zh, initial]) => {
        const current = v[k];
        if (last && k.startsWith("right_") && !current) return null;
        return (
          <div key={k}>
            <label>
              <input
                type="checkbox"
                checked={!!current}
                onChange={(e) =>
                  update({
                    ...v,
                    [k]: e.target.checked
                      ? initial
                      : initial === true
                        ? false
                        : null,
                  })
                }
              />
              {cn ? zh : en}
            </label>
            {current && typeof current === "object" && (
              <div className="grid">
                {controls(current, (x) => update({ ...v, [k]: x }))}
              </div>
            )}
          </div>
        );
      })}
    </details>
  );
}
type Props = {
  d: Device;
  edit: (d: Device) => void;
  cn: boolean;
  open: () => void;
  busy: boolean;
  idx: number;
  set: (n: number) => void;
  sweep: (end: number, count: number) => void;
};
export function Editor({ d, edit, cn, open, busy, idx, set, sweep }: Props) {
  const [exp, experiment] = useState(false);
  const [end, to] = useState(500),
    [count, steps] = useState(4);
  const l = d.layers[idx];
  const t = (a: string, b: string) => (cn ? b : a);
  function patch(fields: Partial<Layer>) {
    edit({
      ...d,
      layers: d.layers.map((layer, i) =>
        i === idx ? { ...layer, ...fields } : layer,
      ),
    });
  }
  function move(by: number) {
    const layers = d.layers.slice();
    layers.splice(idx, 1);
    layers.splice(idx + by, 0, l);
    set(idx + by);
    edit({ ...d, layers });
  }
  function action(
    label: string,
    icon: React.ReactNode,
    fn: () => void,
    disabled = false,
  ) {
    return (
      <button
        className="small"
        title={label}
        aria-label={label}
        disabled={disabled}
        onClick={fn}
      >
        {icon}
      </button>
    );
  }
  const fields: [keyof Layer, string][] = [
    ["thickness_nm", t("Thickness · nm", "厚度 · nm")],
    ["cells", t("Mesh cells", "网格数")],
    ["gap_ev", t("Band gap · eV", "带隙 · eV")],
    ["affinity_ev", t("Affinity · eV", "电子亲和能 · eV")],
    ["doping_cm3", t("Net doping · cm⁻³", "净掺杂 · cm⁻³")],
    ["epsilon_r", t("Permittivity · εᵣ", "相对介电常数")],
    ["mu_n_cm2_vs", "μₙ · cm²/Vs"],
    ["mu_p_cm2_vs", "μₚ · cm²/Vs"],
  ];
  return (
    <fieldset disabled={busy}>
      <div className="switch">
        {[false, true].map((v, i) => (
          <button
            key={i}
            aria-pressed={v === exp}
            onClick={() => experiment(v)}
          >
            {v ? t("Experiment", "实验条件") : t("Device", "器件结构")}
          </button>
        ))}
      </div>
      {!exp ? (
        <>
          <div className="line">
            <h2>{t("Layer stack", "器件分层")}</h2>
            <small>
              {+d.layers.reduce((a, b) => a + b.thickness_nm, 0).toPrecision(6)}{" "}
              nm
            </small>
          </div>
          <Stack device={d} selected={idx} />
          <div className="layers">
            {d.layers.map((row, i) => (
              <button
                className="layer"
                key={i}
                aria-pressed={i === idx}
                onClick={() => set(i)}
              >
                <i style={{ background: colors[i % 5] }} />
                <strong>{row.id}</strong>
                <small>
                  {row.doping_cm3 > 0 ? "n" : row.doping_cm3 < 0 ? "p" : "i"}
                </small>
                {row.thickness_nm} nm
              </button>
            ))}
          </div>
          <div className="line tools">
            {action(
              t("Duplicate layer", "复制层"),
              <Plus />,
              () => {
                let name = "Layer " + (d.layers.length + 1);
                while (d.layers.some((a) => a.id === name)) name += "+";
                edit({ ...d, layers: [...d.layers, { ...l, id: name }] });
                set(d.layers.length);
              },
              d.layers.length >= 64,
            )}
            {action(t("Move up", "上移"), <ArrowUp />, () => move(-1), !idx)}
            {action(
              t("Move down", "下移"),
              <ArrowDown />,
              () => move(1),
              idx === d.layers.length - 1,
            )}
            {action(
              t("Delete layer", "删除层"),
              <Trash2 />,
              () => {
                edit({ ...d, layers: d.layers.filter((_, i) => idx !== i) });
                set(Math.max(0, idx - 1));
              },
              d.layers.length === 1,
            )}
          </div>
          <div className="grid">
            <label className="wide">
              {t("Layer name", "层名称")}
              <input
                value={l.id}
                onChange={(e) => patch({ id: e.target.value })}
              />
            </label>
            {fields.map(([k, label]) => (
              <Num
                key={k}
                label={label}
                value={Number(l[k])}
                on={(v) => patch({ [k]: v })}
              />
            ))}
          </div>
          <details className="advanced">
            <summary>{t("Optical properties", "光学参数")}</summary>
            <label>
              <input
                type="checkbox"
                checked={!!l.parasitic}
                onChange={(e) => patch({ parasitic: e.target.checked })}
              />
              {t("Parasitic absorption only", "仅寄生吸收")}
            </label>
            {d.spectrum.length <= 16 ? (
              d.spectrum.map((b, i) => (
                <div key={i} className="grid">
                  <Num
                    label={b.wavelength_nm + " nm · α (cm⁻¹)"}
                    value={l.absorption_cm1[i]}
                    on={(v) =>
                      patch({
                        absorption_cm1: l.absorption_cm1.map((a, j) =>
                          i === j ? v : a,
                        ),
                      })
                    }
                  />
                  {l.index_n && (
                    <Num
                      label={b.wavelength_nm + " nm · n"}
                      value={l.index_n[i]}
                      on={(v) =>
                        patch({
                          index_n: l.index_n?.map((a, j) => (i === j ? v : a)),
                        })
                      }
                    />
                  )}
                </div>
              ))
            ) : (
              <p>
                {t(
                  "Edit long spectra in the device file.",
                  "长光谱请在器件文件中编辑。",
                )}
              </p>
            )}
          </details>
          <Advanced
            cn={cn}
            layer
            last={idx === d.layers.length - 1}
            value={l.material}
            update={(material) => patch({ material })}
          />
          {l.material?.auger && (
            <div className="grid">
              {(["auger_n_cm6_s", "auger_p_cm6_s"] as const).map((k) => (
                <Num
                  key={k}
                  label={k}
                  value={l[k] ?? 0}
                  on={(x) => patch({ [k]: x })}
                />
              ))}
            </div>
          )}
          <details>
            <summary>{t("Thickness sweep", "层厚扫描")}</summary>
            <p>
              {t(
                "Start at current thickness. Each point creates a run.",
                "从当前厚度开始，每个点保存一次运行。",
              )}
            </p>
            <div className="grid">
              <Num label={t("End · nm", "终点 · nm")} value={end} on={to} />
              <Num
                label={t("Runs · 2–8", "次数 · 2–8")}
                value={count}
                on={steps}
              />
            </div>
            <button
              className="plain"
              disabled={
                !Number.isInteger(count) || count < 2 || count > 8 || !(end > 0)
              }
              onClick={() => sweep(end, count)}
            >
              {t("Run sweep", "开始扫描")}
            </button>
          </details>
        </>
      ) : (
        <>
          <h2>{t("Operating conditions", "工作条件")}</h2>
          <div className="grid">
            <Num
              label={t("Temperature · K", "温度 · K")}
              value={d.temperature_k}
              on={(v) => edit({ ...d, temperature_k: v })}
            />
            <Num
              label={t("Voltage points", "电压点数")}
              value={d.scan.points}
              on={(v) => edit({ ...d, scan: { ...d.scan, points: v } })}
            />
            {(["start_v", "end_v"] as const).map((k, i) => (
              <Num
                key={k}
                label={
                  i
                    ? t("End Vj · V", "终点 Vj · V")
                    : t("Start Vj · V", "起点 Vj · V")
                }
                value={d.scan[k]}
                on={(v) => edit({ ...d, scan: { ...d.scan, [k]: v } })}
              />
            ))}
            <Num
              label="Rs · Ω cm²"
              value={d.circuit.series_ohm_cm2}
              on={(v) =>
                edit({ ...d, circuit: { ...d.circuit, series_ohm_cm2: v } })
              }
            />
            <label>
              Rsh · Ω cm²
              <input
                type="number"
                step="any"
                placeholder="∞"
                value={d.circuit.shunt_ohm_cm2 ?? ""}
                onChange={(e) =>
                  edit({
                    ...d,
                    circuit: {
                      ...d.circuit,
                      shunt_ohm_cm2: e.target.value
                        ? e.target.valueAsNumber
                        : null,
                    },
                  })
                }
              />
            </label>
          </div>
          <Advanced
            cn={cn}
            value={d.physics}
            update={(physics) =>
              edit({
                ...d,
                physics,
                layers: d.layers.map((layer) => ({
                  ...layer,
                  index_n: physics.coherent
                    ? (layer.index_n ?? d.spectrum.map(() => 1.5))
                    : undefined,
                })),
              })
            }
          />
          <h2>
            {t("Illumination", "入射光")} · {d.spectrum.length}{" "}
            {t("bins", "波段")}
          </h2>
          <p>
            {t("Incident power", "入射功率")} ·{" "}
            {+d.spectrum.reduce((a, b) => a + b.power_w_m2, 0).toPrecision(6)}{" "}
            W/m²
          </p>
          {d.spectrum.length <= 8 ? (
            d.spectrum.map((b, i) => (
              <div className="grid" key={i}>
                {(["wavelength_nm", "power_w_m2"] as const).map((k, j) => (
                  <Num
                    key={k}
                    label={
                      j
                        ? t("Power · W/m²", "功率 · W/m²")
                        : t("Wavelength · nm", "波长 · nm")
                    }
                    value={b[k]}
                    on={(v) =>
                      edit({
                        ...d,
                        spectrum: d.spectrum.map((a, n) =>
                          i === n ? { ...a, [k]: v } : a,
                        ),
                      })
                    }
                  />
                ))}
              </div>
            ))
          ) : (
            <p>{t("Edit spectral bins in JSON.", "请在 JSON 中修改光谱。")}</p>
          )}
          <h2>{t("Source", "来源")}</h2>
          <p>{d.source}</p>
        </>
      )}
      <button className="plain" onClick={open}>
        <Braces />
        {t("Edit full device JSON", "编辑完整器件 JSON")}
      </button>
    </fieldset>
  );
}
