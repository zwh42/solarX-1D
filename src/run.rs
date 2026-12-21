//! Voltage continuation, terminal transformation and reporting.
use crate::{
    Device, Diagnostics, Q,
    transport::{Grid, State},
};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Run {
    pub version: &'static str,
    pub digest: String,
    pub device: Device,
    pub incident_w_m2: f64,
    pub generated_ma_cm2: f64,
    pub optical: Vec<crate::Budget>,
    pub curve: Vec<Point>,
    pub metrics: Metrics,
    pub profile: Profile,
}

#[derive(Debug, Serialize)]
pub struct Point {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_s: Option<f64>,
    pub voltage_v: f64,
    pub junction_v: f64,
    pub current_ma_cm2: f64,
    pub power_mw_cm2: f64,
    pub diagnostics: Diagnostics,
    pub continuation_steps: usize,
}
#[derive(Debug, Default, Serialize, Clone)]
pub struct Metrics {
    pub jsc_ma_cm2: Option<f64>,
    pub voc_v: Option<f64>,
    pub vmpp_v: Option<f64>,
    pub pmax_mw_cm2: Option<f64>,
    pub ff_pct: Option<f64>,
    pub pce_pct: Option<f64>,
}

#[derive(Debug, Default, Serialize)]
pub struct Profile {
    pub index: usize,
    pub cells: Vec<Cell>,
    pub faces: Vec<Flux>,
}

#[derive(Debug, Serialize)]
pub struct Cell {
    pub layer_index: usize,
    pub ion_cm3: f64,
    pub additional_charge_number_cm3: f64,
    pub x_nm: f64,
    pub width_nm: f64,
    pub potential_v: f64,
    pub ec_ev: f64,
    pub ev_ev: f64,
    pub efn_ev: f64,
    pub efp_ev: f64,
    pub n_cm3: f64,
    pub p_cm3: f64,
    pub generation_cm3_s: f64,
    pub recombination_cm3_s: f64,
}

#[derive(Debug, Serialize)]
pub struct Flux {
    pub x_nm: f64,
    pub ionic_a_m2: f64,
    pub displacement_a_m2: f64,
    pub displacement_c_m2: f64,
    pub jn_a_m2: f64,
    pub jp_a_m2: f64,
    pub electron_log_drop_low: f64,
    pub hole_log_drop_low: f64,
}

impl Grid {
    fn profile(
        &self,
        d: &Device,
        index: usize,
        z: &[State],
        flux: &[State],
        tails: &[State],
    ) -> Profile {
        let mut out = Profile {
            index,
            ..Profile::default()
        };
        for (i, f) in flux.iter().enumerate() {
            let s = &self.sites[i];
            let (ionic_a_m2, displacement_a_m2) = self.currents(i, *f);
            out.faces.push(Flux {
                ionic_a_m2,
                displacement_a_m2,
                x_nm: (s.x + s.width / 2.) * 1e9,
                displacement_c_m2: f[0],
                jn_a_m2: f[1],
                jp_a_m2: f[2],
                electron_log_drop_low: tails[i + 1][1] - tails[i][1],
                hole_log_drop_low: tails[i + 1][2] - tails[i][2],
            });
        }
        for (i, s) in self
            .sites
            .iter()
            .enumerate()
            .take(self.sites.len() - 1)
            .skip(1)
        {
            let l = &d.layers[s.layer];
            let (n, p) = s.densities(z[i]);
            let (r, _) = s.recombination(z[i], n, p);
            let ec = self.vt * ((l.nc_cm3 * 1e6).ln() - s.log_n0 - z[i][0]);
            out.cells.push(Cell {
                layer_index: s.layer,
                ion_cm3: s.ion * 1e-6,
                additional_charge_number_cm3: s.charge(n, p, self.vt).0 * 1e-6,
                x_nm: s.x * 1e9,
                width_nm: s.width * 1e9,
                potential_v: z[i][0] * self.vt,
                ec_ev: ec,
                ev_ev: ec - s.gap,
                efn_ev: z[i][1] * self.vt,
                efp_ev: -z[i][2] * self.vt,
                n_cm3: n * 1e-6,
                p_cm3: p * 1e-6,
                generation_cm3_s: s.generation * 1e-6,
                recombination_cm3_s: r * 1e-6,
            });
        }
        out
    }
}

