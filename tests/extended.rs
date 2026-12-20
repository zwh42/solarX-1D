use solarx::*;
fn diode() -> Device {
    Device::parse(include_str!("../examples/junction.yaml")).unwrap()
}
fn dark() -> Device {
    let mut d = diode();
    d.spectrum[0].power_w_m2 = 0.;
    d.scan = Scan {
        start_v: 0.,
        end_v: 0.,
        points: 1,
    };
    d
}
#[test]
fn series_contact_resistance() {
    let mut d = dark();
    d.layers.truncate(1);
    d.layers[0].thickness_nm = 1000.;
    d.layers[0].srh = None;
    d.scan.end_v = 1e-6;
    d.scan.points = 2;
    let mut last = f64::INFINITY;
    for speed in [1e5, 1e4] {
        let contact = Contact {
            electron_cm_s: speed,
            hole_cm_s: speed,
            barrier_ev: None,
        };
        d.physics = Some(Physics {
            front: Some(contact),
            rear: Some(contact),
            ..Default::default()
        });
        let run = simulate(&d, 1).unwrap();
        let j = run.profile.faces[0].jn_a_m2;
        let expected = -1e-6 * Q * 1e22 / (1e-6 / 0.01 + 2. * KB * 300. / Q / (speed * 0.01));
        assert!((j / expected - 1.).abs() < 0.002, "{j} vs {expected}");
        assert!(j.abs() < last);
        last = j.abs();
    }
    d.physics
        .as_mut()
        .unwrap()
        .front
        .as_mut()
        .unwrap()
        .electron_cm_s = 0.;
    assert!(d.validate().is_err());
}

#[test]
fn optics_mesh_and_reflection() {
    let mut d = diode();
    d.scan.points = 2;
    d.scan.end_v = 0.1;
    let mut count = 0;
    for passes in 0..=2 {
        d.physics = Some(Physics {
            optics: Some(Optics {
                front: 0.2,
                rear: 0.9,
            }),
            adaptive: (passes > 0).then_some(Mesh {
                passes,
                threshold_kt: 1.,
            }),
            ..Default::default()
        });
        d.solver.tightening = 10.;
        let r = simulate(&d, 0).unwrap();
        let t = (-2f64).exp();
        let j =
            Q * 1000. * 650e-9 / HC * 0.8 * (1. - t) * (1. + 0.9 * t) / (1. - 0.18 * t * t) / 10.;
        assert!((r.generated_ma_cm2 - j).abs() < 1e-9);
        let c = &r.profile.cells;
        assert!(c.len() > count);
        count = c.len();
        assert!((c.iter().map(|c| c.width_nm).sum::<f64>() - 1000.).abs() < 1e-8);
        assert!(
            c.iter().rfind(|c| c.layer_index == 0).unwrap().width_nm
                <= 200. / 64. / 2f64.powi(passes as i32) + 1e-10
        );
        assert!(
            r.curve
                .iter()
                .all(|p| p.diagnostics.spread_a_m2 <= 1e-6 * 10. * j)
        );
    }
    d.physics.as_mut().unwrap().optics = Some(Optics {
        front: 1.,
        rear: 1.,
    });
    assert_eq!(simulate(&d, 0).unwrap().generated_ma_cm2, 0.);
}

#[test]
fn statistics_and_charge() {
    let mut d = dark();
    for l in &mut d.layers {
        l.doping_cm3 = 2e19;
        l.material = Some(Material {
            narrowing: Some(Narrowing {
                energy_ev: 0.006,
                reference_cm3: 1e17,
            }),
            ..Default::default()
        });
    }
    d.physics = Some(Physics {
        fermi_dirac: true,
        ..Default::default()
    });
    let r = simulate(&d, 0).unwrap();
    for c in r.profile.cells {
        assert!((c.n_cm3 / 2e19 - 1.).abs() < 1e-9);
        assert!(c.ec_ev < 0. && c.ec_ev - c.ev_ev < 1.12);
        assert_eq!(c.recombination_cm3_s, 0.);
    }
    let capture = Capture {
        donor: false,
        electron_cm3_s: 1e-8,
        hole_cm3_s: 1e-8,
        offset_ev: 0.,
    };
    d.layers[0].material.as_mut().unwrap().right_defect = Some(Sheet {
        density_cm2: 1e10,
        capture,
    });
    assert!(d.validate().is_err());
    d.physics = None;
    let run = simulate(&d, 0).unwrap();
    let sheet = run
        .profile
        .cells
        .iter()
        .map(|c| c.additional_charge_number_cm3 * c.width_nm * 1e-7)
        .sum::<f64>();
    assert!((sheet / 1e10 + 1.).abs() < 1e-6);
    d.layers[0].material = Some(Material {
        defect: Some(Defect {
            density_cm3: 1e12,
            capture: Capture {
                donor: true,
                ..capture
            },
        }),
        ..Default::default()
    });
    for l in &mut d.layers {
        l.doping_cm3 = -1e16
    }
    assert!(simulate(&d, 0).unwrap().profile.cells[0].additional_charge_number_cm3 > 0.);
}

