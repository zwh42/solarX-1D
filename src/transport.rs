//! Control volumes in SI. State on a site is (qφ/kT, electron activity log,
//! hole activity log). Quasi-Fermi differences stay resolvable at flat bands.
use crate::{
    Capture, Device, EPS0, HC, KB, Layer, Material, Q,
    models::{log_fermi, narrowing},
};
pub(crate) type State = [f64; 3];

#[derive(Clone)]
pub(crate) struct Site {
    pub width: f64,
    pub x: f64,
    pub eps: f64,
    pub doping: f64,
    pub generation: f64,
    pub neutral: f64,
    pub log_n0: f64,
    pub log_p0: f64,
    pub ni2: f64,
    pub layer: usize,
    pub gap: f64,
    pub ion: f64,
    pub initial_ion: f64,
    pub material: Material,
    pub fd: bool,
    dos: [f64; 2],
    contact: Option<crate::Contact>,
    charges: Vec<(f64, Capture)>,
    mu: [f64; 2],
    traps: Vec<Trap>,
    rates: [f64; 3],
}

#[derive(Clone)]
struct Trap {
    tn: f64,
    tp: f64,
    n1: f64,
    p1: f64,
}

pub(crate) struct Grid {
    pub vt: f64,
    pub sites: Vec<Site>,
    pub incident: f64,
    pub optical: Vec<crate::Budget>,
    pub generated: f64,
    pub history: Option<crate::dynamics::History>,
}

fn neutral_n(l: &Layer, vt: f64) -> (f64, f64) {
    let ni2 = l.nc_cm3 * l.nv_cm3 * 1e12 * (-(l.gap_ev - narrowing(l)) / vt).exp();
    let doping = l.doping_cm3 * 1e6;
    let majority = doping.abs() / 2. + (doping / 2.).hypot(ni2.sqrt());
    (
        if doping >= 0. {
            majority
        } else {
            ni2 / majority
        },
        ni2,
    )
}

impl Grid {
    pub fn new(d: &Device) -> Result<Self, String> {
        d.validate()?;
        let widths: Vec<Vec<f64>> = d
            .layers
            .iter()
            .map(|l| vec![l.thickness_nm * 1e-9 / l.cells as f64; l.cells])
            .collect();
        Self::make(d, &widths)
    }

    pub fn refine(
        &self,
        d: &Device,
        state: &[State],
        threshold: f64,
    ) -> Result<Option<Self>, String> {
        let mut widths = vec![vec![]; d.layers.len()];
        let mut count = 0;
        for i in 1..self.sites.len() - 1 {
            let s = &self.sites[i];
            let split = [i - 1, i + 1].iter().any(|&j| {
                s.layer != self.sites[j].layer || (state[j][0] - state[i][0]).abs() > threshold
            });
            if split {
                widths[s.layer].extend([s.width / 2.; 2]);
                count += 2;
            } else {
                widths[s.layer].push(s.width);
                count += 1;
            }
        }
        if count + 2 == self.sites.len() {
            return Ok(None);
        }
        if count > 16384 || count * d.spectrum.len() > 8_000_000 {
            return Err("adaptive mesh exceeds cell or optical limit".into());
        }
        Self::make(d, &widths).map(Some)
    }

