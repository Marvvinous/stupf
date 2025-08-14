use chrono::{Datelike, Local, NaiveDate, NaiveTime, TimeDelta};
use regex::Regex;

pub fn parse_date_time(input: &str) -> Result<(Option<NaiveDate>, Option<NaiveTime>), i32> {
    let re_date_time =
        Regex::new(r"([0-9]{4}-[0-9]{2}-[0-9]{2})T([0-9]{2}:[0-9]{2}:[0-9]{2})").unwrap();
    let re_date = Regex::new(r"([0-9]{4}-[0-9]{2}-[0-9]{2})").unwrap();
    let re_time = Regex::new(r"([0-9]{2}:[0-9]{2}:[0-9]{2})").unwrap();

    if let Some(re_match) = re_date_time.captures(input) {
        let (_, [date_str, time_str]) = re_match.extract();

        Ok((Some(parse_date(date_str)?), Some(parse_time(time_str)?)))
    } else if let Some(re_match) = re_date.captures(input) {
        let (_, [date_str]) = re_match.extract();

        Ok((Some(parse_date(date_str)?), None))
    } else if let Some(re_match) = re_time.captures(input) {
        let (_, [time_str]) = re_match.extract();

        Ok((None, Some(parse_time(time_str)?)))
    } else {
        Ok((None, None))
    }
}

pub fn parse_date(date_str: &str) -> Result<NaiveDate, i32> {
    if let Ok(date) = NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
        let now = Local::now();
        if date.year() as i32 > now.year() {
            println!(
                "Only supported for this year. Please enter date for {}",
                now.year()
            );
            return Err(1);
        }
        Ok(date)
    } else {
        println!(
            "Could not parse '{}' as date. Please enter string in format <YYYY-mm-dd>.",
            date_str
        );
        Err(1)
    }
}

pub fn parse_time(time_str: &str) -> Result<NaiveTime, i32> {
    if let Ok(time) = NaiveTime::parse_from_str(time_str, "%H:%M:%S") {
        Ok(time)
    } else {
        println!(
            "Could not parse '{}' as time. Please enter string in format <HH:MM:SS>.",
            time_str
        );
        Err(1)
    }
}

pub fn display_time_delta(time_delta: &TimeDelta) -> String {
    let sign = if time_delta.num_seconds() < 0 {
        "-"
    } else {
        " "
    };
    format!(
        "{}{:02}:{:02}:{:02}",
        sign,
        time_delta.num_hours().abs(),
        time_delta.num_minutes().abs() - time_delta.num_hours().abs() * 60,
        time_delta.num_seconds().abs() - time_delta.num_minutes().abs() * 60,
    )
}
