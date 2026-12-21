use solarx::*;
fn films() -> Device {
    Device::parse(include_str!("../examples/films.yaml")).unwrap()
}
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} vs {b}");
}
#[test]
fn fresnel_and_matching() {
    let mut d = films();
    for l in &mut d.layers {
        l.absorption_cm1.fill(0.);
        l.index_n.as_mut().unwrap().fill(1.);
    }
    let media = d.physics.as_mut().unwrap().coherent.as_mut().unwrap();
    media.exit_n = 1.;
    let r = simulate(&d, 0).unwrap();
    close(r.optical[0].transmittance, 1., 1e-12);
    d.physics
        .as_mut()
        .unwrap()
        .coherent
        .as_mut()
        .unwrap()
        .exit_n = 4.;
    close(simulate(&d, 0).unwrap().optical[1].reflectance, 0.36, 1e-12);
    d.layers[0].index_n.as_mut().unwrap().fill(2.);
    d.layers[1].index_n.as_mut().unwrap().fill(4.);
    let r = simulate(&d, 0).unwrap();
    close(r.optical[1].reflectance, 0., 1e-12);
    close(r.optical[1].transmittance, 1., 1e-12);
    assert!(r.optical[0].reflectance > 0.01);
}
#[test]
fn conservation_mesh_and_opaque() {
    let mut d = films();
    let reference = simulate(&d, 0).unwrap();
    for k in [1, 2, 4, 0] {
        if k == 0 {
            d.physics.as_mut().unwrap().adaptive = Some(Mesh {
                passes: 2,
                threshold_kt: 1.,
            });
        } else {
            for l in &mut d.layers {
                l.cells = 64 * k;
            }
        }
        let r = simulate(&d, 0).unwrap();
        let mut current = 0.;
        for (b, o) in d.spectrum.iter().zip(&r.optical) {
            close(
                o.reflectance + o.transmittance + o.parasitic_absorption + o.active_absorption,
                1.,
                1e-9,
            );
            close(o.layer_absorption[0], o.parasitic_absorption, 1e-12);
            current += Q * b.power_w_m2 * b.wavelength_nm * 1e-9 / HC * o.active_absorption / 10.;
        }
        close(r.generated_ma_cm2, current, 1e-8);
        close(r.generated_ma_cm2, reference.generated_ma_cm2, 1e-8);
    }
    d.layers[0].absorption_cm1.fill(1e9);
    let r = simulate(&d, 0).unwrap();
    close(r.generated_ma_cm2, 0., 1e-8);
    assert!(r.optical[0].parasitic_absorption > 0.);
}
#[test]
fn active_and_parasitic_response() {
    let mut d = films();
    for coherent in [true, false] {
        if !coherent {
            for l in &mut d.layers {
                l.index_n = None;
            }
            d.physics = Some(Physics {
                optics: Some(Optics {
                    front: 0.08,
                    rear: 0.6,
                }),
                ..Default::default()
            });
        }
        d.layers[1].parasitic = false;
        let r = simulate(&d, 0).unwrap();
        for (v, b) in eqe(&d, 1.).unwrap().iter().zip(&r.optical) {
            close(v.iqe.unwrap() * b.active_absorption, v.eqe, 1e-10);
            assert!(v.eqe > 0. && v.eqe < 1.);
            close(v.optics.reflectance, b.reflectance, 1e-12);
        }
        d.layers[1].parasitic = true;
        assert!(
            eqe(&d, 1.)
                .unwrap()
                .iter()
                .all(|x| x.iqe.is_none() && x.eqe.abs() < 1e-12)
        );
    }
}
#[test]
fn wkb_transfer() {
    let mut d = films();
    let expected = simulate(&d, 0).unwrap();
    let m = d.layers[0].material.as_mut().unwrap();
    m.right_tunnel = None;
    let slow = simulate(&d, 0).unwrap();
    assert!((slow.curve[0].current_ma_cm2 - expected.curve[0].current_ma_cm2).abs() > 1e-6);
    let s = |mu: f64, e: f64| 1e5 + 1e7 * (-10.24633445 * (mu * e).sqrt()).exp();
    d.layers[0].material.as_mut().unwrap().right_emission = Some(Transfer {
        electron_cm_s: s(0.3, 0.2),
        hole_cm_s: s(0.5, 0.4),
    });
    for (a, b) in simulate(&d, 0).unwrap().curve.iter().zip(expected.curve) {
        close(
            a.current_ma_cm2,
            b.current_ma_cm2,
            1e-9 + 1e-8 * b.current_ma_cm2.abs(),
        );
    }
}
#[test]
fn malformed_optics_and_barriers() {
    let mut d = films();
    d.layers[0].index_n.as_mut().unwrap().pop();
    assert!(d.validate().is_err());
    let mut d = films();
    d.physics.as_mut().unwrap().optics = Some(Optics {
        front: 0.,
        rear: 0.,
    });
    assert!(d.validate().is_err());
    let mut d = films();
    d.layers[1].material = d.layers[0].material;
    assert!(d.validate().is_err());
    let mut d = films();
    d.layers[0]
        .material
        .as_mut()
        .unwrap()
        .right_tunnel
        .as_mut()
        .unwrap()
        .electron_mass_ratio = -1.;
    assert!(d.validate().is_err());
    let mut d = films();
    d.layers[0].material.as_mut().unwrap().right_emission = None;
    assert!(d.validate().is_err());
}

#[test]
fn lossless_overcoat_preserves_mesh() {
    let mut d = films();
    for l in &mut d.layers {
        l.absorption_cm1.fill(0.);
        l.index_n.as_mut().unwrap().fill(4.);
    }
    let cfg = d.physics.as_mut().unwrap();
    cfg.coherent.as_mut().unwrap().exit_n = 4.;
    cfg.coating = Some(Coating {
        index_n: 2.,
        thickness_nm: 75.,
    });
    let run = simulate(&d, 0).unwrap();
    close(run.optical[1].reflectance, 0., 1e-12);
    close(run.optical[1].transmittance, 1., 1e-12);
    assert_eq!(run.profile.cells.len(), 128);
    d.physics.as_mut().unwrap().coherent = None;
    assert!(d.validate().is_err());
}
