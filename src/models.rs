//! EXT-001 opt-in physical models. Public parameters use engineering units.
use crate::{Device, Layer};
use serde::{Deserialize, Serialize};

macro_rules! parameters {
    ($name:ident, $($key:ident:$ty:ty),+ $(,)?)=>{
        #[derive(Clone,Copy,Debug,Deserialize,Serialize)]
        #[serde(deny_unknown_fields)]
        pub struct $name {$(pub $key:$ty),+}
    };
}
parameters!(Contact,electron_cm_s:f64,hole_cm_s:f64,barrier_ev:Option<f64>);
parameters!(Transfer,electron_cm_s:f64,hole_cm_s:f64);
parameters!(Mesh,passes:usize,threshold_kt:f64);
parameters!(Time,dt_s:f64,reverse:bool);
parameters!(Optics,front:f64,rear:f64);
parameters!(Narrowing,energy_ev:f64,reference_cm3:f64);
parameters!(Mobility,min_n_cm2_vs:f64,min_p_cm2_vs:f64,dopant_cm3:f64,injection_cm3:f64,gamma:f64,delta:f64);
parameters!(Enhancement,amplitude:f64,injection_cm3:f64,dopant_cm3:f64);
parameters!(Ion,density_cm3:f64,diffusion_cm2_s:f64,sign:i8);
parameters!(Capture,donor:bool,electron_cm3_s:f64,hole_cm3_s:f64,offset_ev:f64);
parameters!(Defect,density_cm3:f64,capture:Capture);
parameters!(Sheet,density_cm2:f64,capture:Capture);

#[derive(Default, Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Physics {
    pub front: Option<Contact>,
    pub rear: Option<Contact>,
    pub optics: Option<Optics>,
    pub adaptive: Option<Mesh>,
    pub transient: Option<Time>,
    pub fermi_dirac: bool,
}
#[derive(Default, Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Material {
    pub right_emission: Option<Transfer>,
    pub narrowing: Option<Narrowing>,
    pub mobility: Option<Mobility>,
    pub auger: Option<Enhancement>,
    pub defect: Option<Defect>,
    pub right_defect: Option<Sheet>,
    pub ions: Option<Ion>,
}

pub(crate) fn narrowing(l: &Layer) -> f64 {
    if let Some(b) = l.material.and_then(|m| m.narrowing)
        && l.doping_cm3 != 0.
    {
        let x = (l.doping_cm3.abs() / b.reference_cm3).ln();
        b.energy_ev * (x + x.hypot(0.5f64.sqrt()))
    } else {
        0.
    }
}

