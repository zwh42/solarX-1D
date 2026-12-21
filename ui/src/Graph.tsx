import { useState, useEffect } from "react";
import { type Entry, type Probe, type Run, show } from "./model";

type Series = {
  gaps?: Set<number>;
  label: string;
  color: string;
  xy: [number, number][];
};
export type Mode = "jv" | "power" | "bands" | "density" | "rates" | "eqe";
const hot = "#df521e",
  cool = "#117b83",
  ink = "#33466d";
function data(run: Run, mode: Mode, probes: Probe[], cn: boolean): Series[] {
  const cells = run.profile.cells;
  const field = (
    key: string,
    label: string,
    color: string,
    log = false,
  ): Series => ({
    label,
    color,
    xy: cells.map((c) => [c.x_nm, log ? Math.log10(c[key]) : c[key]]),
  });
  if (mode === "bands")
    return [
      field("ec_ev", "Ec", cool),
      field("ev_ev", "Ev", ink),
      field("efn_ev", "EFn", hot),
      field("efp_ev", "EFp", "#a563a3"),
    ];
  if (mode === "density")
    return [
      field("n_cm3", cn ? "电子" : "Electrons", cool, true),
      field("p_cm3", cn ? "空穴" : "Holes", hot, true),
      ...run.device.layers.flatMap((l, i) => {
        const active = cells.filter(
          (c) => c.layer_index === i && c.ion_cm3 > 0,
        );
        return active.length
          ? [
              {
                label: (cn ? "离子 · " : "Ions · ") + l.id,
                color: ink,
                xy: active.map(
                  (c) => [c.x_nm, Math.log10(c.ion_cm3)] as [number, number],
                ),
              },
            ]
          : [];
      }),
    ];
  if (mode === "rates")
    return [
      field("generation_cm3_s", cn ? "光生" : "Generation", cool),
      field("recombination_cm3_s", cn ? "净复合" : "Net recombination", hot),
    ];
  if (mode === "eqe") {
    const spectral: Series[] = [
      {
        label: "EQE",
        color: cool,
        xy: probes.map((p) => [p.wavelength_nm, p.eqe * 100]),
      },
      {
        label: cn ? "有效吸收" : "Active absorption",
        color: ink,
        xy: probes.map((p) => [
          p.wavelength_nm,
          100 * p.optics.active_absorption,
        ]),
      },
    ];
    const iqe: Series = { label: "IQE", color: hot, xy: [], gaps: new Set() };
    for (const p of probes) {
      if (p.iqe === null) iqe.gaps!.add(iqe.xy.length);
      else iqe.xy.push([p.wavelength_nm, 100 * p.iqe]);
    }
    if (iqe.xy.length) spectral.push(iqe);
    return spectral;
  }
  const power = mode === "power";
  return [
    {
      label: power ? "P–V" : "J–V",
      color: hot,
      xy: run.curve.map((p) => [
        p.voltage_v,
        power ? p.power_mw_cm2 : p.current_ma_cm2,
      ]),
    },
  ];
}

function scale(lo: number, hi: number, n: number) {
  if (lo === hi) {
    const pad = Math.max(0.5, Math.abs(lo) * 0.05);
    lo -= pad;
    hi += pad;
  }
  const raw = (hi - lo) / n;
  const mag = 10 ** Math.floor(Math.log10(raw));
  const step = ([1, 2, 2.5, 5, 10].find((r) => r * mag >= raw) ?? 10) * mag;
  const start = Math.floor(lo / step),
    end = Math.ceil(hi / step);
  return {
    lo: start * step,
    hi: end * step,
    ticks: Array.from(
      { length: Math.min(end - start + 1, 20) },
      (_, i) => (start + i) * step,
    ),
  };
}
const fmt = (x: number) =>
  Math.abs(x) >= 1e5 || (x !== 0 && Math.abs(x) < 0.001)
    ? x.toExponential(1)
    : String(+x.toPrecision(4));