fn ramp(points: usize, ions: bool, adaptive: bool) -> Run {
    let mut d = dark();
    for l in &mut d.layers {
        l.cells = 8
    }
    if ions {
        d.layers[1].material = Some(Material {
            ions: Some(Ion {
                density_cm3: 1e13,
                diffusion_cm2_s: 1e-8,
                sign: 1,
            }),
            ..Default::default()
        });
    }
    d.scan = Scan {
        start_v: 0.,
        end_v: 0.04,
        points,
    };
    d.physics = Some(Physics {
        transient: Some(Time {
            dt_s: 0.008 / (points - 1) as f64,
            reverse: true,
        }),
        adaptive: adaptive.then_some(Mesh {
            passes: 1,
            threshold_kt: 1.,
        }),
        ..Default::default()
    });
    assert!(eqe(&d, 1.).is_err());
    let r = simulate(&d, 2 * points - 2).unwrap();
    assert_eq!(r.curve.len(), points * 2 - 1);
    assert!(r.curve.windows(2).all(|p| p[1].time_s > p[0].time_s));
    assert_eq!(r.curve[points - 1].junction_v, 0.04);
    assert_eq!(r.curve.last().unwrap().junction_v, 0.);
    assert!(r.metrics.pce_pct.is_none());
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for f in &r.profile.faces {
        let j = f.jn_a_m2 + f.jp_a_m2 + f.ionic_a_m2 + f.displacement_a_m2;
        lo = lo.min(j);
        hi = hi.max(j);
    }
    assert!(hi - lo <= 1e-5 * lo.abs().max(1.));
    if ions {
        let mass = r
            .profile
            .cells
            .iter()
            .map(|c| c.width_nm * c.ion_cm3)
            .sum::<f64>();
        assert!((mass / (800. * 1e13) - 1.).abs() < 1e-9);
        assert!(r.profile.cells.iter().any(|c| c.ion_cm3 > 1e13));
        assert!(
            r.profile
                .cells
                .iter()
                .filter(|c| c.layer_index == 1)
                .all(|c| c.ion_cm3 > 0.)
        );
    }
    r
}
#[test]
fn mobile_charge_and_time_convergence() {
    let mut areas = vec![];
    for ions in [false, true] {
        let runs = [9, 17, 33].map(|n| ramp(n, ions, false));
        let rms = |a: &Run, b: &Run| {
            (a.curve
                .iter()
                .zip(b.curve.iter().step_by(2))
                .map(|(v, w)| (v.current_ma_cm2 - w.current_ma_cm2).powi(2))
                .sum::<f64>()
                / a.curve.len() as f64)
                .sqrt()
        };
        let (first, last) = (rms(&runs[0], &runs[1]), rms(&runs[1], &runs[2]));
        let area = runs[2]
            .curve
            .windows(2)
            .map(|p| {
                0.5 * (p[0].current_ma_cm2 + p[1].current_ma_cm2)
                    * (p[1].junction_v - p[0].junction_v)
            })
            .sum::<f64>();
        eprintln!("ions={ions} rms={first:e} {last:e}, area={area:e}");
        assert!(last < first);
        areas.push(area);
    }
    assert_ne!(areas[0], areas[1]);
    ramp(9, true, true);
    let mut d = diode();
    d.physics = Some(Physics {
        transient: Some(Time {
            dt_s: 0.,
            reverse: false,
        }),
        ..Default::default()
    });
    assert!(d.validate().is_err());
}
