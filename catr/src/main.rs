use regex::Regex;
use std::{error::Error, process};

static mut ERROR_CODE: i32 = 0;

fn main() {
    catr::run(error_handler);
    unsafe {
        process::exit(ERROR_CODE);
    }
}

fn error_handler(error: Box<dyn Error>, file: &String) {
    let message = format!("catr: {}: {}", file, error);
    unsafe {
        ERROR_CODE = 1;
    }
    let re = Regex::new(r" \(os error \d+\)").unwrap();
    let message = re.replace_all(message.as_str(), "");
    eprintln!("{}", message);
}