    fn make(d: &Device, widths: &[Vec<f64>]) -> Result<Self, String> {
        let cfg = d.physics.unwrap_or_default();
        let vt = KB * d.temperature_k / Q;
        let first = &d.layers[0];
        let log_left = neutral_n(first, vt).0.ln();
        let mut sites = vec![];
        let mut x = 0.;
        let mut generated = 0.;
        let mut photons: Vec<f64> = d
            .spectrum
            .iter()
            .map(|b| b.power_w_m2 * b.wavelength_nm * 1e-9 / HC)
            .collect();
        let (coherent, optical) = if let Some(media) = cfg.coherent {
            photons.clear();
            crate::optical::stack(d, media, widths)?
        } else {
            (
                vec![],
                (0..d.spectrum.len())
                    .map(|j| crate::optical::incoherent(d, j))
                    .collect::<Result<_, _>>()?,
            )
        };
        let mut back = vec![0.; photons.len()];
        if let Some(o) = cfg.optics {
            for (j, flux) in photons.iter_mut().enumerate() {
                let optical_depth: f64 = d
                    .layers
                    .iter()
                    .map(|l| l.thickness_nm * 1e-7 * l.absorption_cm1[j])
                    .sum();
                let t = (-optical_depth).exp();
                *flux *= if o.front == 1. {
                    0.
                } else {
                    (1. - o.front) / (1. - o.front * o.rear * t * t)
                };
                back[j] = *flux * t * o.rear;
            }
        }
        for (layer, l) in d.layers.iter().enumerate() {
            let mut m = l.material.unwrap_or_default();
            if let (Some(t), Some(base)) = (m.right_tunnel, m.right_emission) {
                m.right_emission = Some(t.augment(base));
            }
            let gap = l.gap_ev - narrowing(l);
            let (n, ni2) = neutral_n(l, vt);
            let log_n0 = log_left
                + (l.nc_cm3 / first.nc_cm3).ln()
                + (l.affinity_ev - first.affinity_ev + (narrowing(l) - narrowing(first)) * 0.5)
                    / vt;
            let mut neutral = n.ln() - log_n0;
            let log_p0 = ni2.ln() - log_n0;
            let dos = [(l.nc_cm3 * 1e6).ln(), (l.nv_cm3 * 1e6).ln()];
            if cfg.fermi_dirac {
                let mut lo = log_p0 - dos[1] - 80.;
                let mut hi = dos[0] - log_n0 + 80.;
                for _ in 0..80 {
                    let mid = (lo + hi) * 0.5;
                    let ne = (dos[0] + log_fermi(log_n0 + mid - dos[0]).0).exp();
                    let nh = (dos[1] + log_fermi(log_p0 - mid - dos[1]).0).exp();
                    if ne - nh > l.doping_cm3 * 1e6 {
                        hi = mid
                    } else {
                        lo = mid
                    }
                }
                neutral = (lo + hi) * 0.5;
                if (log_n0 + neutral - dos[0]).max(log_p0 - neutral - dos[1]) >= 80. - 1e-10 {
                    return Err("FD neutrality out of range".into());
                }
            }
            if !neutral.is_finite() || !log_p0.is_finite() {
                return Err(format!("{}: carrier statistics out of range", l.id));
            }
            let trap = |tn, tp, e: f64| Trap {
                tn,
                tp,
                n1: ni2.sqrt() * (e / vt).exp(),
                p1: ni2.sqrt() * (-e / vt).exp(),
            };
            for (i, &h) in widths[layer].iter().enumerate() {
                let last = i + 1 == widths[layer].len();
                let mut traps = Vec::new();
                if let Some(t) = &l.srh {
                    traps.push(trap(t.tau_n_ns * 1e-9, t.tau_p_ns * 1e-9, t.offset_ev));
                }
                if let Some(t) = l.right_sink.as_ref().filter(|_| last) {
                    traps.push(trap(
                        h * 100. / t.electron_cm_s,
                        h * 100. / t.hole_cm_s,
                        t.offset_ev,
                    ));
                }
                let mut charges = Vec::new();
                for (nt, c) in [
                    m.defect.map(|t| (t.density_cm3 * 1e6, t.capture)),
                    m.right_defect
                        .filter(|_| last)
                        .map(|t| (t.density_cm2 * 1e4 / h, t.capture)),
                ]
                .into_iter()
                .flatten()
                {
                    charges.push((nt, c));
                    traps.push(trap(
                        1e6 / (nt * c.electron_cm3_s),
                        1e6 / (nt * c.hole_cm3_s),
                        c.offset_ev,
                    ));
                }
                let mut g = l.generation_cm3_s * 1e6;
                for (flux, &alpha) in photons.iter_mut().zip(&l.absorption_cm1) {
                    let absorbed = -*flux * (-alpha * 100. * h).exp_m1();
                    if !l.parasitic {
                        g += absorbed / h;
                    }
                    *flux -= absorbed;
                }
                if !coherent.is_empty() {
                    g += coherent[sites.len().saturating_sub(1)];
                }
                generated += Q * g * h;
                let site = Site {
                    width: h,
                    layer,
                    gap,
                    dos,
                    fd: cfg.fermi_dirac,
                    contact: None,
                    charges,
                    material: Material {
                        right_emission: m.right_emission.filter(|_| last),
                        ..m
                    },
                    ion: m.ions.map_or(0., |t| t.density_cm3 * 1e6),
                    initial_ion: m.ions.map_or(0., |t| t.density_cm3 * 1e6),
                    x: x + h / 2.,
                    eps: l.epsilon_r * EPS0,
                    doping: l.doping_cm3 * 1e6,
                    generation: g,
                    neutral,
                    log_n0,
                    log_p0,
                    ni2,
                    mu: [l.mu_n_cm2_vs * 1e-4, l.mu_p_cm2_vs * 1e-4],
                    traps,
                    rates: [
                        l.radiative_cm3_s * 1e-6,
                        l.auger_n_cm6_s * 1e-12,
                        l.auger_p_cm6_s * 1e-12,
                    ],
                };
                if sites.is_empty() {
                    sites.push(Site {
                        width: 0.,
                        x: 0.,
                        ..site.clone()
                    });
                }
                sites.push(site);
                x += h;
            }
        }
        sites.push(Site {
            width: 0.,
            x,
            ..sites.last().unwrap().clone()
        });
        if cfg.optics.is_some() {
            generated = 0.;
            for s in sites.iter_mut().rev().skip(1).filter(|s| s.width > 0.) {
                for (flux, &a) in back.iter_mut().zip(&d.layers[s.layer].absorption_cm1) {
                    let absorbed = -*flux * (-a * 100. * s.width).exp_m1();
                    if !d.layers[s.layer].parasitic {
                        s.generation += absorbed / s.width;
                    }
                    *flux -= absorbed;
                }
                generated += Q * s.generation * s.width;
            }
        }
        for (i, contact) in [(0, cfg.front), (sites.len() - 1, cfg.rear)] {
            let s = &mut sites[i];
            s.contact = contact;
            if let Some(e) = contact.and_then(|v| v.barrier_ev) {
                s.neutral = s.dos[0] - s.log_n0 - e / vt;
            }
            s.material.right_emission = None;
        }
        Ok(Self {
            sites,
            history: None,
            optical,
            vt,
            incident: d.spectrum.iter().map(|b| b.power_w_m2).sum(),
            generated,
        })
    }
}

