#[allow(dead_code, clippy::all)]
mod routes {
    include!(concat!(env!("OUT_DIR"), "/routes.rs"));
}

use std::process::ExitCode;
use std::time::{Duration, Instant};

const DEFAULT_SIZES: [usize; 3] = [10, 100, 1000];
const DEFAULT_RUNS: usize = 7;
const GATED_SIZE: usize = 1000;

struct Options {
    sizes: Vec<usize>,
    runs: usize,
    max_finish_ms: Option<f64>,
}

struct Row {
    shape: &'static str,
    routes: usize,
    finish_ms: f64,
    document_ms: f64,
}

fn parse() -> Result<Options, String> {
    parse_from(std::env::args().skip(1))
}

fn parse_from(arguments: impl IntoIterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        sizes: DEFAULT_SIZES.to_vec(),
        runs: DEFAULT_RUNS,
        max_finish_ms: None,
    };
    let mut args = arguments.into_iter();
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--sizes" => {
                options.sizes = value
                    .split(',')
                    .map(|size| size.parse::<usize>().map_err(|e| format!("{size}: {e}")))
                    .collect::<Result<_, _>>()?;
            }
            "--runs" => options.runs = value.parse().map_err(|e| format!("{value}: {e}"))?,
            "--max-finish-ms" => {
                options.max_finish_ms = Some(value.parse().map_err(|e| format!("{value}: {e}"))?);
            }
            _ => return Err(format!("unknown flag {flag}")),
        }
    }
    if options.runs == 0
        || options
            .sizes
            .iter()
            .any(|&size| size == 0 || size > GATED_SIZE)
    {
        return Err(format!(
            "--runs must be at least 1 and each size 1 to {GATED_SIZE}"
        ));
    }
    if options.max_finish_ms.is_some() && !options.sizes.contains(&GATED_SIZE) {
        return Err(format!(
            "--max-finish-ms checks finish() at {GATED_SIZE} routes, so --sizes must include {GATED_SIZE}"
        ));
    }
    Ok(options)
}

fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e3
}

fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

fn measure(routes: usize, nested: bool, runs: usize) -> Row {
    let mut finish = Vec::with_capacity(runs);
    let mut document = Vec::with_capacity(runs);
    for _ in 0..runs {
        let api = routes::build(routes, nested);
        let started = Instant::now();
        let doc = api.document();
        document.push(millis(started.elapsed()));
        drop(doc);
        drop(api);
        let api = routes::build(routes, nested);
        let started = Instant::now();
        let router = api.finish(());
        finish.push(millis(started.elapsed()));
        drop(router);
    }
    Row {
        shape: if nested { "nested" } else { "flat" },
        routes,
        finish_ms: median(finish),
        document_ms: median(document),
    }
}

fn main() -> ExitCode {
    let options = match parse() {
        Ok(options) => options,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    println!("shape  routes  finish_ms  document_ms");
    let mut rows = Vec::new();
    for nested in [false, true] {
        for &routes in &options.sizes {
            let row = measure(routes, nested, options.runs);
            println!(
                "{:<6} {:>6} {:>10.2} {:>12.2}",
                row.shape, row.routes, row.finish_ms, row.document_ms
            );
            rows.push(row);
        }
    }
    let Some(limit) = options.max_finish_ms else {
        return ExitCode::SUCCESS;
    };
    let over: Vec<&Row> = rows
        .iter()
        .filter(|row| row.routes == GATED_SIZE && row.finish_ms >= limit)
        .collect();
    for row in &over {
        eprintln!(
            "FAIL: finish() at {} {} routes took {:.0} ms, limit {limit:.0} ms",
            row.routes, row.shape, row.finish_ms
        );
    }
    if over.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(arguments: &[&str]) -> Result<Options, String> {
        parse_from(arguments.iter().map(|argument| argument.to_string()))
    }

    #[test]
    fn a_limit_without_the_gated_size_is_rejected() {
        let error = parsed(&["--sizes", "10,100", "--max-finish-ms", "2000"]).err();
        assert_eq!(
            error.as_deref(),
            Some("--max-finish-ms checks finish() at 1000 routes, so --sizes must include 1000")
        );
    }

    #[test]
    fn a_limit_with_the_gated_size_is_accepted() {
        let options = parsed(&["--sizes", "10,1000", "--max-finish-ms", "2000"]).unwrap();
        assert_eq!(options.max_finish_ms, Some(2000.0));
    }

    #[test]
    fn sizes_without_a_limit_are_accepted() {
        assert!(parsed(&["--sizes", "10,100"]).is_ok());
    }
}
