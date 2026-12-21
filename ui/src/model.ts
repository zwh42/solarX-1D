import { invoke, isTauri } from "@tauri-apps/api/core";

export type Settings = { [key: string]: number | boolean | Settings | null };
export type Layer = {
  material?: Settings;
  auger_n_cm6_s?: number;
  auger_p_cm6_s?: number;
  id: string;
  thickness_nm: number;
  cells: number;
  gap_ev: number;
  affinity_ev: number;
  epsilon_r: number;
  nc_cm3: number;
  nv_cm3: number;
  mu_n_cm2_vs: number;
  mu_p_cm2_vs: number;
  doping_cm3: number;
  absorption_cm1: number[];
  index_n?: number[];
  parasitic?: boolean;
  srh: null | { tau_n_ns: number; tau_p_ns: number; offset_ev: number };
};
export type Device = {
  physics?: Settings;
  name: string;
  source: string;
  layers: Layer[];
  temperature_k: number;
  scan: { start_v: number; end_v: number; points: number };
  circuit: { series_ohm_cm2: number; shunt_ohm_cm2: number | null };
  spectrum: { power_w_m2: number; wavelength_nm: number }[];
};
export type Point = {
  time_s?: number;
  voltage_v: number;
  current_ma_cm2: number;
  junction_v: number;
  power_mw_cm2: number;
  diagnostics: {
    iterations: number;
    spread_a_m2: number;
    residual: number;
    equation: string;
    worst_cell: number;
  };
};
export type Run = {
  version: string;
  device: Device;
  digest: string;
  curve: Point[];
  incident_w_m2: number;
  generated_ma_cm2: number;
  metrics: Record<string, number | null>;
  profile: { index: number; cells: Record<string, number>[] };
};
export type Entry = { id: number; run: Run };
export type Probe = {
  eqe: number;
  iqe: number | null;
  wavelength_nm: number;
  probe_w_m2: number;
  optics: {
    reflectance: number;
    transmittance: number;
    active_absorption: number;
    parasitic_absorption: number;
  };
};
export function spectralCsv(probes: Probe[]) {
  return [
    "wavelength_nm,probe_w_m2,eqe,iqe,reflectance,transmittance,active_absorption,parasitic_absorption",
    ...probes.map((p) =>
      [
        p.wavelength_nm,
        p.probe_w_m2,
        p.eqe,
        p.iqe ?? "",
        p.optics.reflectance,
        p.optics.transmittance,
        p.optics.active_absorption,
        p.optics.parasitic_absorption,
      ].join(","),
    ),
  ].join("\n");
}

let active = "";
async function call(
  operation: string,
  input: string,
  index: number,
  job: string,
) {
  if (isTauri()) {
    if (operation === "cancel") return invoke("cancel");
    return JSON.parse(
      await invoke<string>("calculate", { input, index, operation }),
    );
  }
  const response = await fetch("/api", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ input, index, operation, job }),
  });
  const data = await response.json();
  if (!response.ok) throw Error(String(data));
  return data;
}
export async function compute<T>(
  action: "run" | "check" | "eqe",
  input: Device | string,
  index = 0,
): Promise<T> {
  active = Array.from(crypto.getRandomValues(new Uint32Array(4))).join("-");
  return await call(
    action,
    typeof input === "string" ? input : JSON.stringify(input),
    index,
    active,
  );
}
export const cancel = () => call("cancel", "", 0, active);
export function save(name: string, contents: string) {
  const url = URL.createObjectURL(
    new Blob([contents], { type: "application/octet-stream" }),
  );
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 5000);
}
export function csv(r: Run) {
  return [
    (r.device.physics?.transient ? "time_s," : "") +
      "voltage_v,current_ma_cm2,power_mw_cm2,junction_v,spread_a_m2",
    ...r.curve.map((p) =>
      [
        ...(p.time_s == null ? [] : [p.time_s]),
        p.voltage_v,
        p.current_ma_cm2,
        p.power_mw_cm2,
        p.junction_v,
        p.diagnostics.spread_a_m2,
      ].join(","),
    ),
  ].join("\n");
}
export function show(value: number | null | undefined, places = 2) {
  return value == null ? "—" : value.toFixed(places);
}

