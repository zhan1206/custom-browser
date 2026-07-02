// Console API - JavaScript console.log, console.error, etc.

/// Console API implementation
pub struct Console;

impl Console {
    pub fn log(message: &str) {
        println!("[JS Console] {}", message);
    }

    pub fn warn(message: &str) {
        eprintln!("[JS Warning] {}", message);
    }

    pub fn error(message: &str) {
        eprintln!("[JS Error] {}", message);
    }

    pub fn info(message: &str) {
        println!("[JS Info] {}", message);
    }

    pub fn debug(message: &str) {
        println!("[JS Debug] {}", message);
    }
}