fn metrics(curve: &[Point], power: f64) -> Metrics {
    let mut pts: Vec<_> = curve
        .iter()
        .map(|p| (p.voltage_v, p.current_ma_cm2))
        .collect();
    if pts[0].0 > pts.last().unwrap().0 {
        pts.reverse();
    }
    let mut out = Metrics::default();
    if pts.windows(2).any(|w| w[1].0 <= w[0].0) {
        return out;
    }
    let Some(&(mut x, mut y)) = pts.iter().rev().find(|p| p.0 <= 0.) else {
        return out;
    };
    if x < 0. {
        let Some(&(u, v)) = pts.iter().find(|p| p.0 > 0.) else {
            return out;
        };
        y += (v - y) * (-x) / (u - x);
        x = 0.;
    }
    out.jsc_ma_cm2 = Some(y);
    if y <= 0. {
        return out;
    }
    let mut best = (0., 0.);
    for (u, v) in pts.into_iter().filter(|p| p.0 > 0.) {
        if out.voc_v.is_some() {
            if v > 0. {
                return Metrics {
                    jsc_ma_cm2: out.jsc_ma_cm2,
                    ..Metrics::default()
                };
            }
            continue;
        }
        let m = (v - y) / (u - x);
        if v <= 0. {
            out.voc_v = Some(x - y / m);
        }
        let trial = if m < 0. {
            ((x - y / m) * 0.5).clamp(x, u)
        } else {
            u
        };
        let p = trial * (y + m * (trial - x));
        if p > best.1 {
            best = (trial, p)
        }
        x = u;
        y = v;
    }
    if let Some(voc) = out.voc_v {
        out.vmpp_v = Some(best.0);
        out.pmax_mw_cm2 = Some(best.1);
        out.ff_pct = Some(100. * best.1 / (voc * out.jsc_ma_cm2.unwrap()));
        if power > 0. {
            out.pce_pct = Some(1000. * best.1 / power);
        }
    }
    out
}

pub fn simulate(d: &Device, profile_index: usize) -> Result<Run, String> {
    run_with_progress(d, profile_index, |_, _| true)
}

/// Progress callback may cancel by returning false. Failed operating points
/// never enter statistics. Continuation points are not added to the output grid.
pub fn run_with_progress(
    d: &Device,
    profile_index: usize,
    mut progress: impl FnMut(usize, usize) -> bool,
) -> Result<Run, String> {
    let mut grid = Grid::new(d)?;
    let cfg = d.physics.unwrap_or_default();
    let count = d.point_count();
    let scan = &d.scan;
    if profile_index >= count {
        return Err("profile index outside scan".into());
    }
    let mut state = grid.initial();
    grid.solve(&mut state, 0., 0., &d.solver)
        .map_err(|e| format!("equilibrium: {e}"))?;
    if let Some(mesh) = cfg.adaptive {
        for _ in 0..mesh.passes {
            if !progress(0, count) {
                return Err("cancelled".into());
            }
            let Some(next) = grid.refine(d, &state, mesh.threshold_kt)? else {
                break;
            };
            grid = next;
            state = grid.initial();
            grid.solve(&mut state, 0., 0., &d.solver)
                .map_err(|e| format!("mesh equilibrium: {e}"))?;
        }
    }
    if grid.generated > 0. {
        grid.solve(&mut state, 0., 1., &d.solver)
            .map_err(|e| format!("illumination: {e}"))?;
    }
    let mut curve = Vec::with_capacity(count);
    let mut prior = Vec::new();
    let mut profile = Profile::default();
    let mut previous = 0.;
    for i in 0..count {
        let ramp = if i < scan.points { i } else { count - i - 1 };
        let dynamic = cfg.transient.filter(|_| i > 0);
        if let Some(t) = dynamic {
            grid.advance(&state, &prior, t.dt_s)?;
        }
        let target = scan.start_v
            + (scan.end_v - scan.start_v) * ramp as f64 / (scan.points - 1).max(1) as f64;
        let mut steps = 0;
        let mut max_step = if dynamic.is_some() {
            f64::INFINITY
        } else {
            2. * grid.vt
        };
        let crate::solver::Solved {
            diagnostics: diag,
            flux: faces,
            tails,
        } = loop {
            if !progress(i, count) {
                return Err("cancelled".into());
            }
            let delta = target - previous;
            let next = if delta.abs() <= max_step {
                target
            } else {
                previous + delta.signum() * max_step
            };
            let mut trial = state.clone();
            steps += 1;
            match grid.solve(&mut trial, next, 1., &d.solver) {
                Ok(point) => {
                    state = trial;
                    previous = next;
                    if next == target {
                        break point;
                    }
                    max_step = (max_step * 1.5).min(2. * grid.vt);
                }
                Err(_) if dynamic.is_none() && delta.abs().min(max_step) > 1e-5 => {
                    max_step = delta.abs().min(max_step) * 0.5;
                }
                Err(e) => return Err(format!("scan point {i}: {e}")),
            }
            if steps >= 4096 {
                return Err(format!("scan point {i}: continuation exhausted"));
            }
        };
        let shunt = d.circuit.shunt_ohm_cm2.map_or(0., |r| target * 1e4 / r);
        let (ion, displacement) = grid.currents(0, faces[0]);
        let current = faces[0][1] + faces[0][2] + ion + displacement - shunt;
        let voltage = target - d.circuit.series_ohm_cm2 * 1e-4 * current;
        curve.push(Point {
            time_s: cfg.transient.map(|t| i as f64 * t.dt_s),
            junction_v: target,
            voltage_v: voltage,
            current_ma_cm2: current / 10.,
            power_mw_cm2: voltage * current / 10.,
            diagnostics: diag,
            continuation_steps: steps,
        });
        if profile_index == i {
            profile = grid.profile(d, i, &state, &faces, &tails);
        }
        if cfg.transient.is_some() {
            prior = faces;
        }
    }
    // Directly specified G(x) does not establish an incident power.
    let incident = if d.layers.iter().any(|l| l.generation_cm3_s > 0.) {
        0.
    } else {
        grid.incident
    };
    Ok(Run {
        version: env!("CARGO_PKG_VERSION"),
        digest: d.digest()?,
        device: d.clone(),
        generated_ma_cm2: grid.generated / 10.,
        optical: grid.optical,
        incident_w_m2: grid.incident,
        metrics: if cfg.transient.is_some() {
            Metrics::default()
        } else {
            metrics(&curve, incident)
        },
        curve,
        profile,
    })
}

