use clap::{ArgGroup, Parser};
use regex::Regex;
use std::error::Error;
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

    let mut line_counter = 1;
    for file in &config.file {
        match get_reader(&file) {
            Ok(mut readable) => match read(&mut readable) {
                Ok(text) => {
                    print_lines(&text, &config, &mut line_counter);
                }
                Err(e) => {
                    let message = format!("catr: {}: {}", file, e);
                    //let re = Regex::new(r" \(os error \d+\)").unwrap();
                    //let message = re.replace_all(message.as_str(), "");
                    eprintln!("{}", message);
                }
            },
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

fn get_reader(file: &String) -> Result<Box<dyn Read>, Box<dyn Error>> {
    if file == "-" {
        Ok(Box::new(BufReader::new(io::stdin())))
    } else {
        let file = fs::File::open(file)?;
        Ok(Box::new(BufReader::new(file)))
    }
}

fn read(readable: &mut Box<dyn Read>) -> Result<String, Box<dyn Error>> {
    let mut bytes = vec![];
    readable.read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn print_lines(text: &String, config: &Config, line_counter: &mut i32) {
    for line in text.lines() {
        if config.number {
            println!("{:>6}\t{}", line_counter, line);
            *line_counter += 1;
        } else if config.number_nonblank {
            if !line.is_empty() {
                println!("{:>6}\t{}", line_counter, line);
                *line_counter += 1;
            } else {
                println!();
            }
        } else {
            println!("{}", line);
        }
    }
}
