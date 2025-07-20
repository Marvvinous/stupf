use std::{fs::File, path::PathBuf};

use chrono::{Datelike, Duration, Local, NaiveDate};
use rusqlite::Connection;

use crate::db::commands;

pub fn db_exists(db_folder: &PathBuf) -> Result<commands::DB, i32> {
    let now = Local::now();
    let this_year = now.year();
    let last_year = this_year - 1;

    let mut this_year_db_path = db_folder.clone();
    this_year_db_path.push(format!("{}.db", this_year));
    let this_year_exists = this_year_db_path.exists();

    let mut last_year_db_path = db_folder.clone();
    last_year_db_path.push(format!("{}.db", last_year));
    let last_year_exists = last_year_db_path.exists();

    Ok(if this_year_exists {
        open_db(&this_year_db_path)?
    } else {
        let db = create_db(&this_year_db_path, this_year)?;

        if last_year_exists {
            fill_days(&db, this_year, 1, 1)?
        } else {
            fill_days(&db, this_year, now.month(), now.day())?
        }

        db
    })
}

fn fill_days(db: &commands::DB, year: i32, month: u32, day: u32) -> Result<(), i32> {
    let mut date = NaiveDate::from_ymd_opt(year, month, day).expect("Programmer err creating date");

    while date.year() == year {
        let weekday = date.weekday();
        let is_weekend = weekday.number_from_monday() > 5;

        db.insert_day(
            &commands::Date {
                month: date.month(),
                day: date.day(),
            },
            is_weekend,
        )?;

        date = date + Duration::days(1);
    }

    Ok(())
}

fn create_db(db_path: &PathBuf, this_year: i32) -> Result<commands::DB, i32> {
    {
        let file_r = File::create_new(db_path);
        if file_r.is_err() {
            println!("DB file could not be created at '{:?}'.", db_path);
            return Err(1);
        }
    }

    let db = open_db(&db_path)?;

    db.create_meta_table()?;
    db.create_days_table()?;
    db.create_worked_hours_table()?;
    db.create_date_days_idx()?;
    db.create_date_worked_hours_idx()?;

    db.insert_meta(commands::Meta {
        year: this_year,
        new_vacation_day: 30,
        h_daily: 7,
        m_daily: 54,
        s_daily: 0,
        vacation_last_year: 0,
        h_last_year: 0,
        m_last_year: 0,
        s_last_year: 0,
    })?;

    Ok(db)
}

fn open_db(db_path: &PathBuf) -> Result<commands::DB, i32> {
    let connection = Connection::open(db_path);
    if connection.is_err() {
        println!("Database could not be opened, at '{:?}'", db_path);
        return Err(1);
    }
    let connection = connection.unwrap();

    Ok(commands::DB { connection })
}
