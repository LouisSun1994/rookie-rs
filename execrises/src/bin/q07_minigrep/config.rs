pub struct Config {
    pub pattern: String,
    pub path: String,
    pub ignore_case: bool,  // -i
    pub line_numbers: bool, // -n
}

fn is_opt(arg: &str) -> bool {
    matches!(arg, "-i" | "-n" | "-in" | "-ni")
}

pub fn parse(args: &[String]) -> Result<Config, String> {
    let cfg = match args {
        [opt_a, opt_b, pat, path] | [pat, path, opt_a, opt_b] if is_opt(opt_a) && is_opt(opt_b) => {
            Config {
                pattern: pat.to_string(),
                path: path.to_string(),
                ignore_case: opt_a.contains('i') || opt_b.contains('i'),
                line_numbers: opt_a.contains('n') || opt_b.contains('n'),
            }
        }
        [opt, pat, path] | [pat, path, opt] if is_opt(opt) => Config {
            pattern: pat.to_string(),
            path: path.to_string(),
            ignore_case: opt.contains('i'),
            line_numbers: opt.contains('n'),
        },
        [pat, path] => Config {
            pattern: pat.to_string(),
            path: path.to_string(),
            ignore_case: false,
            line_numbers: false,
        },
        _ => {
            return Err(String::from(
                "Usage: minigrep <-i|-n> <-n|-i> <pattern> <path>\nUsage: minigrep <-i|-n|-ni|-in> <pattern> <path>\nUsage: minigrep <pattern> <path>",
            ));
        }
    };

    Ok(cfg)
}
