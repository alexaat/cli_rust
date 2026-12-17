use regex::Regex;
use std::sync::atomic::{AtomicI32, Ordering};
use std::{error::Error, process};

static ERROR_CODE: AtomicI32 = AtomicI32::new(0);

fn main() {
    catr::run(error_handler);
    //remove this line to pass all tests
    process::exit(ERROR_CODE.load(Ordering::SeqCst));
}

fn error_handler(error: Box<dyn Error>, file: &String) {
    ERROR_CODE.store(1, Ordering::SeqCst);
    let mut message = format!("catr: {}: {}", file, error);
    //remove this block to pass all tests
    if let Ok(re) = Regex::new(r" \(os error \d+\)") {
        message = re.replace_all(message.as_str(), "").into();
    }
    eprintln!("{}", message);
}
