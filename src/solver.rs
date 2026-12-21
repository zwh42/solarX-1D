use crate::{
    Q, Solver,
    band::Band,
    transport::{Grid, State, face},
};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Diagnostics {
    pub iterations: usize,
    pub compensated: bool,
    pub residual: f64,
    pub correction: f64,
    pub spread_a_m2: f64,
    pub worst_cell: usize,
    pub equation: &'static str,
}

pub(crate) struct System {
    matrix: Band,
    residual: Vec<f64>,
    pub faces: Vec<State>,
    spread: f64,
}

/// Error-free sum of two finite terms, FP-001. No fast-math reassociation.
fn sum_and_error(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let t = s - a;
    (s, (a - (s - t)) + (b - t))
}

pub(crate) struct Solved {
    pub diagnostics: Diagnostics,
    pub flux: Vec<State>,
    pub tails: Vec<State>,
}

impl Grid {
    pub fn initial(&self) -> Vec<State> {
        self.sites.iter().map(|s| [s.neutral, 0., 0.]).collect()
    }

    fn assemble(&self, state: &[State], light: f64, tails: &[State]) -> Result<System, String> {
        let n = self.sites.len() - 2;
        let mut matrix = Band::new(n * 3);
        let mut residual = vec![0.; 3 * n];
        let mut faces = Vec::with_capacity(n + 1);
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..=n {
            let f = face(
                &self.sites[i],
                &self.sites[i + 1],
                state[i],
                state[i + 1],
                self.vt,
                std::array::from_fn(|j| tails[i + 1][j] - tails[i][j]),
            );
            let (ion, displacement) = self.currents(i, f.flux);
            let total = f.flux[1] + f.flux[2] + ion + displacement;
            if !total.is_finite() {
                return Err("nonfinite total current".into());
            }
            lo = lo.min(total);
            hi = hi.max(total);
            faces.push(f.flux);
            for (row, sign) in [(i, 1.), (i + 1, -1.)] {
                if row == 0 || row > n {
                    continue;
                }
                let base = 3 * (row - 1);
                for k in 0..3 {
                    residual[base + k] += sign * f.flux[k];
                    for j in 0..3 {
                        if i > 0 {
                            matrix.add(base + k, 3 * (i - 1) + j, sign * f.left[k][j]);
                        }
                        if i < n {
                            matrix.add(base + k, 3 * i + j, sign * f.right[k][j]);
                        }
                    }
                }
            }
        }
        for (i, s) in self.sites[1..=n].iter().enumerate() {
            let row = 3 * i;
            let qh = Q * s.width;
            let z = state[i + 1];
            let (el, hole) = s.densities(z);
            if !(el > 0. && hole > 0. && (el + hole).is_finite()) {
                return Err(format!("out-of-range density at cell {i}"));
            }
            let (rate, dr) = s.recombination(z, el, hole);
            let net = qh * (rate - light * s.generation);
            let (charge, dc) = s.charge(el, hole, self.vt);
            let [sn, sp] = s.slopes(z);
            let (dn, dp) = (el * sn, hole * sp);
            residual[row] -= qh * (hole - el + s.doping + charge);
            if let Some(h) = &self.history {
                let (n0, p0) = h.densities[i + 1];
                let scale = qh / h.dt;
                residual[row + 1] -= scale * (el - n0);
                residual[row + 2] += scale * (hole - p0);
                matrix.add(row + 1, row, -scale * dn);
                matrix.add(row + 1, row + 1, -scale * dn);
                matrix.add(row + 2, row, -scale * dp);
                matrix.add(row + 2, row + 2, scale * dp);
            }
            residual[row + 1] -= net;
            residual[row + 2] += net;
            for (j, charge) in [dn + dp, dn, -dp].into_iter().enumerate() {
                matrix.add(row, row + j, qh * (charge - dc[j]));
                matrix.add(row + 1, row + j, -qh * dr[j]);
                matrix.add(row + 2, row + j, qh * dr[j]);
            }
        }
        Ok(System {
            matrix,
            residual,
            faces,
            spread: hi - lo,
        })
    }

