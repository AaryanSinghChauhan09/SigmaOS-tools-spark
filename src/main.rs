//! SigmaOS-tools-spark — SparkRdd CLI over text files/stdin.
//!
//! Commands:
//!   count <file|->                 number of lines
//!   sum <file|->                   sum of integer lines
//!   contains <file|-> <substr>     count lines containing substring
//!   length <file|->                total characters across lines
//!   collect <file|-> [--head N]    emit transformed lines

use std::io::{BufRead, BufReader, Write};
use std::process::ExitCode;
use SigmaOS_tools_spark::SparkRdd;

fn read_lines(path: &str) -> Result<Vec<String>, String> {
    let reader: Box<dyn BufRead> = if path == "-" {
        Box::new(BufReader::new(std::io::stdin()))
    } else {
        let f = std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
        Box::new(BufReader::new(f))
    };
    reader
        .lines()
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: spark count|sum|contains|length|collect <file|-> [args]");
        return ExitCode::from(2);
    }
    let lines = match read_lines(&args[1]) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let rdd = SparkRdd::parallelize(lines);
    match args[0].as_str() {
        "count" => {
            println!("{}", rdd.count());
            ExitCode::SUCCESS
        }
        "sum" => {
            let nums: Vec<i64> = rdd
                .collect()
                .iter()
                .filter_map(|l| l.trim().parse::<i64>().ok())
                .collect();
            let total = SparkRdd::parallelize(nums.clone()).reduce(|a, b| a + b);
            println!("{}", total.unwrap_or(0));
            ExitCode::SUCCESS
        }
        "contains" => {
            let Some(sub) = args.get(2) else {
                eprintln!("usage: spark contains <file|-> <substr>");
                return ExitCode::from(2);
            };
            let n = rdd.filter(|l| l.contains(sub.as_str())).count();
            println!("{n}");
            ExitCode::SUCCESS
        }
        "length" => {
            let total: usize = rdd
                .map(|l| l.chars().count())
                .reduce(|a, b| a + b)
                .unwrap_or(0);
            println!("{total}");
            ExitCode::SUCCESS
        }
        "collect" => {
            let head = args
                .get(2)
                .and_then(|s| s.strip_prefix("--head="))
                .and_then(|s| s.parse::<usize>().ok());
            let out = std::io::stdout();
            let mut w = out.lock();
            for line in rdd.collect().into_iter().take(head.unwrap_or(usize::MAX)) {
                if writeln!(w, "{line}").is_err() {
                    return ExitCode::SUCCESS;
                }
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