export function Graph({
  current,
  mode,
  compare,
  full,
  probes,
  cn,
}: {
  current: Entry;
  mode: Mode;
  compare: Entry[];
  full: boolean;
  probes: Probe[];
  cn: boolean;
}) {
  const [pointer, setPointer] = useState<number | null>(null);
  const [narrow, setNarrow] = useState(window.innerWidth <= 540);
  useEffect(() => {
    const update = () => setNarrow(window.innerWidth <= 540);
    window.addEventListener("resize", update);
    return () => window.removeEventListener("resize", update);
  }, []);
  const run = current.run;
  const electrical = mode === "jv" || mode === "power";
  const series = data(run, mode, probes, cn);
  if (electrical) {
    series[0].label =
      (cn ? "运行 " : "Run ") + String(current.id).padStart(2, "0");
    compare.forEach((entry, i) =>
      series.push({
        ...data(entry.run, mode, [], cn)[0],
        color: [cool, ink, "#947045", "#854ca2"][i % 4],
        label: (cn ? "运行 " : "Run ") + String(entry.id).padStart(2, "0"),
      }),
    );
  }
  const m = run.metrics;
  const power = mode === "power";
  const quadrant =
    electrical &&
    !full &&
    m.voc_v != null &&
    compare.every((c) => c.run.metrics.voc_v != null);
  if (quadrant) {
    series.forEach((s, i) => {
      const metrics = [current, ...compare][i].run.metrics;
      s.xy = s.xy
        .filter(([x, y]) => x > 0 && x < metrics.voc_v! && y >= 0)
        .sort((a, b) => a[0] - b[0]);
      s.xy.unshift([0, power ? 0 : metrics.jsc_ma_cm2!]);
      s.xy.push([metrics.voc_v!, 0]);
    });
  }
  if (!series[0].xy.length)
    return (
      <div className="placeholder">
        {cn
          ? "无光谱数据，请添加光谱并计算响应。"
          : "Add spectral bins and calculate the response."}
      </div>
    );
  const w = narrow ? 446 : 820,
    h = 345,
    left = 81,
    right = w - 29,
    top = 18,
    bottom = 290;
  const xx = series.flatMap((s) => s.xy.map((p) => p[0]));
  const yy = series.flatMap((s) => s.xy.map((p) => p[1]));
  if (power && m.pmax_mw_cm2 != null) yy.push(m.pmax_mw_cm2);
  const xs = scale(Math.min(...xx), Math.max(...xx), narrow ? 4 : 7);
  const ys = scale(Math.min(...yy), Math.max(...yy), 6);
  const x = (v: number) =>
    left + ((v - xs.lo) / (xs.hi - xs.lo)) * (right - left);
  const y = (v: number) =>
    bottom - ((v - ys.lo) / (ys.hi - ys.lo)) * (bottom - top);
  const xLabel = electrical
    ? cn
      ? "端电压 (V)"
      : "Terminal voltage (V)"
    : mode === "eqe"
      ? cn
        ? "波长 (nm)"
        : "Wavelength (nm)"
      : cn
        ? "器件深度 (nm)"
        : "Depth (nm)";
  const yLabel = {
    jv: cn ? "电流密度 (mA/cm²)" : "Current density (mA/cm²)",
    power: cn ? "功率密度 (mW/cm²)" : "Power density (mW/cm²)",
    bands: cn ? "能量 (eV)" : "Energy (eV)",
    density: "log₁₀ (cm⁻³)",
    rates: cn ? "速率 (cm⁻³ s⁻¹)" : "Rate (cm⁻³ s⁻¹)",
    eqe: cn ? "光谱响应 (%)" : "Spectral response (%)",
  }[mode];
  const marker =
    electrical && m.vmpp_v != null && m.pmax_mw_cm2 != null
      ? [x(m.vmpp_v), y(power ? m.pmax_mw_cm2 : m.pmax_mw_cm2 / m.vmpp_v)]
      : null;
  const selected =
    pointer == null
      ? null
      : series[0].xy.reduce((a, b) =>
          Math.abs(x(b[0]) - pointer) < Math.abs(x(a[0]) - pointer) ? b : a,
        );
  return (
    <>
      <div className="legend">
        {series.map((s) => (
          <span key={s.label}>
            <i style={{ background: s.color }} />
            {s.label}
          </span>
        ))}
        {marker && (
          <span>
            <b /> {cn ? "最大功率点" : "Maximum power point"}
          </span>
        )}
      </div>
      <svg
        className="plot"
        role="img"
        aria-label={yLabel + " / " + xLabel}
        viewBox={"0 0 " + w + " " + h}
        onPointerMove={(e) => {
          const mat = e.currentTarget.getScreenCTM();
          if (mat) setPointer((e.clientX - mat.e) / mat.a);
        }}
        onPointerLeave={() => setPointer(null)}
      >
        <defs>
          <linearGradient id="wash" x1="0" x2="0" y1="0" y2="1">
            <stop stopColor="#ff9358" stopOpacity=".22" />
            <stop offset="1" stopColor="#ff9358" stopOpacity=".02" />
          </linearGradient>
        </defs>
        {ys.ticks.map((v) => (
          <g key={v}>
            <path
              d={"M" + left + " " + y(v) + "H" + right}
              stroke={v === 0 ? "#b5bdc6" : "#e1e6e9"}
            />
            <text x={left - 12} y={y(v) + 5} textAnchor="end">
              {fmt(v)}
            </text>
          </g>
        ))}
        {xs.ticks.map((v) => (
          <g key={v}>
            <path
              d={"M" + x(v) + " " + top + "V" + bottom}
              stroke={v === 0 ? "#b5bdc6" : "#e1e6e9"}
              strokeDasharray={v === 0 ? undefined : "3 5"}
            />
            <text x={x(v)} y={bottom + 21} textAnchor="middle">
              {fmt(v)}
            </text>
          </g>
        ))}
        <text
          className="axis"
          transform="translate(15,154)rotate(-90)"
          textAnchor="middle"
        >
          {yLabel}
        </text>
        <text
          className="axis"
          x={(left + right) / 2}
          y={341}
          textAnchor="middle"
        >
          {xLabel}
        </text>
        {series.map((s, i) => {
          const d = s.xy
            .map(
              ([a, b], j) =>
                (j && !s.gaps?.has(j) ? "L" : "M") +
                x(a).toFixed(2) +
                " " +
                y(b).toFixed(2),
            )
            .join(" ");
          return (
            <g key={s.label}>
              {i === 0 && quadrant && (
                <path
                  d={d + "L" + left + " " + bottom + "Z"}
                  fill="url(#wash)"
                />
              )}
              <path
                d={d}
                fill="none"
                stroke={s.color}
                strokeWidth={i ? 2.3 : 3}
                strokeLinejoin="round"
                strokeDasharray={electrical && i ? "7 4" : undefined}
              />
              {s.xy.length <= 60 &&
                s.xy.map(([a, b], j) => (
                  <circle
                    key={j}
                    cx={x(a)}
                    cy={y(b)}
                    r={s.xy.length < 4 ? 5 : 2.5}
                    fill={s.color}
                  />
                ))}
            </g>
          );
        })}
        {marker && (
          <g>
            <path
              d={"M" + marker[0] + " " + bottom + "V" + marker[1] + "H" + left}
              stroke="#8c664f"
              strokeDasharray="5 5"
              fill="none"
            />
            <circle
              cx={marker[0]}
              cy={marker[1]}
              r="7"
              fill="#15243a"
              stroke="white"
              strokeWidth="2.5"
            />
            {quadrant && (
              <g
                transform={
                  "translate(" +
                  Math.max(left + 4, marker[0] - 142) +
                  "," +
                  Math.min(bottom - 58, marker[1] + 18) +
                  ")"
                }
              >
                <rect width="132" height="47" rx="6" fill="#15243a" />
                <text x={12} y={19} className="tip">
                  MPP · {show(m.vmpp_v, 3)} V
                </text>
                <text x={12} y={36} className="tip">
                  {show(m.pmax_mw_cm2)} mW/cm²
                </text>
              </g>
            )}
          </g>
        )}
        {selected && (
          <g pointerEvents="none">
            <path
              d={"M" + x(selected[0]) + " " + top + "V" + bottom}
              stroke={ink}
              strokeDasharray="4 3"
            />
            <circle
              cx={x(selected[0])}
              cy={y(selected[1])}
              r={5}
              fill={series[0].color}
              stroke="white"
              strokeWidth="2"
            />
            <g
              transform={
                "translate(" +
                Math.min(right - 184, x(selected[0]) + 6) +
                "," +
                (bottom - 40) +
                ")"
              }
            >
              <rect width={180} height={31} fill={ink} rx={5} />
              <text x={90} textAnchor="middle" y={20} className="tip">
                {fmt(selected[0])} · {fmt(selected[1])}
              </text>
            </g>
          </g>
        )}
      </svg>
    </>
  );
}