    pub fn solve(
        &self,
        state: &mut [State],
        bias: f64,
        light: f64,
        options: &Solver,
    ) -> Result<Solved, String> {
        let last = state.len() - 1;
        let applied = bias / self.vt;
        state[last] = [self.sites[last].neutral + applied, -applied, applied];
        let mut tails = vec![[0.; 3]; state.len()];
        let mut compensated = false;
        let mut previous = f64::INFINITY;
        let mut relaxation = 1_f64;
        for iteration in 0..=options.iterations {
            let mut sys = self.assemble(state, light, &tails)?;
            let norm = sys.matrix.equilibrate(&mut sys.residual)?;
            let worst = sys
                .residual
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
                .unwrap()
                .0;
            sys.matrix.solve(&mut sys.residual)?;
            let correction = sys.residual.iter().map(|x| x.abs()).fold(0., f64::max);
            let (ion, displacement) = self.currents(0, sys.faces[0]);
            let current = sys.faces[0][1] + sys.faces[0][2] + ion + displacement;
            let scale = 1f64.max(self.generated * light).max(current.abs());
            let diag = Diagnostics {
                iterations: iteration,
                compensated,
                residual: norm,
                correction,
                spread_a_m2: sys.spread,
                worst_cell: worst / 3,
                equation: ["poisson", "electron", "hole"][worst % 3],
            };
            if norm * options.tightening <= 1e-7 && correction * options.tightening <= 1e-6 {
                if sys.spread * options.tightening <= 1e-5 * scale {
                    return Ok(Solved {
                        diagnostics: diag,
                        flux: sys.faces,
                        tails,
                    });
                }
                // Resolve tiny log-activity differences and reassemble. Never
                // replace physical fluxes with a spatially averaged current.
                compensated = true;
            }
            if iteration == options.iterations {
                return Err(format!("Vj={bias:.6}: iteration limit, {diag:?}"));
            }
            // Limit electrostatic steps globally. Logarithmic damping for a large
            // positive activity increment is equivalent to taking the Newton
            // step in exp(u) or exp(v), avoiding extreme minority-carrier steps.
            if norm > 1.5 * previous {
                relaxation = (relaxation * 0.5).max(0.125)
            } else {
                relaxation = (relaxation * 1.25).min(1.)
            }
            previous = norm;
            let dpsi = sys
                .residual
                .as_chunks::<3>()
                .0
                .iter()
                .map(|z| z[0].abs())
                .fold(0., f64::max);
            let step = relaxation * (4. / dpsi.max(4.));
            for ((z, tail), dx) in state[1..last]
                .iter_mut()
                .zip(&mut tails[1..last])
                .zip(sys.residual.as_chunks::<3>().0.iter())
            {
                z[0] -= step * dx[0];
                for k in 1..3 {
                    let change = -step * dx[k];
                    let add = if change > 0.5 {
                        change.ln_1p()
                    } else {
                        change.max(-3.)
                    };
                    if compensated {
                        (z[k], tail[k]) = sum_and_error(z[k], add + tail[k]);
                    } else {
                        z[k] += add;
                    }
                }
            }
        }
        unreachable!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Device;
    #[test]
    fn optional_model_jacobians() {
        use crate::{Capture, Defect, Enhancement, Material, Mobility, Physics, Transfer};
        for fd in [true, false] {
            let mut d = Device::parse(include_str!("../examples/junction.yaml")).unwrap();
            d.physics = Some(Physics {
                fermi_dirac: fd,
                ..Default::default()
            });
            for (i, l) in d.layers.iter_mut().enumerate() {
                l.cells = 3;
                l.gap_ev = 0.3;
                l.nc_cm3 = 1e17;
                l.nv_cm3 = 2e17;
                l.auger_n_cm6_s = 2e-30;
                l.material = Some(Material {
                    mobility: Some(Mobility {
                        min_n_cm2_vs: 2.,
                        min_p_cm2_vs: 1.,
                        dopant_cm3: 1e17,
                        injection_cm3: 1e14,
                        gamma: 0.9,
                        delta: 0.8,
                    }),
                    auger: Some(Enhancement {
                        amplitude: 1.,
                        dopant_cm3: 1e16,
                        injection_cm3: 1e16,
                    }),
                    defect: (!fd).then_some(Defect {
                        density_cm3: 1e16,
                        capture: Capture {
                            donor: true,
                            electron_cm3_s: 1e-8,
                            hole_cm3_s: 1e-7,
                            offset_ev: 0.01,
                        },
                    }),
                    right_emission: (!fd && i == 0).then_some(Transfer {
                        electron_cm_s: 1e4,
                        hole_cm_s: 1e5,
                    }),
                    ..Default::default()
                });
            }
            let g = Grid::new(&d).unwrap();
            let mut states = g.initial();
            for (j, z) in states.iter_mut().enumerate() {
                z[1] = j as f64 * 0.07;
                z[2] = 0.19 - j as f64 * 0.02;
            }
            let tail = vec![[0.; 3]; states.len()];
            let calculate = |s: &[State]| g.assemble(s, 0., &tail).unwrap();
            let a = calculate(&states);
            for j in 0..18 {
                let step = 1e-5;
                let mut trial = states.clone();
                trial[j / 3 + 1][j % 3] += step;
                let plus = calculate(&trial);
                trial[j / 3 + 1][j % 3] -= 2. * step;
                let minus = calculate(&trial);
                for i in 0usize..18 {
                    if i.abs_diff(j) > 5 {
                        continue;
                    }
                    let max = (i.saturating_sub(5)..18.min(i + 6))
                        .map(|col| a.matrix.at(i, col).abs())
                        .fold(0., f64::max);
                    let num = (plus.residual[i] - minus.residual[i]) / (2. * step);
                    let exact = a.matrix.at(i, j);
                    assert!(
                        (num - exact).abs() <= 1e-8 * max + 1e-4 * exact.abs(),
                        "{fd} {i} {j} {num} {exact}"
                    );
                }
            }
        }
    }
    #[test]
    fn sub_ulp_drop_carries_current() {
        let delta = 2f64.powi(-54);
        let (s, t) = sum_and_error(1., delta);
        assert_eq!((s, t), (1., delta));
        let d = Device::parse(include_str!("../examples/junction.yaml")).unwrap();
        let g = Grid::new(&d).unwrap();
        let x = [0., 1., 0.];
        let flux = |v| face(&g.sites[1], &g.sites[2], x, x, g.vt, [0., v, 0.]).flux[1];
        assert_eq!(flux(0.), 0.);
        assert!(flux(t) > 0.);
        assert!(flux(-t) < 0.);
    }
    #[test]
    fn jacobian_matches_central_differences() {
        let mut d = Device::parse(include_str!("../examples/junction.yaml")).unwrap();
        for l in &mut d.layers {
            l.cells = 4;
        }
        let g = Grid::new(&d).unwrap();
        let mut x = g.initial();
        for (i, z) in x.iter_mut().enumerate() {
            z[0] += 0.03 * (i as f64).cos();
            z[1] = 0.11 * i as f64;
            z[2] = -0.07 * i as f64;
        }
        let zeros = vec![[0.; 3]; x.len()];
        let a = g.assemble(&x, 1., &zeros).unwrap();
        let h = 1e-5;
        for j in 0..24 {
            let mut right = x.clone();
            let mut left = x.clone();
            right[1 + j / 3][j % 3] += h;
            left[1 + j / 3][j % 3] -= h;
            // G is state-independent. Omit this constant before differencing so
            // the minority derivative is not lost to subtraction of light currents.
            let p = g.assemble(&right, 0., &zeros).unwrap();
            let m = g.assemble(&left, 0., &zeros).unwrap();
            for i in 0usize..24 {
                let fd = (p.residual[i] - m.residual[i]) / (2. * h);
                let deriv = |c| {
                    if i.abs_diff(c) <= 5 {
                        a.matrix.at(i, c)
                    } else {
                        0.
                    }
                };
                let max = (0..24).map(|c| deriv(c).abs()).fold(0., f64::max);
                assert!(
                    (fd - deriv(j)).abs() <= max * 1e-6 + 1e-12,
                    "{i},{j}: {fd} vs {}",
                    deriv(j)
                );
            }
        }
    }
}

#[cfg(test)]
mod reference_cases {
    use super::*;
    use crate::{Device, EPS0};
    use std::f64::consts::PI;

