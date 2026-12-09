pub struct Config {
    pub pattern: String,
    pub path: String,
    pub ignore_case: bool,  // -i
    pub line_numbers: bool, // -n
}

pub fn parse(args: &[String]) -> Result<Config, String> {
    let cfg = match args {
        [opt_a, opt_b, pat, path] | [pat, path, opt_a, opt_b]
            if opt_a.strip_prefix('-').is_some()
                && opt_b.strip_prefix('-').is_some()
                && opt_a.contains(['i', 'n'])
                && opt_b.contains(['i', 'n']) =>
        {
            Config {
                pattern: pat.to_string(),
                path: path.to_string(),
                ignore_case: opt_a.contains('i') || opt_b.contains('i'),
                line_numbers: opt_a.contains('n') || opt_b.contains('n'),
            }
        }
        [opt, pat, path] | [pat, path, opt]
            if opt.strip_prefix('-').is_some() && opt.contains(['i', 'n']) =>
        {
            Config {
                pattern: pat.to_string(),
                path: path.to_string(),
                ignore_case: opt.contains('i'),
                line_numbers: opt.contains('n'),
            }
        }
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
