use std::io::Read;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // strict is the default; the flag exists so scripts stay explicit.
    let _strict = args.iter().any(|a| a == "--strict");
    args.retain(|a| a != "--strict");

    let mut out_path: Option<String> = None;
    if let Some(i) = args.iter().position(|a| a == "--out") {
        if args.len() <= i + 1 {
            eprintln!("strict error: --out needs a file path | fix: --out result.csv");
            std::process::exit(2);
        }
        out_path = Some(args[i + 1].clone());
        args.drain(i..=i + 1);
    }

    let cmd = args.first().cloned().unwrap_or_else(|| {
        eprintln!("usage: forge eval [--strict] [--out FILE] < script");
        std::process::exit(2);
    });

    let mut script = String::new();
    std::io::stdin()
        .read_to_string(&mut script)
        .expect("read stdin");
    let joined = script
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");

    match cmd.as_str() {
        "eval" => match forge_core::execute(&joined) {
            Ok(out) => match out_path {
                Some(path) => {
                    std::fs::write(&path, out).unwrap_or_else(|e| {
                        eprintln!("strict error: cannot write '{path}': {e} | fix: check the path and permissions");
                        std::process::exit(1);
                    });
                }
                None => print!("{out}"),
            },
            Err(e) => {
                eprintln!("strict error: {e}");
                std::process::exit(1);
            }
        },
        other => {
            eprintln!("unknown command: {other} | fix: use 'eval'");
            std::process::exit(2);
        }
    }
}