    #[test]
    fn manufactured_poisson_second_order() {
        let mut previous = 1.;
        for n in [16, 32, 64] {
            let mut d = Device::parse(include_str!("../examples/intrinsic.json")).unwrap();
            d.layers[0].cells = n;
            let g = Grid::new(&d).unwrap();
            let mut mat = Band::new(n);
            let mut rhs = vec![0.; n];
            for i in 0..n {
                let s = &g.sites[i + 1];
                let exact = 0.1 * (PI * s.x / 1e-6).sin();
                rhs[i] = s.eps * PI.powi(2) * exact / 1e-12 * s.width;
                for j in [i, i + 2] {
                    let cap =
                        face(s, &g.sites[j], [0.; 3], [0.; 3], g.vt, [0.; 3]).left[0][0] / g.vt;
                    mat.add(i, i, cap);
                    if j > 0 && j <= n {
                        mat.add(i, j - 1, -cap);
                    }
                }
            }
            mat.solve(&mut rhs).unwrap();
            let err = rhs
                .iter()
                .enumerate()
                .map(|(i, x)| (x - 0.1 * (PI * g.sites[i + 1].x / 1e-6).sin()).abs())
                .fold(0., f64::max);
            assert!(err < 0.0004 && previous / err > 3.8, "n={n} error {err}");
            previous = err;
        }
    }

