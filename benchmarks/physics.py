"""PH-001 independent checks using only the validated input and observable output."""

import math

H = 6.62607015e-34
C = 299792458.0
K = 1.380649e-23
Q = 1.602176634e-19


def photon(b):
    return Q * b["power_w_m2"] * b["wavelength_nm"] * 1e-9 / (H * C) / 10


def step_current(gap, bins):
    return math.fsum(
        photon(b) for b in bins if H * C >= Q * gap * b["wavelength_nm"] * 1e-9
    )


def j0(gap, temperature):
    a = Q * gap / (K * temperature)
    if a < 20:
        raise ValueError("outside the PH-001 series range")
    integral = math.fsum(
        math.exp(-a * n) * (a * a / n + 2 * a / n**2 + 2 / n**3) for n in range(1, 9)
    )
    return 2 * math.pi * Q * (K * temperature) ** 3 / (H**3 * C**2) * integral


def absorbed(device):
    def depth(i):
        return math.fsum(
            region["absorption_cm1"][i] * region["thickness_nm"] * 1e-7
            for region in device["layers"]
        )

    return math.fsum(
        -math.expm1(-depth(i)) * photon(b) for i, b in enumerate(device["spectrum"])
    )


def check_balance(run):
    """Profile selected at Vj=0. Do not identify it with terminal short circuit."""
    p = run["profile"]
    point = run["curve"][p["index"]]
    if point["junction_v"] != 0:
        raise ValueError("expected zero junction voltage")
    faces = p["faces"]
    deltas = []
    generation = []
    loss = []
    for i, cell in enumerate(p["cells"]):
        dx = cell["width_nm"] * 1e-9
        g = Q * cell["generation_cm3_s"] * 1e6 * dx
        r = Q * cell["recombination_cm3_s"] * 1e6 * dx
        generation.append(g)
        loss.append(r)
        deltas.extend(
            [
                faces[i + 1]["jn_a_m2"] - faces[i]["jn_a_m2"] - (r - g),
                faces[i + 1]["jp_a_m2"] - faces[i]["jp_a_m2"] + (r - g),
            ]
        )
    wrong_contact = faces[-1]["jn_a_m2"] + faces[0]["jp_a_m2"]
    net = math.fsum(generation) - math.fsum(loss) + wrong_contact
    currents = [f["jn_a_m2"] + f["jp_a_m2"] for f in faces]
    voltages = [v["voltage_v"] for v in run["curve"]]
    return dict(
        continuity_a_m2=max(map(abs, deltas)),
        spread_a_m2=max(currents) - min(currents),
        closure_a_m2=abs(net - 10 * point["current_ma_cm2"]),
        net_recomb_ma_cm2=math.fsum(loss) / 10,
        contact_term_ma_cm2=wrong_contact / 10,
        v_at_zero_vj=point["voltage_v"],
        short_bracket=min(voltages) <= 0 <= max(voltages),
    )


def diagnose(run, gap, unfiltered):
    d = run["device"]
    jstep = step_current(gap, unfiltered)
    jabs = absorbed(d)
    temp = d["temperature_k"]
    vr = K * temp / Q * math.log1p(10 * jstep / j0(gap, temp))
    return dict(
        step_ma_cm2=jstep,
        voc_step_v=vr,
        absorbed_ma_cm2=jabs,
        absorption_error_ma_cm2=abs(jabs - run["generated_ma_cm2"]),
        **check_balance(run),
    )