impl Site {
    pub fn densities(&self, [psi, u, v]: State) -> (f64, f64) {
        let logs = [self.log_n0 + psi + u, self.log_p0 - psi + v];
        if !self.fd {
            return (logs[0].exp(), logs[1].exp());
        }
        let n = |i: usize| (self.dos[i] + log_fermi(logs[i] - self.dos[i]).0).exp();
        (n(0), n(1))
    }

    pub fn slopes(&self, z: State) -> [f64; 2] {
        if !self.fd {
            return [1., 1.];
        }
        [
            log_fermi(self.log_n0 + z[0] + z[1] - self.dos[0]).1,
            log_fermi(self.log_p0 - z[0] + z[2] - self.dos[1]).1,
        ]
    }

    pub fn charge(&self, n: f64, p: f64, vt: f64) -> (f64, State) {
        let mut charge = self
            .material
            .ions
            .map_or(0., |t| t.sign as f64 * (self.ion - self.initial_ion));
        let (mut dn, mut dp) = (0., 0.);
        for &(nt, c) in &self.charges {
            let (cn, cp) = (c.electron_cm3_s, c.hole_cm3_s);
            let n1 = self.ni2.sqrt() * (c.offset_ev / vt).exp();
            let p1 = self.ni2 / n1;
            let denom = cn * (n + n1) + cp * (p + p1);
            let f = (cn * n + cp * p1) / denom;
            charge += nt * (if c.donor { 1. } else { 0. } - f);
            dn -= nt * cn * n * (1. - f) / denom;
            dp += nt * cp * p * f / denom;
        }
        (charge, [dn - dp, dn, dp])
    }

    // Local log-resistance correction and derivative in ψ, u, v.
    fn correction(&self, z: State, k: usize) -> (f64, State) {
        let (mut c, mut a, mut b) = (0., 0., 0.);
        if self.fd {
            let eta = if k == 0 {
                self.log_n0 + z[0] + z[1]
            } else {
                self.log_p0 - z[0] + z[2]
            } - self.dos[k];
            let (val, slope) = log_fermi(eta);
            c = eta - val;
            if k == 0 {
                a = 1. - slope
            } else {
                b = 1. - slope
            }
        }
        if let Some(m) = self.material.mobility {
            let (n, p) = self.densities(z);
            let h = (2. * (n / (n + p)) * p * 1e-6 / m.injection_cm3).powf(m.delta);
            let denom = 1. + (self.doping.abs() * 1e-6 / m.dopant_cm3).powf(m.gamma) + h;
            let floor = [m.min_n_cm2_vs, m.min_p_cm2_vs][k] * 1e-4;
            let mu = floor + (self.mu[k] - floor) / denom;
            c += (self.mu[k] / mu).ln();
            let factor = (mu - floor) / mu * m.delta * h / denom;
            let [sn, sp] = self.slopes(z);
            a += factor * (p / (n + p)) * sn;
            b += factor * (n / (n + p)) * sp;
        }
        (c, [a - b, a, b])
    }

