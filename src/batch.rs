//! Case-level parallelism. A failed device keeps its own result slot.
use crate::{Device, Metrics, simulate};
use rayon::prelude::*;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Case {
    pub index: usize,
    pub name: String,
    pub digest: Option<String>,
    pub metrics: Option<Metrics>,
    pub error: Option<String>,
}

pub fn batch(cases: &[Device], threads: usize) -> Result<Vec<Case>, String> {
    if !(1..=64).contains(&threads) || !(1..=10000).contains(&cases.len()) {
        return Err("batch expects 1–10000 cases and 1–64 workers".into());
    }
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .map_err(|e| e.to_string())?;
    Ok(pool.install(|| {
        cases
            .par_iter()
            .enumerate()
            .map(|(index, d)| {
                let mut record = Case {
                    index,
                    name: d.name.clone(),
                    digest: None,
                    metrics: None,
                    error: None,
                };
                match simulate(d, 0) {
                    Ok(run) => {
                        record.metrics = Some(run.metrics);
                        record.digest = Some(run.digest)
                    }
                    Err(e) => {
                        record.error = Some(e);
                        record.digest = d.digest().ok()
                    }
                }
                record
            })
            .collect()
    }))
}