impl Device {
    pub fn point_count(&self) -> usize {
        if self
            .physics
            .and_then(|p| p.transient)
            .is_some_and(|t| t.reverse)
        {
            self.scan.points.saturating_mul(2).saturating_sub(1)
        } else {
            self.scan.points
        }
    }
    pub(crate) fn validate_physics(&self) -> Result<(), String> {
        let cfg = self.physics.unwrap_or_default();
        let check = crate::input::check;
        let positive = |name, x| check(name, x, 1e-20, 1e25);
        if let Some(r) = cfg.optics {
            check("optics.front", r.front, 0., 1.)?;
            check("optics.rear", r.rear, 0., 1.)?;
        }
        if let Some(a) = cfg.adaptive {
            if !(1..=8).contains(&a.passes) {
                return Err("adaptive.passes must be 1–8".into());
            }
            check("adaptive.threshold_kt", a.threshold_kt, 1e-4, 1e4)?;
        }
        if let Some(t) = cfg.transient {
            check("dt_s", t.dt_s, 1e-15, 1e10)?;
            if self.scan.points < 2 {
                return Err("transient needs at least two points per leg".into());
            }
        }
        for (i, l) in self.layers.iter().enumerate() {
            let m = l.material.unwrap_or_default();
            if let Some(n) = m.narrowing {
                check("energy_ev", n.energy_ev, 0., 6.)?;
                positive("reference_cm3", n.reference_cm3)?;
            }
            let gap = l.gap_ev - narrowing(l);
            check("effective gap", gap, 0.01, 6.)?;
            for c in [
                cfg.front.filter(|_| i == 0),
                cfg.rear.filter(|_| i + 1 == self.layers.len()),
            ]
            .into_iter()
            .flatten()
            {
                check("contact electron_cm_s", c.electron_cm_s, 1e-12, 1e12)?;
                check("contact hole_cm_s", c.hole_cm_s, 1e-12, 1e12)?;
                if let Some(e) = c.barrier_ev {
                    check("barrier_ev", e, 0., gap)?
                }
            }
            if cfg.fermi_dirac
                && (cfg.front.is_some()
                    || cfg.rear.is_some()
                    || m.right_emission.is_some()
                    || m.defect.is_some()
                    || m.right_defect.is_some())
            {
                return Err("fermi_dirac excludes finite contacts, charged defects and thermionic interfaces".into());
            }
            if i + 1 == self.layers.len()
                && (m.right_emission.is_some() || m.right_defect.is_some())
            {
                return Err("interface has no layer on right".into());
            }
            if let Some(t) = m.right_emission {
                positive("electron_cm_s", t.electron_cm_s)?;
                positive("hole_cm_s", t.hole_cm_s)?;
            }
            if let Some(t) = m.ions {
                if cfg.transient.is_none() || !matches!(t.sign, -1 | 1) {
                    return Err("ions require transient and sign ±1".into());
                }
                positive("ion density", t.density_cm3)?;
                check("ion diffusion", t.diffusion_cm2_s, 1e-24, 1e2)?;
            }
            if let Some(t) = m.mobility {
                check("min_n_cm2_vs", t.min_n_cm2_vs, 1e-12, l.mu_n_cm2_vs)?;
                check("min_p_cm2_vs", t.min_p_cm2_vs, 1e-12, l.mu_p_cm2_vs)?;
                positive("dopant_cm3", t.dopant_cm3)?;
                positive("injection_cm3", t.injection_cm3)?;
                check("gamma", t.gamma, 0.01, 5.)?;
                check("delta", t.delta, 0.01, 5.)?;
            }
            if let Some(t) = m.auger {
                check("amplitude", t.amplitude, 0., 1e5)?;
                positive("dopant_cm3", t.dopant_cm3)?;
                positive("injection_cm3", t.injection_cm3)?;
            }
            for (density, c) in [
                m.defect.map(|t| (t.density_cm3, t.capture)),
                m.right_defect.map(|t| (t.density_cm2, t.capture)),
            ]
            .into_iter()
            .flatten()
            {
                if cfg.transient.is_some() {
                    return Err("transient charged traps require additional kinetics".into());
                }
                positive("trap density", density)?;
                positive("electron capture", c.electron_cm3_s)?;
                positive("hole capture", c.hole_cm3_s)?;
                check("offset_ev", c.offset_ev, -gap / 2., gap / 2.)?;
            }
            if l.srh.as_ref().is_some_and(|v| v.offset_ev.abs() > gap / 2.)
                || l.right_sink
                    .as_ref()
                    .is_some_and(|v| v.offset_ev.abs() > gap / 2.)
            {
                return Err("trap outside narrowed gap".into());
            }
        }
        Ok(())
    }
}

// Cubic Hermite interpolation of log(F) and its slope with one shared,
// immutable quadrature table. Integrating in sqrt(energy) removes the cusp.
pub(crate) fn log_fermi(x: f64) -> (f64, f64) {
    if x < -24. {
        return (x, 1.);
    }
    if !(-24. ..=80.).contains(&x) {
        return (f64::NAN, f64::NAN);
    }
    type Table = Vec<(f64, f64)>;
    static TABLE: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        (0..=3328)
            .map(|i| {
                let eta = i as f64 / 32. - 24.;
                let (mut f, mut g) = (0., 0.);
                for j in 1..=1200 {
                    let t = j as f64 / 100.;
                    let occ = 1. / (1. + (t * t - eta).exp());
                    let y = t
                        * t
                        * occ
                        * if j == 1200 {
                            1.
                        } else if j % 2 == 0 {
                            2.
                        } else {
                            4.
                        };
                    f += y;
                    g += y * (1. - occ);
                }
                ((4. * f / (300. * std::f64::consts::PI.sqrt())).ln(), g / f)
            })
            .collect()
    });
    let pos = (x + 24.) * 32.;
    let idx = (pos as usize).min(table.len() - 2);
    let t = pos - idx as f64;
    let (a, p) = table[idx];
    let (b, q) = table[idx + 1];
    let r = (b - a) * 32.;
    let u = 3. * r - 2. * p - q;
    let v = p + q - 2. * r;
    (
        a + t * (p + t * (u + t * v)) / 32.,
        p + t * (2. * u + 3. * t * v),
    )
}
