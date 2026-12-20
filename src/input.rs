use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Device {
    pub schema_version: u32,
    pub name: String,
    pub source: String,
    pub temperature_k: f64,
    pub layers: Vec<Layer>,
    pub spectrum: Vec<Bin>,
    pub scan: Scan,
    #[serde(default)]
    pub circuit: Circuit,
    #[serde(default)]
    pub solver: Solver,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub physics: Option<crate::Physics>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub id: String,
    pub thickness_nm: f64,
    pub cells: usize,
    pub gap_ev: f64,
    pub affinity_ev: f64,
    pub epsilon_r: f64,
    pub nc_cm3: f64,
    pub nv_cm3: f64,
    pub mu_n_cm2_vs: f64,
    pub mu_p_cm2_vs: f64,
    /// Signed, fully ionized net donors. Negative means p-type.
    pub doping_cm3: f64,
    pub absorption_cm1: Vec<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index_n: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub parasitic: bool,
    #[serde(default)]
    pub generation_cm3_s: f64,
    pub srh: Option<Trap>,
    pub right_sink: Option<Sink>,
    #[serde(default)]
    pub radiative_cm3_s: f64,
    #[serde(default)]
    pub auger_n_cm6_s: f64,
    #[serde(default)]
    pub auger_p_cm6_s: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<crate::Material>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trap {
    pub tau_n_ns: f64,
    pub tau_p_ns: f64,
    pub offset_ev: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sink {
    pub electron_cm_s: f64,
    pub hole_cm_s: f64,
    pub offset_ev: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bin {
    pub wavelength_nm: f64,
    pub power_w_m2: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scan {
    pub start_v: f64,
    pub end_v: f64,
    pub points: usize,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Circuit {
    pub series_ohm_cm2: f64,
    pub shunt_ohm_cm2: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Solver {
    pub iterations: usize,
    pub tightening: f64,
}

impl Default for Solver {
    fn default() -> Self {
        Self {
            iterations: 100,
            tightening: 1.0,
        }
    }
}

pub(crate) fn check(path: &str, value: f64, min: f64, max: f64) -> Result<(), String> {
    if !(min..=max).contains(&value) {
        Err(format!("{path}: expected {min:e} to {max:e}, got {value}"))
    } else {
        Ok(())
    }
}

impl Device {
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.len() > 1_048_576 {
            return Err("Input exceeds 1 MiB".into());
        }
        let doc: Self = if text.trim_start().starts_with('{') {
            serde_json::from_str(text).map_err(|e| e.to_string())?
        } else {
            let options = serde_saphyr::options! {
                budget:serde_saphyr::budget!{max_aliases:0,max_anchors:0,max_events:100000},
                merge_keys:serde_saphyr::MergeKeyPolicy::Error,
                reject_unsupported_tags:true,
                reject_tagged_field_names:true,
            };
            serde_saphyr::from_str_with_options(text, options).map_err(|e| e.to_string())?
        };
        doc.validate()?;
        Ok(doc)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 {
            return Err("schema_version: expected 1".into());
        }
        if self.name.trim().is_empty() || self.source.trim().is_empty() {
            return Err("name and source are required".into());
        }
        check("temperature_k", self.temperature_k, 100., 600.)?;
        if !(1..=64).contains(&self.layers.len()) {
            return Err("expected 1–64 layers".into());
        }
        if self.spectrum.len() > 4096 {
            return Err("expected at most 4096 spectral bins".into());
        }
        let mut prev = 0.;
        for (i, b) in self.spectrum.iter().enumerate() {
            check(
                &format!("spectrum[{i}].wavelength_nm"),
                b.wavelength_nm,
                10.,
                100000.,
            )?;
            check(&format!("spectrum[{i}].power_w_m2"), b.power_w_m2, 0., 1e9)?;
            if b.wavelength_nm <= prev {
                return Err("spectrum: wavelengths must strictly increase".into());
            }
            prev = b.wavelength_nm;
        }
        let mut cells = 0;
        for (i, l) in self.layers.iter().enumerate() {
            let path = format!("layers[{i}] ({})", l.id);
            if l.id.trim().is_empty() || self.layers[..i].iter().any(|x| x.id == l.id) {
                return Err(format!("{path}: expected distinct nonempty id"));
            }
            if !(1..=16384).contains(&l.cells) {
                return Err(format!("{path}.cells: expected 1–16384"));
            }
            cells += l.cells;
            let c = |key: &str, x, lo, hi| check(&format!("{path}.{key}"), x, lo, hi);
            c("thickness_nm", l.thickness_nm, 0.01, 1e7)?;
            c("gap_ev", l.gap_ev, 0.01, 6.)?;
            c("affinity_ev", l.affinity_ev, 0., 10.)?;
            c("epsilon_r", l.epsilon_r, 1., 1e4)?;
            c("nc_cm3", l.nc_cm3, 1., 1e25)?;
            c("nv_cm3", l.nv_cm3, 1., 1e25)?;
            c("doping_cm3", l.doping_cm3, -1e23, 1e23)?;
            c("mu_n_cm2_vs", l.mu_n_cm2_vs, 1e-12, 1e7)?;
            c("mu_p_cm2_vs", l.mu_p_cm2_vs, 1e-12, 1e7)?;
            c("generation_cm3_s", l.generation_cm3_s, 0., 1e35)?;
            c("radiative_cm3_s", l.radiative_cm3_s, 0., 1.)?;
            c("auger_n_cm6_s", l.auger_n_cm6_s, 0., 1.)?;
            c("auger_p_cm6_s", l.auger_p_cm6_s, 0., 1.)?;
            if l.absorption_cm1.len() != self.spectrum.len() {
                return Err(format!(
                    "{path}.absorption_cm1: expected one value per spectral bin"
                ));
            }
            for &a in &l.absorption_cm1 {
                c("absorption_cm1", a, 0., 1e10)?;
            }
            if let Some(t) = &l.srh {
                c("srh.tau_n_ns", t.tau_n_ns, 1e-9, 1e20)?;
                c("srh.tau_p_ns", t.tau_p_ns, 1e-9, 1e20)?;
                c("srh.offset_ev", t.offset_ev, -l.gap_ev / 2., l.gap_ev / 2.)?;
            }
            if let Some(t) = &l.right_sink {
                if i + 1 == self.layers.len() {
                    return Err(format!("{path}.right_sink: no layer on right"));
                }
                c("right_sink.electron_cm_s", t.electron_cm_s, 1e-12, 1e10)?;
                c("right_sink.hole_cm_s", t.hole_cm_s, 1e-12, 1e10)?;
                c(
                    "right_sink.offset_ev",
                    t.offset_ev,
                    -l.gap_ev / 2.,
                    l.gap_ev / 2.,
                )?;
            }
        }
        if !(2..=16384).contains(&cells) || cells * self.spectrum.len() > 8_000_000 {
            return Err("mesh: expected 2–16384 total cells, ≤8 million optical samples".into());
        }
        let s = &self.scan;
        check("scan.start_v", s.start_v, -10., 10.)?;
        check("scan.end_v", s.end_v, -10., 10.)?;
        if !(1..=4096).contains(&s.points) || (s.start_v == s.end_v) != (s.points == 1) {
            return Err("scan.points: expected 1 for a single voltage, otherwise 2–4096".into());
        }
        check(
            "circuit.series_ohm_cm2",
            self.circuit.series_ohm_cm2,
            0.,
            1e10,
        )?;
        if let Some(x) = self.circuit.shunt_ohm_cm2 {
            check("circuit.shunt_ohm_cm2", x, 1e-12, 1e20)?;
        }
        check("solver.tightening", self.solver.tightening, 1., 1000.)?;
        if !(1..=500).contains(&self.solver.iterations) {
            return Err("solver.iterations: expected 1–500".into());
        }
        self.validate_physics()
    }

    pub fn digest(&self) -> Result<String, String> {
        self.validate()?;
        Ok(format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(self).map_err(|e| e.to_string())?)
        ))
    }
}