#[derive(Debug, Serialize)]
pub struct Response {
    pub wavelength_nm: f64,
    pub probe_w_m2: f64,
    pub eqe: f64,
    pub iqe: Option<f64>,
    pub optics: crate::Budget,
}

pub fn eqe(d: &Device, probe_w_m2: f64) -> Result<Vec<Response>, String> {
    d.validate()?;
    if d.physics.is_some_and(|p| p.transient.is_some()) {
        return Err("EQE requires steady state".into());
    }
    if !(probe_w_m2 > 0. && probe_w_m2.is_finite()) || d.spectrum.is_empty() {
        return Err("EQE requires positive probe irradiance and spectral bins".into());
    }
    let mut test = d.clone();
    if test.circuit.series_ohm_cm2 == 0. {
        test.scan = crate::Scan {
            start_v: 0.,
            end_v: 0.,
            points: 1,
        };
    }
    test.spectrum.truncate(1);
    test.spectrum[0].power_w_m2 = 0.;
    for l in &mut test.layers {
        l.generation_cm3_s = 0.;
        l.absorption_cm1.truncate(1);
        if let Some(n) = &mut l.index_n {
            n.truncate(1);
        }
    }
    let short = |device: &Device| {
        let run = simulate(device, 0)?;
        run.metrics
            .jsc_ma_cm2
            .map(|j| (j, run.optical.into_iter().next().unwrap()))
            .ok_or_else(|| "EQE: missing terminal short-circuit bracket".to_owned())
    };
    let dark = short(&test)?.0;
    let mut out = Vec::new();
    for (i, b) in d.spectrum.iter().enumerate() {
        let wavelength_nm = b.wavelength_nm;
        test.spectrum[0] = crate::Bin {
            wavelength_nm,
            power_w_m2: probe_w_m2,
        };
        for (target, source) in test.layers.iter_mut().zip(&d.layers) {
            target.absorption_cm1[0] = source.absorption_cm1[i];
            if let (Some(a), Some(b)) = (&mut target.index_n, &source.index_n) {
                a[0] = b[i];
            }
        }
        let (light, optics) =
            short(&test).map_err(|e| format!("EQE at {wavelength_nm} nm: {e}"))?;
        let current = light - dark;
        let eqe = current * 10. * crate::HC / (Q * probe_w_m2 * wavelength_nm * 1e-9);
        out.push(Response {
            wavelength_nm,
            probe_w_m2,
            eqe,
            iqe: (optics.active_absorption > 1e-12).then(|| eqe / optics.active_absorption),
            optics,
        });
    }
    Ok(out)
}
