use shadowdiff::{shadow, SideEffects};

fn legacy_slugify(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn new_slugify(s: &str) -> String {
    let bug = std::env::var("SHADOWDIFF_DEMO_BUG").is_ok();
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || (bug && c == '!') {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("demo") => {
            let inputs = ["Hello, World!", "Olá Mundo", "a  b   c"];
            let mut total = 0;
            for input in inputs {
                let report = shadow(input, legacy_slugify, new_slugify)
                    .side_effects(SideEffects::DryRun)
                    .run();
                if let Some(w) = report.dry_run_warning() {
                    eprintln!("{w}");
                }
                if report.has_mismatches() {
                    total += report.mismatches().len();
                    println!("input: {input:?} -> legacy: {:?}", report.output());
                    print!("{}", report.render());
                    for fp in report.fingerprints() {
                        println!("  fingerprint: {fp}");
                    }
                } else {
                    println!("input: {input:?} -> parity ok ({:?})", report.output());
                }
            }
            if total > 0 {
                println!("{total} mismatch(es) detected");
                std::process::exit(1);
            }
            println!("all inputs in parity");
        }
        Some("--version") | Some("-V") => {
            println!("shadowdiff {}", env!("CARGO_PKG_VERSION"));
        }
        _ => {
            eprintln!("usage: shadowdiff <demo|--version>");
            std::process::exit(2);
        }
    }
}
