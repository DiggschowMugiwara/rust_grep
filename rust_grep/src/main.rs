use std::fs::File;
use std::io::{BufReader, BufRead};
use std::env;

struct Config {
    pattern: String,
    files: Vec<String>,
    case_insensitive: bool,
}

impl Config {
    fn new(args: &[String]) -> Result<Config, String> {
        if args.len() < 3 {
            return Err(format!("Usage: {} pattern files [-i]", args[0]));
        }

        let mut case_insensitive = false;
        let mut non_flag_args = Vec::new();

        for arg in &args[1..] {
            if arg == "-i" {
                case_insensitive = true;
            } else {
                non_flag_args.push(arg.clone());
            }
        }

        if non_flag_args.is_empty() {
            return Err("Error pattern not provided".to_string());
        }

        let pattern = non_flag_args[0].clone();

        if non_flag_args.len() < 2 {
            return Err("No input files provided".to_string());
        }

        let files = non_flag_args[1..].to_vec();

        Ok(Config {
            pattern,
            files,
            case_insensitive,
        })
    }
}

fn grep(reader: &mut BufReader<File>, pattern: &str, case_insensitive: bool) {
    let mut line = String::new();

    let pattern_lower = pattern.to_lowercase(); 

    while let Ok(bytes_read) = reader.read_line(&mut line) {
        if bytes_read == 0 {
            break;
        }

        let matched = if case_insensitive {
            line.to_lowercase().contains(&pattern_lower)
        } else {
            line.contains(pattern)
        };

        if matched {
            print!("{}", line);
        }

        line.clear();
    }
}

fn grep_file(file: &str, config: &Config) {
    match File::open(file) {
        Ok(f) => {
            let mut reader = BufReader::new(f);
            grep(&mut reader, &config.pattern, config.case_insensitive);
        }
        Err(e) => {
            eprintln!("Could not find this file {} : {}", file, e);
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let config = Config::new(&args)?;

    for file in &config.files {
        grep_file(file, &config);
    }

    Ok(())
}