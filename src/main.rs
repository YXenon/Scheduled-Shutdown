use chrono::{Local, NaiveTime, ParseError};
use serde::Deserialize;
use std::{fs, time::Duration, error::Error, process::Command};

#[derive(Debug, Deserialize)]
struct Config {
    schedule: Schedule,
}

#[derive(Debug, Deserialize)]
struct Schedule {
    start: String,
    shutdown: String,
}

fn load_config() -> Result<Schedule, Box<dyn Error>> {
    let f = fs::read_to_string("config/config.toml")?;
    let config: Config = toml::from_str(&f)?;
    Ok(config.schedule)
}

fn parse_time(value: &str) -> Result<NaiveTime, ParseError> {
    NaiveTime::parse_from_str(value, "%H:%M")
}

fn is_restricted(current: NaiveTime, start: NaiveTime, shutdown: NaiveTime) -> bool {
    if start < shutdown {
        current < start || current >= shutdown
    } else {
        current >= shutdown && current < start
    }
}

fn main() {
    let config = load_config().expect("Failed to load configuration from config.toml file.");
    let start = parse_time(&config.start).expect("Invalid start time format. Use \"HH:MM\"");
    let shutdown =
        parse_time(&config.shutdown).expect("Invalid shutdown time format. Use \"HH:MM\"");

    loop {
        let now = Local::now().time();

        if is_restricted(now, start, shutdown) {
            match Command::new("systemctl")
                .arg("poweroff")
                .output()
            {
                Ok(res) => {
                    println!("{}", String::from_utf8_lossy(&res.stdout));
                    println!("{}", String::from_utf8_lossy(&res.stderr));
                }
                Err(_) => {
                    eprintln!("Shutdown failed!");
                }
            }
        }

        std::thread::sleep(Duration::from_secs(5));
    }
}
