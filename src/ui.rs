use chrono::{Datelike, Local};
use regex::Regex;

use crate::db::commands::{Date, Time};

pub fn get_now_date() -> Date {
    let now = Local::now();
    Date {
        month: now.month(),
        day: now.day(),
    }
}

pub fn parse_date_time(input: &str) -> Result<(Option<Date>, Option<Time>), i32> {
    let re_date_time =
        Regex::new(r"([0-9]{4})-([0-9]{2})-([0-9]{2})T([0-9]{2}):([0-9]{2}):([0-9]{2})").unwrap();
    let re_date = Regex::new(r"([0-9]{4})-([0-9]{2})-([0-9]{2})").unwrap();
    let re_time = Regex::new(r"([0-9]{2}):([0-9]{2}):([0-9]{2})").unwrap();

    if let Some(re_match) = re_date_time.captures(input) {
        let (_, [year_str, month_str, day_str, h_str, m_str, s_str]) = re_match.extract();

        Ok((
            Some(parse_date(year_str, month_str, day_str)?),
            Some(parse_time(h_str, m_str, s_str)?),
        ))
    } else if let Some(re_match) = re_date.captures(input) {
        let (_, [year_str, month_str, day_str]) = re_match.extract();

        Ok((Some(parse_date(year_str, month_str, day_str)?), None))
    } else if let Some(re_match) = re_time.captures(input) {
        let (_, [h_str, m_str, s_str]) = re_match.extract();

        Ok((None, Some(parse_time(h_str, m_str, s_str)?)))
    } else {
        Ok((None, None))
    }
}

fn parse_date(year_str: &str, month_str: &str, day_str: &str) -> Result<Date, i32> {
    let year: i32 = year_str.parse().expect("Programming error.");
    let now = Local::now();
    if year > now.year() {
        println!(
            "Only supported for this year. Please enter date for {}",
            now.year()
        );
        return Err(1);
    }

    let date = Date {
        month: month_str.parse().expect("Programming error."),
        day: day_str.parse().expect("Programming error."),
    };
    if date.month > 12 {
        println!("Month must be smaller than 12. Found: '{}'", date.month);
        return Err(1);
    }
    if date.day > 31 {
        println!("Day must be smaller than 31. Found: '{}'", date.day);
        return Err(1);
    }

    Ok(date)
}

fn parse_time(h_str: &str, m_str: &str, s_str: &str) -> Result<Time, i32> {
    let time = Time {
        hours: h_str.parse().expect("Programming error."),
        minutes: m_str.parse().expect("Programming error."),
        seconds: s_str.parse().expect("Programming error."),
    };

    if time.hours > 24 {
        println!(
            "Hours must be smaller than or equal to 24. Found: '{}'",
            time.hours
        );
        return Err(1);
    }

    if time.minutes > 59 {
        println!(
            "Minutes must be smaller than or equal to 59. Found: '{}'",
            time.minutes
        );
        return Err(1);
    }
    if time.seconds > 59 {
        println!(
            "Seconds must be smaller than or equal to 59. Found: '{}'",
            time.seconds
        );
        return Err(1);
    }

    Ok(time)
}