    fn verified(g: &Grid, x: &[State], flux: &[State]) -> bool {
        let ni = 1e16;
        let length = 1e-6;
        let scales = [
            Q * ni * length,
            Q * 0.01 * g.vt * ni / length,
            Q * 0.005 * g.vt * ni / length,
        ];
        for (i, s) in g.sites.iter().enumerate() {
            let (n, p) = s.densities(x[i]);
            if x[i][0].abs() > 1e-8 || (n / ni - 1.).abs() > 1e-8 || (p / ni - 1.).abs() > 1e-8 {
                return false;
            }
            if i == 0 {
                continue;
            }
            let disp = 10. * EPS0 * g.vt * (x[i - 1][0] - x[i][0]) / (s.x - g.sites[i - 1].x);
            if (disp - flux[i - 1][0]).abs() > scales[0] * 1e-9 {
                return false;
            }
            for k in 1..=2 {
                if flux[i - 1][k].abs() > scales[k] * 1e-7 {
                    return false;
                }
            }
            if i == flux.len() {
                continue;
            }
            for k in 0..3 {
                let integral = if k == 0 { Q * s.width * (p - n) } else { 0. };
                if (flux[i][k] - flux[i - 1][k] - integral).abs() > scales[k] * 1e-9 {
                    return false;
                }
            }
        }
        true
    }

    #[test]
    fn eq001_and_corrupted_solution() {
        for count in [16, 32, 64] {
            let mut d = Device::parse(include_str!("../examples/intrinsic.json")).unwrap();
            d.layers[0].cells = count;
            d.solver.tightening = 1000.;
            let g = Grid::new(&d).unwrap();
            for amplitude in [0., 1.] {
                let mut x = g.initial();
                for (z, s) in x[1..=count].iter_mut().zip(&g.sites[1..=count]) {
                    let perturb = amplitude * (PI * s.x / 1e-6).sin();
                    z[0] = 0.001 * perturb / g.vt;
                    z[1] = (0.01 * perturb).ln_1p() - z[0];
                    z[2] = (-0.01 * perturb).ln_1p() + z[0];
                }
                let Solved {
                    diagnostics: diag,
                    mut flux,
                    ..
                } = g.solve(&mut x, 0., 0., &d.solver).unwrap();
                assert!(
                    verified(&g, &x, &flux),
                    "{count} {amplitude} {diag:?} {:?} {:?} {:?}",
                    g.sites[0].neutral,
                    x[1],
                    flux[0]
                );
                x[2][1] += 1.01f64.ln();
                assert!(!verified(&g, &x, &flux));
                x[2][1] -= 1.01f64.ln();
                flux[1][1] = 1.;
                flux[1][2] = -1.;
                assert!(!verified(&g, &x, &flux));
            }
        }
    }
}
