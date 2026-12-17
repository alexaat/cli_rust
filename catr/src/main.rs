use regex::Regex;
use std::error::Error;

fn main() {
    let mut error_code: i32 = 0;
    catr::run(&mut error_code, error_handler);
}

fn error_handler(error: Box<dyn Error>, file: &String) {
    let message = format!("catr: {}: {}", file, error);
    //let re = Regex::new(r" \(os error \d+\)").unwrap();
    //let message = re.replace_all(message.as_str(), "");
    eprintln!("{}", message);
}
