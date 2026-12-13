//! Repo chores, run through `cargo xtask <command>` (see `.cargo/config.toml`).
//!
//!   cargo new-day 3              # scaffold day 3 in the latest year's crate
//!   cargo new-day 3 --year 2027  # scaffold in (or create) the 2027 crate

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const DAY_TEMPLATE: &str = r#"fn part1(input: &str) -> usize {
    todo!()
}

fn part2(input: &str) -> usize {
    todo!()
}

common::main!(part1, part2);

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
"#;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("new-day") => new_day(&args[1..]),
        _ => Err("usage: cargo xtask new-day <day> [--year <year>]".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn new_day(args: &[String]) -> Result<(), String> {
    let mut day: Option<u8> = None;
    let mut year: Option<u16> = None;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--year" | "-y" => {
                let v = it.next().ok_or("--year needs a value")?;
                year = Some(v.parse().map_err(|_| format!("bad year `{v}`"))?);
            }
            v => day = Some(v.parse().map_err(|_| format!("bad day `{v}`"))?),
        }
    }
    let day = day.ok_or("missing day number")?;
    if !(1..=25).contains(&day) {
        return Err(format!("day must be 1-25, got {day}"));
    }

    let root = workspace_root();
    let year = match year {
        Some(y) => y,
        None => latest_year(&root).ok_or("no year crate found; pass --year")?,
    };
    let crate_dir = root.join(year.to_string());
    if !crate_dir.exists() {
        create_year_crate(&crate_dir, year)?;
    }

    let bin = crate_dir.join(format!("src/bin/day{day:02}.rs"));
    if bin.exists() {
        return Err(format!("{} already exists", bin.display()));
    }
    write(&bin, DAY_TEMPLATE)?;

    let input = crate_dir.join(format!("input/day{day:02}.txt"));
    if !input.exists() {
        write(&input, "")?;
    }

    println!("created {}", rel(&root, &bin));
    println!("created {} (paste your puzzle input here)", rel(&root, &input));
    println!("run it:  cargo run -p aoc{year} --bin day{day:02}");
    println!("test it: cargo test -p aoc{year} --bin day{day:02}");
    Ok(())
}

/// The highest-numbered `20xx` directory in the workspace.
fn latest_year(root: &Path) -> Option<u16> {
    fs::read_dir(root)
        .ok()?
        .filter_map(|e| e.ok()?.file_name().to_str()?.parse::<u16>().ok())
        .filter(|y| (2000..3000).contains(y))
        .max()
}

fn create_year_crate(dir: &Path, year: u16) -> Result<(), String> {
    let manifest = format!(
        "[package]\nname = \"aoc{year}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
         [dependencies]\ncommon = {{ path = \"../common\" }}\n"
    );
    write(&dir.join("Cargo.toml"), &manifest)
}

fn write(path: &Path, contents: &str) -> Result<(), String> {
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(path, contents).map_err(|e| format!("writing {}: {e}", path.display()))
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).display().to_string()
}
