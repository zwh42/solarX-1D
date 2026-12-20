//! Passive normal incidence, OPT-001. Fields use exp(-i omega t).
use crate::{Device, HC};
use serde::Serialize;
use std::f64::consts::TAU;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Serialize, Clone)]
pub struct Budget {
    pub wavelength_nm: f64,
    pub reflectance: f64,
    pub transmittance: f64,
    pub active_absorption: f64,
    pub parasitic_absorption: f64,
    pub layer_absorption: Vec<f64>,
}

#[derive(Copy, Clone, Default)]
struct C(f64, f64);
impl C {
    fn norm(self) -> f64 {
        self.0 * self.0 + self.1 * self.1
    }
    fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1
    }
}
impl Add for C {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for C {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul for C {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self(self.0 * b.0 - self.1 * b.1, self.0 * b.1 + self.1 * b.0)
    }
}
impl Div for C {
    type Output = Self;
    fn div(self, b: Self) -> Self {
        let n = b.norm();
        Self(self.dot(b) / n, (self.1 * b.0 - self.0 * b.1) / n)
    }
}
const ONE: C = C(1., 0.);

fn phase(n: C, x: f64) -> C {
    let (s, c) = (n.0 * x).sin_cos();
    let decay = (-n.1 * x).exp();
    C(decay * c, decay * s)
}

// Analytically integrate the standing wave over each control volume.
fn coherent(
    d: &Device,
    j: usize,
    media: crate::Media,
    widths: &[Vec<f64>],
    generation: &mut [f64],
) -> Result<Budget, String> {
    let b = &d.spectrum[j];
    let scale = TAU / (b.wavelength_nm * 1e-9);
    let photons = b.power_w_m2 * b.wavelength_nm * 1e-9 / HC;
    let len = d.layers.len();
    let coating = d.physics.and_then(|p| p.coating);
    let mut indices = vec![C(coating.map_or(media.incident_n, |a| a.index_n), 0.)];
    let mut p = Vec::with_capacity(len);
    for l in &d.layers {
        let n = C(
            l.index_n.as_ref().unwrap()[j],
            l.absorption_cm1[j] * 50. / scale,
        );
        indices.push(n);
        p.push(phase(n, l.thickness_nm * 1e-9 * scale));
    }
    indices.push(C(media.exit_n, 0.));
    let mut r = vec![C::default(); len + 1];
    let mut t = r.clone();
    for i in (0..=len).rev() {
        let bare = (indices[i] - indices[i + 1]) / (indices[i] + indices[i + 1]);
        let back = if i == len {
            C::default()
        } else {
            r[i + 1] * p[i] * p[i]
        };
        let den = ONE + bare * back;
        r[i] = (bare + back) / den;
        t[i] = (ONE + bare) / den;
    }
    if let Some(layer) = coating {
        let entrance = C(media.incident_n, 0.);
        let bare = (entrance - indices[0]) / (entrance + indices[0]);
        let film = phase(indices[0], scale * layer.thickness_nm * 1e-9);
        let back = r[0] * film * film;
        let den = ONE + bare * back;
        r[0] = (bare + back) / den;
        t[0] = (ONE + bare) * film * t[0] / den;
    }
    let mut f = ONE;
    let mut cell = 0;
    let mut losses = vec![0.; len];
    for (i, l) in d.layers.iter().enumerate() {
        f = f * t[i];
        let reverse = f * p[i] * r[i + 1];
        let n = indices[i + 1];
        let mut x = 0.;
        for &h in &widths[i] {
            let a = f * phase(n, scale * x);
            let z = reverse * phase(n, scale * (l.thickness_nm * 1e-9 - x - h).max(0.));
            let u = l.absorption_cm1[j] * 100. * h;
            let v = n.0 * scale * h;
            let loss = n.0 / media.incident_n
                * (-(-u).exp_m1() * (a.norm() + z.norm())
                    + 2. * u * (-u / 2.).exp() * (v.sin() / v) * a.dot(z));
            if !loss.is_finite() || loss < -1e-13 {
                return Err(format!("invalid cell absorption at bin {j} layer {i}"));
            }
            losses[i] += loss.max(0.);
            if !l.parasitic {
                generation[cell] += photons * loss.max(0.) / h;
            }
            x += h;
            cell += 1;
        }
        f = f * p[i];
    }
    budget(
        d,
        j,
        r[0].norm(),
        (f * t[len]).norm() * media.exit_n / media.incident_n,
        losses,
    )
}

fn budget(d: &Device, j: usize, r: f64, t: f64, losses: Vec<f64>) -> Result<Budget, String> {
    let mut active = 0.;
    let mut passive = 0.;
    for (l, a) in d.layers.iter().zip(&losses) {
        if l.parasitic {
            passive += a;
        } else {
            active += a;
        }
    }
    let sum = r + t + active + passive;
    if !sum.is_finite() || (sum - 1.).abs() > 1e-9 {
        return Err(format!("optical energy balance at bin {j}: {sum}"));
    }
    Ok(Budget {
        wavelength_nm: d.spectrum[j].wavelength_nm,
        reflectance: r,
        transmittance: t,
        active_absorption: active,
        parasitic_absorption: passive,
        layer_absorption: losses,
    })
}
pub(crate) fn stack(
    d: &Device,
    media: crate::Media,
    widths: &[Vec<f64>],
) -> Result<(Vec<f64>, Vec<Budget>), String> {
    let mut generation = vec![0.; widths.iter().map(Vec::len).sum()];
    let bins = (0..d.spectrum.len())
        .map(|j| coherent(d, j, media, widths, &mut generation))
        .collect::<Result<_, _>>()?;
    Ok((generation, bins))
}

pub(crate) fn incoherent(d: &Device, j: usize) -> Result<Budget, String> {
    let (rf, rb) = d
        .physics
        .and_then(|p| p.optics)
        .map_or((0., 0.), |o| (o.front, o.rear));
    let loss: Vec<_> = d
        .layers
        .iter()
        .map(|l| -(-l.thickness_nm * 1e-7 * l.absorption_cm1[j]).exp_m1())
        .collect();
    let trans: f64 = loss.iter().map(|x| 1. - x).product();
    let mut beam = if rf == 1. {
        0.
    } else {
        (1. - rf) / (1. - rf * rb * trans * trans)
    };
    let mut layers = vec![0.; loss.len()];
    for (i, a) in loss.iter().enumerate() {
        layers[i] = beam * a;
        beam *= 1. - a;
    }
    let transmitted = beam * (1. - rb);
    beam *= rb;
    for (i, a) in loss.iter().enumerate().rev() {
        layers[i] += beam * a;
        beam *= 1. - a;
    }
    budget(d, j, rf + beam * (1. - rf), transmitted, layers)
}
