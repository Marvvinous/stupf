mod config;
mod db;
mod ui;

use chrono::{Datelike, Local};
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

    /// Stupfing ein at specific time today hh:mm:ss
    #[arg(long, default_value_t = String::new())]
    ein_at: String,

    /// Stop working
    #[arg(short, long, default_value_t = false)]
    aus: bool,

    /// Stupfing out at given time at the day [00:00:00]
    #[arg(long, default_value_t = String::new())]
    aus_at: String,

    /// Set day for which vacation is set in format YYYY-MM-DD
    #[arg(long, default_value_t = String::new())]
    vacation_set: String,

    /// Set day for which holiday is set in format YYYY-MM-DD
    #[arg(long, default_value_t = String::new())]
    holiday_set: String,

    /// Removes vacation-flag for date in format YYYY-MM-DD
    #[arg(long, default_value_t = String::new())]
    rm_vacation: String,

    /// Removes holiday-flag for date in format YYYY-MM-DD
    #[arg(long, default_value_t = String::new())]
    rm_holiday: String,

    /// List all days for which vacation is set
    #[arg(long, default_value_t = false)]
    list_vacation: bool,

    /// List all days which are set as holidays
    #[arg(long, default_value_t = false)]
    list_holidays: bool,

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
    } else if !args.ein_at.is_empty() {
        match ui::parse_date_time(&args.ein_at)? {
            (None, Some(time)) => stupf.ein_at_time(&time)?,
            _ => {
                println!("Please enter time in format [hh:mm:ss]",);
                return Err(1);
            }
        }
    } else if args.aus {
        stupf.aus(None)?;
        let msg = stupf.get_status_message()?;
        println!("{msg}");
    } else if !args.vacation_set.is_empty() {
        match ui::parse_date_time(&args.vacation_set)? {
            (Some(date), None) => stupf.set_vacation(Local::now().year(), date.month, date.day)?,
            _ => {
                println!("Please enter date in format [YYYY-MM-dd]",);
                return Err(1);
            }
        }
    } else if !args.holiday_set.is_empty() {
        match ui::parse_date_time(&args.holiday_set)? {
            (Some(date), None) => stupf.set_holiday(Local::now().year(), date.month, date.day)?,
            _ => {
                println!("Please enter date in format [YYYY-MM-dd]",);
                return Err(1);
            }
        }
    } else if !args.rm_vacation.is_empty() {
        match ui::parse_date_time(&args.rm_vacation)? {
            (Some(date), None) => stupf.rm_vacation(Local::now().year(), date.month, date.day)?,
            _ => {
                println!("Please enter date in format [YYYY-MM-dd]",);
                return Err(1);
            }
        }
    } else if !args.rm_holiday.is_empty() {
        match ui::parse_date_time(&args.rm_holiday)? {
            (Some(date), None) => stupf.rm_holiday(Local::now().year(), date.month, date.day)?,
            _ => {
                println!("Please enter date in format [YYYY-MM-dd]",);
                return Err(1);
            }
        }
    } else if args.list_vacation {
        let msg = stupf.list_vacation_days()?;
        println!("{msg}");
    } else if args.list_holidays {
        let msg = stupf.list_holidays()?;
        println!("{msg}");
    } else if args.show {
        let msg_worked_hours = stupf.list_worked_hours_today()?;
        let msg_status = stupf.get_status_message()?;

        println!("{msg_worked_hours}{msg_status}");
    } else if !args.aus_at.is_empty() {
        match ui::parse_date_time(&args.aus_at)? {
            (Some(date), Some(time)) => stupf.aus(Some((date, time)))?,
            (None, Some(time)) => stupf.aus(Some((ui::get_now_date(), time)))?,
            _ => {
                println!("Please provide date and/or time. [YYYY-MM-ddThh:mm:ss|hh:mm:ss]");
                return Err(1);
            }
        };
    } else {
        println!("You need to either stupf ein or aus");
    }

    Ok(())
}
