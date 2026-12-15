use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

const USAGE: &str = "usage: csvq <input.csv> --out <output.csv>";

struct Args {
    input: PathBuf,
    output: PathBuf,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match run(&args) {
        Ok(()) => {}
        Err(message) => {
            eprintln!("csvq: {message}");
            eprintln!("{USAGE}");
            process::exit(2);
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{USAGE}");
        return Ok(());
    }
    let parsed = parse_args(args)?;
    let text = fs::read_to_string(&parsed.input)
        .map_err(|err| format!("read {}: {err}", parsed.input.display()))?;
    let fixed = csvq::requote(&text).map_err(|err| err.to_string())?;
    fs::write(&parsed.output, fixed)
        .map_err(|err| format!("write {}: {err}", parsed.output.display()))?;
    Ok(())
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut input = None;
    let mut output = None;
    let mut index = 1usize;
    while index < args.len() {
        match args[index].as_str() {
            "--out" => {
                index += 1;
                let value = args.get(index).ok_or("--out needs a path")?;
                output = Some(PathBuf::from(value));
            }
            value if value.starts_with('-') => return Err(format!("unknown option {value}")),
            value => {
                if input.is_some() {
                    return Err("only one input file is supported".to_string());
                }
                input = Some(PathBuf::from(value));
            }
        }
        index += 1;
    }
    let input = input.ok_or("missing input csv")?;
    let output = output.ok_or("missing --out path")?;
    Ok(Args { input, output })
}