    /// Recombination rate and derivatives in local state variables.
    pub fn recombination(&self, s: State, n: f64, p: f64) -> (f64, State) {
        let [b, cn, cp] = self.rates;
        let mut k = b + cn * n + cp * p;
        let (mut kn, mut kp) = (cn * n, cp * p);
        if let Some(t) = self.material.auger {
            let scale = t.injection_cm3 * 1e6;
            let den = 1. + (n + p) / scale + self.doping.abs() * 1e-6 / t.dopant_cm3;
            let extra = t.amplitude / den;
            let term = (cn * n + cp * p) * extra;
            k += term;
            kn += cn * n * extra - term * (n / scale) / den;
            kp += cp * p * extra - term * (p / scale) / den;
        }
        for trap in &self.traps {
            let r = 1. / (trap.tp * (n + trap.n1) + trap.tn * (p + trap.p1));
            k += r;
            kn -= trap.tp * n * r * r;
            kp -= trap.tn * p * r * r;
        }
        let z = s[1] + s[2];
        if self.fd {
            let [sn, sp] = self.slopes(s);
            let excess = -n * p * (-z).exp_m1();
            let a = (kn + k) * sn * excess;
            let b = (kp + k) * sp * excess;
            let common = k * n * p * (-z).exp();
            return (k * excess, [a - b, a + common, b + common]);
        }
        let excess = if z.abs() < 0.1 {
            self.ni2 * z.exp_m1()
        } else {
            n * p - self.ni2
        };
        let a = kn * excess;
        let b = kp * excess;
        let common = k * n * p;
        (k * excess, [a - b, a + common, b + common])
    }
}

/// Returns log(integral exp(z*t) dt from 0 to 1) and its log derivative.
/// Series at zero and exponential factoring avoid cancellation and overflow.
fn log_mean(z: f64) -> (f64, f64) {
    if z.abs() < 1e-3 {
        (
            z / 2. + z * z / 24. - z.powi(4) / 2880.,
            0.5 + z / 12. - z.powi(3) / 720.,
        )
    } else if z > 40. {
        (z - z.ln(), 1. - 1. / z)
    } else {
        ((z.exp_m1() / z).ln(), -1. / (-z).exp_m1() - 1. / z)
    }
}

pub(crate) struct Face {
    pub flux: State,
    pub left: [State; 3],
    pub right: [State; 3],
}

/// Exact half-cell resistances for a linear potential and abrupt
/// material jumps. The contact has zero width and no series resistance.
pub(crate) fn face(a: &Site, b: &Site, x: State, y: State, vt: f64, tail_drop: State) -> Face {
    let ra = a.width / (2. * a.eps);
    let rb = b.width / (2. * b.eps);
    let frac = ra / (ra + rb);
    let cap = vt / (ra + rb);
    let delta = y[0] - x[0];
    let mut f = Face {
        flux: [-cap * delta, 0., 0.],
        left: [[0.; 3]; 3],
        right: [[0.; 3]; 3],
    };
    f.left[0][0] = cap;
    f.right[0][0] = -cap;
    for (i, sign) in [(1, 1.), (2, -1.)] {
        let half = |s: &Site, psi: f64, change: f64| {
            if s.width == 0. {
                return (f64::NEG_INFINITY, 0.);
            }
            let (lm, w) = log_mean(-sign * change);
            let log_density = if i == 1 { s.log_n0 } else { s.log_p0 };
            (
                (s.width / (2. * s.mu[i - 1])).ln() - log_density - sign * psi + lm,
                w,
            )
        };
        let (ha, wa) = half(a, x[0], frac * delta);
        let (hb, wb) = half(b, y[0], -(1. - frac) * delta);
        let (ca, da) = a.correction(x, i - 1);
        let (cb, db) = b.correction(y, i - 1);
        let (ha, hb) = (ha + ca, hb + cb);
        let mut hc = f64::NEG_INFINITY;
        let mut surface = 0.;
        let reference = |s: &Site| if i == 1 { s.log_n0 } else { s.log_p0 };
        if let Some(c) = a.contact.or(b.contact) {
            let speed = if i == 1 { c.electron_cm_s } else { c.hole_cm_s };
            let (s, z) = if a.width == 0. { (a, x) } else { (b, y) };
            hc = (vt * 100. / speed).ln() - reference(s) - sign * z[0];
            surface = if a.width == 0. { 1. } else { 0. };
        } else if let Some(t) = a.material.right_emission {
            let speed = if i == 1 { t.electron_cm_s } else { t.hole_cm_s };
            let band = |s: &Site| reference(s) - s.dos[i - 1];
            let limiting = if band(a) <= band(b) { a } else { b };
            hc = (vt * 100. / speed).ln() - reference(limiting) - sign * (x[0] + frac * delta);
            surface = 1. - frac;
        }
        let max = ha.max(hb).max(hc);
        let (pa, pb) = ((ha - max).exp(), (hb - max).exp());
        let pc = (hc - max).exp();
        let sum = pa + pb + pc;
        let log_h = max + sum.ln();
        let weight = (pa * (1. - wa * frac) + pb * wb * (1. - frac) + pc * surface) / sum;
        let pref = sign * Q * vt;
        let left = pref * (x[i] - log_h).exp();
        let right = pref * (y[i] - log_h).exp();
        // The state values can coincide at f64 precision even under finite current.
        let drop = (y[i] - x[i]) + tail_drop[i];
        let j = if drop > 0. {
            -right * (-drop).exp_m1()
        } else {
            left * drop.exp_m1()
        };
        f.flux[i] = j;
        f.left[i][i] = -left;
        f.right[i][i] = right;
        f.left[i][0] = sign * j * weight;
        f.right[i][0] = sign * j * (1. - weight);
        if a.fd || a.material.mobility.is_some() || b.material.mobility.is_some() {
            for k in 0..3 {
                f.left[i][k] -= j * pa / sum * da[k];
                f.right[i][k] -= j * pb / sum * db[k];
            }
        }
    }
    f
}

