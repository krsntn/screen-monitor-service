use chrono::Local;

pub fn log(msg: &str) {
    println!("{} {}", Local::now().format("%Y-%m-%d %H:%M:%S%.3f"), msg);
}

pub fn error(msg: &str, err: &dyn std::fmt::Display) {
    eprintln!(
        "{} {} Error: {}",
        Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
        msg,
        err
    );
}
