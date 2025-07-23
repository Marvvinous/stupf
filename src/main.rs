mod config;
mod db;

use clap::Parser;
use config::{create_cfg_and_data_path, read_config};
use db::{ensure, stupf::Stupf};
use regex::Regex;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Start working
    #[arg(short, long, default_value_t = false)]
    ein: bool,

    /// Stop working
    #[arg(short, long, default_value_t = false)]
    aus: bool,

    /// Stupfing out at given time at the day [00:00:00]
    #[arg(long, default_value_t = String::new())]
    aus_at: String,

    /// Set day for which vacation is set in format YYYY-MM-DD
    #[arg(long, default_value_t = String::new())]
    vacation_set: String,

    /// List all days for which vacation is set
    #[arg(long, default_value_t = false)]
    list_vacation: bool,

    /// List all sessions, worked, today
    #[arg(long, default_value_t = false)]
    show: bool,

    /// Finish current session at end of the day
    #[arg(long, default_value_t = false)]
    finish: bool,
}

fn main() -> Result<(), i32> {
    let args = Args::parse();

    create_cfg_and_data_path()?;
    let config = read_config()?;
    let db = ensure::db_exists(&config.db_folder)?;
    let stupf = Stupf::new(db)?;

    if args.ein && args.aus {
        println!("You cannot stupf ein and aus at the same time");
        return Err(1);
    }
    if args.ein {
        stupf.ein()?;
        let msg = stupf.get_status_message()?;
        println!("{msg}");
    } else if args.aus {
        stupf.aus(None)?;
        let msg = stupf.get_status_message()?;
        println!("{msg}");
    } else if !args.vacation_set.is_empty() {
        let re = Regex::new(r"([0-9]{4})-([0-9]{2})-([0-9]{2})").unwrap();

        let (_, [year_str, month_str, day_str]) = re
            .captures(&args.vacation_set)
            .expect(&format!(
                "String {} did not fit the regex capture. Please enter string in format YYYY-MM-DD",
                args.vacation_set
            ))
            .extract();
        let year: i32 = year_str.parse().expect("Programming error.");
        let month: u32 = month_str.parse().expect("Programming error.");
        let day: u32 = day_str.parse().expect("Programming error.");
        if month > 12 {
            println!("Month must be smaller than 12. Found: '{}'", month);
        }
        if day > 31 {
            println!("Day must be smaller than 31. Found: '{}'", day);
        }
        stupf.set_holiday(year, month, day)?;
    } else if args.list_vacation {
        let msg = stupf.list_vacation_days()?;
        println!("{msg}");
    } else if args.show {
        let msg = stupf.list_worked_hours_today()?;
        println!("{msg}");
    } else {
        println!("You need to either stupf ein or aus");
    }

    Ok(())
}
