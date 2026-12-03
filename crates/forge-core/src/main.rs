use std::io::Read;

fn main() {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| {
        eprintln!("usage: forge eval [--strict] [--out FILE] < script");
        std::process::exit(2);
    });
    let mut script = String::new();
    std::io::stdin().read_to_string(&mut script).expect("read stdin");
    let joined = script.lines().map(str::trim).collect::<Vec<_>>().join(" ");
    match forge_core::parse(&joined) {
        Ok(p) => match cmd.as_str() {
            "eval" => println!("plan: {}", forge_core::plan(&p)),
            other => {
                eprintln!("unknown command: {other} | fix: use `eval`");
                std::process::exit(2);
            }
        },
        Err(e) => {
            eprintln!("strict error: {e}");
            std::process::exit(1);
        }
    }
}