// Numeric rows only. Names and free-text provenance stay in the device JSON.
export function layers(r: Run) {
  return [
    "layer_from_left,thickness_um,gap_eV,affinity_eV,epsilon_r,Nc_cm-3,Nv_cm-3,mu_n_cm2_Vs,mu_p_cm2_Vs,Nd_net_cm-3,Na_net_cm-3,tau_n_s,tau_p_s,offset_intrinsic_eV,T_K",
    ...r.device.layers.map((l, i) =>
      [
        i + 1,
        l.thickness_nm / 1000,
        l.gap_ev,
        l.affinity_ev,
        l.epsilon_r,
        l.nc_cm3,
        l.nv_cm3,
        l.mu_n_cm2_vs,
        l.mu_p_cm2_vs,
        Math.max(l.doping_cm3, 0),
        Math.max(-l.doping_cm3, 0),
        l.srh ? l.srh.tau_n_ns / 1e9 : "",
        l.srh ? l.srh.tau_p_ns / 1e9 : "",
        l.srh?.offset_ev,
        r.device.temperature_k,
      ].join(","),
    ),
  ].join("\n");
}

// Static snapshot. User-provided strings are inserted through textContent only.
export function snapshot(entries: Entry[], cn: boolean, probes: Probe[]) {
  const doc = document.implementation.createHTMLDocument("SolarX-1D");
  doc.documentElement.lang = cn ? "zh-CN" : "en";
  const encoding = doc.createElement("meta");
  encoding.setAttribute("charset", "utf-8");
  doc.head.prepend(encoding);
  const csp = doc.createElement("meta");
  csp.httpEquiv = "Content-Security-Policy";
  csp.content = "default-src 'none'; style-src 'unsafe-inline'";
  doc.head.append(csp);
  function add(tag: string, text: string) {
    const el = doc.createElement(tag);
    el.textContent = text;
    doc.body.append(el);
    return el;
  }
  add(
    "style",
    "body{max-width:960px;margin:3em auto;padding:0 4%;font:16px system-ui;color:#15243a;overflow-wrap:anywhere}svg{display:block;width:100%;margin:20px 0}text{font-size:13px;fill:#33466d}.tip{fill:white}.legend span{margin-right:18px}.legend i{display:inline-block;width:20px;height:3px;margin:4px}pre{white-space:pre-wrap}summary{cursor:pointer}",
  );
  add("h1", "SolarX-1D · " + entries[0].run.device.name);
  add("p", cn ? "器件模拟 · 研究预览" : "Device simulation · Research preview");
  for (const el of document.querySelectorAll(".legend,.plot"))
    doc.body.append(el.cloneNode(true));
  for (const { id, run } of entries) {
    add("h2", "#" + String(id).padStart(2, "0") + " · " + run.device.name);
    add("p", run.device.source);
    const m = run.metrics;
    add(
      "p",
      run.device.physics?.transient
        ? (cn ? "瞬态扫描" : "Time scan") +
            " · " +
            run.curve.at(-1)?.time_s +
            " s"
        : "Jsc " +
            show(m.jsc_ma_cm2, 4) +
            " mA/cm² · Voc " +
            show(m.voc_v, 5) +
            " V · FF " +
            show(m.ff_pct, 3) +
            " % · PCE " +
            show(m.pce_pct, 3) +
            " %",
    );
    add(
      "p",
      run.version +
        " · " +
        run.digest +
        " · Vj " +
        show(run.curve[run.profile.index].junction_v, 5) +
        " V",
    );
    const detail = add("details", "");
    detail.append(
      add("summary", cn ? "输入与曲线" : "Input and curve"),
      add("pre", JSON.stringify(run.device, null, 2) + "\n" + csv(run)),
    );
  }
  if (probes.length) add("pre", JSON.stringify(probes, null, 2));
  return "<!doctype html>" + doc.documentElement.outerHTML;
}
