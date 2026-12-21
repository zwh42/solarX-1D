use solarx::*;
fn junction(count: usize) -> Device {
    let mut d = Device::parse(include_str!("../examples/junction.yaml")).unwrap();
    for l in &mut d.layers {
        l.cells = count;
    }
    d
}
fn intrinsic() -> Device {
    Device::parse(include_str!("../examples/intrinsic.json")).unwrap()
}

#[test]
fn resistor_both_polarities() {
    for n in [16, 32, 64] {
        let mut d = intrinsic();
        d.layers[0].cells = n;
        for v in [-0.025, 0.025] {
            d.scan = Scan {
                start_v: v,
                end_v: v,
                points: 1,
            };
            let j = simulate(&d, 0).unwrap().curve[0].current_ma_cm2 * 10.;
            let exact = -Q * 0.015 * 1e16 * v / 1e-6;
            assert!(
                (j - exact).abs() < 1e-10 + 1e-6 * exact.abs(),
                "resistor {n} {j} vs {exact}"
            );
            assert!(j * v < 0.);
        }
    }
}

#[test]
fn optical_conservation_mesh_and_tolerance() {
    let mut previous: Option<Metrics> = None;
    for (n, t) in [(16, 1.), (32, 1.), (64, 1.), (64, 10.)] {
        let mut d = junction(n);
        d.solver.tightening = t;
        let result = simulate(&d, 0).unwrap();
        let photons = result.generated_ma_cm2 * 10. / Q;
        let exact = 1000. * 650e-9 / HC * (1. - (-2f64).exp());
        assert!((photons - exact).abs() < 1e8 + 1e-10 * exact);
        let m = result.metrics;
        eprintln!("{n} {t} {m:?}");
        if let Some(old) = previous.filter(|_| n == 64) {
            let diff = |a: f64, b: f64| (a - b).abs() <= 1e-6 + 0.02 * b.abs();
            assert!((m.voc_v.unwrap() - old.voc_v.unwrap()).abs() < 0.005);
            assert!(diff(
                10. * old.jsc_ma_cm2.unwrap(),
                10. * m.jsc_ma_cm2.unwrap()
            ));
            assert!(diff(
                10. * old.pmax_mw_cm2.unwrap(),
                10. * m.pmax_mw_cm2.unwrap()
            ));
        }
        previous = Some(m);
    }
}

#[test]
fn abrupt_step_and_sheet_loss() {
    let mut d = junction(32);
    d.scan = Scan {
        start_v: 0.,
        end_v: 0.,
        points: 1,
    };
    let l = &mut d.layers[0];
    l.gap_ev = 1.32;
    l.affinity_ev = 4.;
    l.epsilon_r = 9.;
    l.nc_cm3 = 2e19;
    d.spectrum[0].power_w_m2 = 0.;
    let p = simulate(&d, 0).unwrap().profile;
    for f in &p.faces {
        assert!(f.jn_a_m2.abs() < 1e-8 && f.jp_a_m2.abs() < 1e-8);
    }
    let (a, b) = (&p.cells[31], &p.cells[32]);
    let left = 9. * EPS0 * 2e9 / a.width_nm;
    let right = 11.7 * EPS0 * 2e9 / b.width_nm;
    let field = |mid: f64| left * (a.potential_v - mid) - right * (mid - b.potential_v);
    let mid = a.potential_v - p.faces[32].displacement_c_m2 / left;
    assert!(field(mid).abs() < 1e-10);
    assert!(field((a.potential_v + b.potential_v) / 2.).abs() > 1e-10);
    d.spectrum[0].power_w_m2 = 1000.;
    d.layers[0].right_sink = Some(Sink {
        electron_cm_s: 1000.,
        hole_cm_s: 1000.,
        offset_ev: 0.,
    });
    let p = simulate(&d, 0).unwrap().profile;
    let a = &p.cells[31];
    let ni = (2e38f64).sqrt() * (-1.32 * Q / (2. * KB * 300.)).exp();
    let excess = (a.n_cm3 * a.p_cm3 - ni * ni) / (a.n_cm3 + a.p_cm3 + 2. * ni);
    let sheet = Q * 1e4 * 1e3 * excess;
    let bulk = Q * 1e4 * (excess / 1e-7 - a.generation_cm3_s) * a.width_nm * 1e-7;
    let (l, r) = (&p.faces[31], &p.faces[32]);
    assert!(sheet.abs() > 1e-3, "{sheet}");
    for jump in [r.jn_a_m2 - l.jn_a_m2, l.jp_a_m2 - r.jp_a_m2] {
        let matches = |v: f64| (jump - bulk - v).abs() < 1e-4 + 1e-5 * v.abs();
        assert!(matches(sheet), "{jump} {bulk} {sheet}");
        assert!(!matches(sheet * 2.));
    }
}