#[cfg(test)]
mod extensions {
    use super::*;
    use crate::{Contact, Enhancement, Mobility, Physics, Transfer};
    fn device() -> Device {
        Device::parse(include_str!("../examples/junction.yaml")).unwrap()
    }
    #[test]
    fn schottky_and_emission() {
        let mut d = device();
        let contact = Contact {
            electron_cm_s: 1e5,
            hole_cm_s: 1e3,
            barrier_ev: Some(0.23),
        };
        d.physics = Some(Physics {
            front: Some(contact),
            ..Default::default()
        });
        d.layers[0].material = Some(Material {
            right_emission: Some(Transfer {
                electron_cm_s: 1e4,
                hole_cm_s: 1e5,
            }),
            ..Default::default()
        });
        d.layers[1].affinity_ev -= 0.02;
        d.layers[1].nc_cm3 *= 100.;
        let g = Grid::new(&d).unwrap();
        let s = &g.sites[0];
        assert!(((s.dos[0] - s.log_n0 - s.neutral) * g.vt - 0.23).abs() < 1e-10);
        let mut z = g.initial();
        let r = g.solve(&mut z, 0., 0., &d.solver).unwrap();
        assert!(r.flux.iter().all(|j| j[1].abs().max(j[2].abs()) < 1e-7));
        let (a, b) = (&g.sites[64], &g.sites[65]);
        assert!(a.log_n0 < b.log_n0);
        let h = a.width / (2. * a.mu[0] * a.log_n0.exp())
            + b.width / (2. * b.mu[0] * b.log_n0.exp())
            + g.vt / (100. * b.log_n0.exp());
        let j = face(a, b, [0.; 3], [0., 0.1, 0.], g.vt, [0.; 3]).flux[1];
        assert!((j / (Q * g.vt * 0.1f64.exp_m1() / h) - 1.).abs() < 1e-9);
    }

    #[test]
    fn fermi_and_injection() {
        assert!((log_fermi(0.).0.exp() - 0.765147024625408).abs() < 1e-6);
        assert!((log_fermi(-25.).0 + 25.).exp_m1().abs() < 1e-9);
        assert!(log_fermi(81.).0.is_nan());
        let mut d = device();
        d.layers[0].material = Some(Material {
            mobility: Some(Mobility {
                min_n_cm2_vs: 5.,
                min_p_cm2_vs: 2.,
                dopant_cm3: 1e16,
                injection_cm3: 1e15,
                gamma: 1.,
                delta: 1.,
            }),
            auger: Some(Enhancement {
                amplitude: 3.,
                injection_cm3: 1e15,
                dopant_cm3: 1e16,
            }),
            ..Default::default()
        });
        d.layers[0].srh = None;
        d.layers[0].auger_n_cm6_s = 1e-31;
        let mut s = Grid::new(&d).unwrap().sites[1].clone();
        assert!(s.correction([0., 0., 36.], 0).0 > s.correction([0.; 3], 0).0);
        let ratio = |s: &Site, n: f64| {
            s.recombination([0., 1., 1.], n, n).0 / ((n * n - s.ni2) * s.rates[1] * n)
        };
        let low = ratio(&s, 1e21);
        assert!(ratio(&s, 1e22) < low);
        s.doping *= 10.;
        assert!(ratio(&s, 1e21) < low);
    }
}
