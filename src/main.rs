use solarx::{Device, eqe, simulate};
use std::io::Read;

fn read(path: &str) -> Result<Device, String> {
    let mut input = String::new();
    let reader: Box<dyn Read> = if path == "-" {
        Box::new(std::io::stdin())
    } else {
        Box::new(std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?)
    };
    reader
        .take(1048577)
        .read_to_string(&mut input)
        .map_err(|e| e.to_string())?;
    Device::parse(&input).map_err(|e| format!("{path}: {e}"))
}

fn execute() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_default();
    if cmd.is_empty() || cmd == "--help" {
        println!(
            "solarx run|check|eqe|csv <file.yaml|file.json|-> [profile index or EQE probe W/m²]\nsolarx batch <workers> <file>..."
        );
        return Ok(());
    }
    if cmd == "batch" {
        let threads = args
            .next()
            .and_then(|v| v.parse::<usize>().ok())
            .ok_or("batch needs a worker count")?;
        let cases = args.map(|p| read(&p)).collect::<Result<Vec<_>, _>>()?;
        let rows = solarx::batch(&cases, threads)?;
        println!(
            "{}",
            serde_json::to_string(&rows).map_err(|e| e.to_string())?
        );
        if rows.iter().any(|row| row.error.is_some()) {
            return Err("one or more batch cases failed".into());
        }
        return Ok(());
    }
    let device = read(&args.next().ok_or("expected device path")?)?;
    let option = args.next();
    if args.next().is_some() {
        return Err("unexpected trailing arguments".into());
    }
    let json = match cmd.as_str() {
        "run" | "csv" => {
            let index = option
                .as_deref()
                .unwrap_or("0")
                .parse()
                .map_err(|_| "invalid profile index")?;
            let run = simulate(&device, index)?;
            if cmd == "csv" {
                let dynamic = device.physics.and_then(|p| p.transient).is_some();
                println!(
                    "{}voltage_v,current_ma_cm2,power_mw_cm2,junction_v,spread_a_m2",
                    if dynamic { "time_s," } else { "" }
                );
                for p in run.curve {
                    if let Some(t) = p.time_s {
                        print!("{t},")
                    }
                    println!(
                        "{},{},{},{},{}",
                        p.voltage_v,
                        p.current_ma_cm2,
                        p.power_mw_cm2,
                        p.junction_v,
                        p.diagnostics.spread_a_m2
                    );
                }
                return Ok(());
            }
            serde_json::to_string(&run)
        }
        "eqe" => serde_json::to_string(&eqe(
            &device,
            option
                .as_deref()
                .unwrap_or("1")
                .parse()
                .map_err(|_| "invalid probe")?,
        )?),
        "check" if option.is_none() => serde_json::to_string_pretty(&device),
        _ => return Err("invalid command, see solarx --help".into()),
    }
    .map_err(|e| e.to_string())?;
    println!("{json}");
    Ok(())
}

fn main() -> std::process::ExitCode {
    match execute() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("solarx: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