#[test]
fn invalid_input_and_cancellation() {
    let mut d = junction(16);
    assert!(
        run_with_progress(&d, 0, |_, _| false)
            .unwrap_err()
            .contains("cancelled")
    );
    d.temperature_k = -1.;
    assert!(simulate(&d, 0).is_err());
    d.temperature_k = 300.;
    d.layers[0].thickness_nm = 0.;
    assert!(simulate(&d, 0).is_err());
    let doc = include_str!("../examples/junction.yaml");
    for bad in [
        format!("name: duplicate\n{doc}"),
        doc.replace("thickness_nm", "thickness_um"),
        doc.replace("Emitter", "&alias Emitter"),
        doc.replace("1000", ".nan"),
    ] {
        assert!(Device::parse(&bad).is_err(), "{bad}");
    }
    let mut d = junction(16);
    d.solver.iterations = 1;
    assert!(simulate(&d, 0).unwrap_err().contains("iteration limit"));
}

#[test]
fn coverage_and_circuit() {
    let mut d = junction(16);
    d.scan.end_v = 0.02;
    let m = simulate(&d, 0).unwrap().metrics;
    assert!(m.jsc_ma_cm2.is_some() && m.pce_pct.is_none());
    d.scan.start_v = 0.02;
    d.scan.end_v = 0.8;
    assert!(simulate(&d, 0).unwrap().metrics.jsc_ma_cm2.is_none());
    d.scan.start_v = 0.;
    d.circuit.series_ohm_cm2 = 1.;
    d.circuit.shunt_ohm_cm2 = Some(1000.);
    let m = simulate(&d, 0).unwrap().metrics;
    assert!(m.pce_pct.unwrap() > 0.);
    let q = eqe(&d, 1.).unwrap()[0].eqe;
    assert!(q > 0. && q < 1.);
}

#[test]
fn batch_retains_order_and_failure() {
    let mut bad = junction(16);
    bad.solver.iterations = 1;
    let cases = [intrinsic(), bad, junction(16)];
    let a = batch(&cases, 1).unwrap();
    let b = batch(&cases, 3).unwrap();
    assert_eq!(
        serde_json::to_string(&a).unwrap(),
        serde_json::to_string(&b).unwrap()
    );
    assert!(b[1].metrics.is_none() && b[1].error.is_some());
    assert_eq!(b[2].index, 2);
    assert!(b[2].metrics.is_some());
}

#[test]
fn conducting_dark_cell_preserves_current() {
    let mut d = junction(128);
    d.spectrum[0].power_w_m2 = 0.;
    for (i, l) in d.layers.iter_mut().enumerate() {
        l.thickness_nm = 100.;
        l.nc_cm3 = 1e20;
        l.nv_cm3 = 1e20;
        l.mu_n_cm2_vs = 850.;
        l.mu_p_cm2_vs = 650.;
        l.doping_cm3 = if i == 0 { 1e18 } else { -1e18 };
    }
    d.scan = Scan {
        start_v: 0.,
        end_v: 0.6,
        points: 13,
    };
    for t in [1., 10.] {
        d.solver.tightening = t;
        let run = simulate(&d, 1).unwrap();
        assert_eq!(run.curve.len(), 13);
        assert!(run.curve.iter().any(|p| p.diagnostics.compensated));
        for p in run.curve {
            let current = 10. * p.current_ma_cm2;
            assert!(current <= 1e-6);
            assert!(p.diagnostics.spread_a_m2 * t <= 1e-5 * current.abs().max(1.));
        }
    }
}
