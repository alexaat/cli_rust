use clap::{ArgGroup, Parser};
use regex::Regex;
use std::{
    fs,
    io::{self, BufReader, Read},
};

#[derive(Parser, Debug)]
#[command(version, about = "Concatenate FILE(s) to standard output.", long_about = None)]
#[command(group(
    ArgGroup::new("mode")
        .args(["number", "number_nonblank"])
        .multiple(false)
))]
struct Config {
    #[arg(value_name = "FILE", default_value = "-")]
    file: Vec<String>,
    ///number all output lines (cannot be used with --number_nonblank|-b)
    #[arg(short, long)]
    number: bool,
    ///number nonempty output lines (cannot be used with --number|-n)
    #[arg(short = 'b', long)]
    number_nonblank: bool,
}

pub fn run(error_code: &mut i32) {
    let config = Config::parse();

    let mut line_conter = 1;
    for file in &config.file {
        match get_reader(&file) {
            Ok(mut readable) => {
                if let Err(e) = print_readable(&mut readable, &config, &mut line_conter) {
                    let message = format!("catr: {}: {}", file, e);
                    //let re = Regex::new(r" \(os error \d+\)").unwrap();
                    //let message = re.replace_all(message.as_str(), "");
                    eprintln!("{}", message);
                }
            }
            Err(e) => {
                let message = format!("catr: {}: {}", file, e);
                //let re = Regex::new(r" \(os error \d+\)").unwrap();
                //let message = re.replace_all(message.as_str(), "");
                eprintln!("{}", message);
            }
        }
    }
    *error_code = 0;
}

fn get_reader(file: &String) -> Result<Box<dyn Read>, Box<dyn std::error::Error>> {
    if file == "-" {
        Ok(Box::new(BufReader::new(io::stdin())))
    } else {
        let file = fs::File::open(file)?;
        Ok(Box::new(BufReader::new(file)))
    }
}

fn print_readable(
    readable: &mut Box<dyn Read>,
    config: &Config,
    line_conter: &mut i32,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = vec![];
    readable.read_to_end(&mut bytes)?;
    let data = String::from_utf8_lossy(&bytes).into_owned();
    for line in data.lines() {
        if config.number {
            println!("{:>6}\t{}", line_conter, line);
            *line_conter += 1;
        } else if config.number_nonblank {
            if !line.is_empty() {
                println!("{:>6}\t{}", line_conter, line);
                *line_conter += 1;
            } else {
                println!();
            }
        } else {
            println!("{}", line);
        }
    }

    Ok(())
}
