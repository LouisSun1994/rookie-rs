mod config;
mod search;

use std::env;

use config::*;
use search::*;

fn main() {
    let args: Vec<String> = env::args().collect();
    let cfg = match parse(&args[1..]) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };

    match run(&cfg) {
        Ok(true) => std::process::exit(0),
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

// ：讀檔、搜尋、印出結果，回傳「有沒有找到」。讀檔用 std::fs::read_to_string 配 ?
fn run(config: &Config) -> Result<bool, Box<dyn std::error::Error>> {
    let contents = std::fs::read_to_string(&config.path)?;
    let mut b = false;
    for (ln, rs) in search(&config.pattern, &contents, config.ignore_case) {
        if config.line_numbers {
            println!("{ln}:{rs}");
        } else {
            println!("{rs}");
        }

        b = true;
    }
    Ok(b)
}
