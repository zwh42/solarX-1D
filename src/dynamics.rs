//! Backward Euler storage and blocking, layer-local, monovalent ion transport.
use crate::{
    Q,
    transport::{Grid, State},
};

pub(crate) struct History {
    pub dt: f64,
    pub densities: Vec<(f64, f64)>,
    pub displacement: Vec<f64>,
    pub ionic: Vec<f64>,
}

pub(crate) fn bernoulli(x: f64) -> f64 {
    if x.abs() < 1e-4 {
        1. - x * 0.5 + x * x / 12. - x.powi(4) / 720.
    } else if x > 50. {
        x * (-x).exp()
    } else {
        x / x.exp_m1()
    }
}

impl Grid {
    pub fn currents(&self, i: usize, flux: State) -> (f64, f64) {
        self.history.as_ref().map_or((0., 0.), |h| {
            (h.ionic[i], (flux[0] - h.displacement[i]) / h.dt)
        })
    }
    pub fn advance(&mut self, s: &[State], flux: &[State], dt: f64) -> Result<(), String> {
        let len = self.sites.len();
        let mut history = History {
            dt,
            densities: self
                .sites
                .iter()
                .zip(s)
                .map(|(a, &z)| a.densities(z))
                .collect(),
            displacement: flux.iter().map(|v| v[0]).collect(),
            ionic: vec![0.; len - 1],
        };
        let mut begin = 1;
        while begin < len - 1 {
            let mut end = begin + 1;
            while end < len - 1 && self.sites[begin].layer == self.sites[end].layer {
                end += 1;
            }
            if let Some(ion) = self.sites[begin].material.ions {
                let count = end - begin;
                let mut diag = vec![0.; count];
                let mut rhs = diag.clone();
                let mut lower = diag.clone();
                let mut upper = diag.clone();
                for (j, site) in self.sites[begin..end].iter().enumerate() {
                    diag[j] = site.width / dt;
                    rhs[j] = diag[j] * site.ion;
                }
                let charge = f64::from(ion.sign);
                for j in 0..count - 1 {
                    let i = begin + j;
                    let v = charge * (s[i + 1][0] - s[i][0]);
                    let k = ion.diffusion_cm2_s * 1e-4 * 2.
                        / (self.sites[i].width + self.sites[i + 1].width);
                    let (a, b) = (k * bernoulli(v), k * bernoulli(-v));
                    diag[j] += a;
                    diag[j + 1] += b;
                    lower[j + 1] = -a;
                    upper[j] = -b;
                }
                for j in 1..count {
                    let f = lower[j] / diag[j - 1];
                    diag[j] -= f * upper[j - 1];
                    rhs[j] -= f * rhs[j - 1];
                }
                let mut mass = 0.;
                let mut old = 0.;
                let mut next = 0.;
                for j in (0..count).rev() {
                    let val = (rhs[j] - upper[j] * next) / diag[j];
                    if !val.is_finite() || val <= 0. {
                        return Err("ionic density invalid, reduce time step".into());
                    }
                    if j + 1 < count {
                        history.ionic[begin + j] =
                            Q * charge * (upper[j] * next - lower[j + 1] * val)
                    }
                    let site = &mut self.sites[begin + j];
                    old += site.ion * site.width;
                    mass += val * site.width;
                    site.ion = val;
                    next = val;
                }
                if (old - mass).abs() > 1e-9 * old {
                    return Err("ionic mass balance failed, reduce time step".into());
                }
            }
            begin = end;
        }
        self.history = Some(history);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reversible_blocking_flux() {
        assert_eq!(bernoulli(0.), 1.);
        for x in [-60., 0., 60.] {
            assert!((bernoulli(-x) - bernoulli(x) - x).abs() < 1e-12)
        }
        let mut d = crate::Device::parse(include_str!("../examples/junction.yaml")).unwrap();
        d.physics = Some(crate::Physics {
            transient: Some(crate::Time {
                dt_s: 1e-3,
                reverse: true,
            }),
            ..Default::default()
        });
        d.layers[0].cells = 2;
        d.layers[0].material = Some(crate::Material {
            ions: Some(crate::Ion {
                density_cm3: 1e13,
                diffusion_cm2_s: 1e-8,
                sign: -1,
            }),
            ..Default::default()
        });
        let mut g = Grid::new(&d).unwrap();
        let z = vec![[0.; 3]; g.sites.len()];
        g.advance(&z, &z[1..], 1e-3).unwrap();
        assert_eq!(g.history.unwrap().ionic[1], 0.);
    }
}
