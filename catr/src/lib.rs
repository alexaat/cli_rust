use std::{
    fs,
    io::{self, BufReader, Read},
};

use clap::{ArgGroup, Parser};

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

    print!("{}", read(&config.file));
    *error_code = 0;
}

fn read(paths: &Vec<String>) -> String {
    let mut inputs = vec![];

    for path in paths {
        let mut reader: Box<dyn Read> = if path == "-" {
            Box::new(BufReader::new(io::stdin()))
        } else {
            let file = fs::File::open(path).unwrap();
            Box::new(BufReader::new(file))
        };

        let mut buff = vec![];
        reader.read_to_end(&mut buff).unwrap();
        let input = String::from_utf8_lossy(&buff).into_owned();
        inputs.push(input);
    }
    inputs.join(" ")
}
