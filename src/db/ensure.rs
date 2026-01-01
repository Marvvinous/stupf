use std::{fs::File, path::PathBuf};

use chrono::{Datelike, Days, Duration, Local, NaiveDate, TimeDelta};
use rusqlite::Connection;

use crate::{db::commands, ui};

pub fn db_exists(db_folder: &PathBuf) -> Result<commands::DB, i32> {
    let today = Local::now().date_naive();
    let this_year = today.year();
    let last_year = this_year - 1;

    let mut this_year_db_path = db_folder.clone();
    this_year_db_path.push(format!("{}.db", this_year));
    let this_year_exists = this_year_db_path.exists();

    let mut last_year_db_path = db_folder.clone();
    last_year_db_path.push(format!("{}.db", last_year));
    let last_year_exists = last_year_db_path.exists();

    Ok(if this_year_exists {
        open_db(&this_year_db_path, this_year)?
    } else {
        let db = create_db(&this_year_db_path, this_year)?;

        if last_year_exists {
            println!("Database for {} found. Calculating old data", last_year);
            let last_year_db = open_db(&last_year_db_path, last_year)?;

            // calculate overtime from last year
            let meta = last_year_db.get_meta()?;
            let worked = get_worked_hours(&last_year_db)?;
            let due = get_total_due_hours(&last_year_db, &meta)?;
            let hours = worked - due;

            // set remaining vacation
            let remaining_vacatoin = get_remaining_vacation(&last_year_db, &meta)?;
            println!("Remaining vacation from last year: {}", remaining_vacatoin);
            db.set_meta_vacation_last_year(remaining_vacatoin)?;
            // set bonus hours
            let (h, m, s) = ui::time_delta_to_hms(&hours);
            println!("Overtime from last year: {:02}:{:02}:{:02}", h, m, s);
            db.set_meta_bonus_hours(h, m, s)?;

            fill_days(&db, &NaiveDate::from_ymd_opt(this_year, 1, 1).unwrap())?
        } else {
            println!(
                "Database for {} not found. Crating data from {:?}",
                last_year, today
            );
            fill_days(&db, &today)?
        }

        db
    })
}

fn get_worked_hours(db: &commands::DB) -> Result<TimeDelta, i32> {
    let hours = db.get_completed_sessions()?;
    let total = hours
        .iter()
        .map(|s| s.end.expect("Session::end must exist.") - s.start)
        .sum();

    Ok(total)
}

fn get_total_due_hours(db: &commands::DB, meta: &commands::Meta) -> Result<TimeDelta, i32> {
    let due_days = db.get_work_days()?;
    let n_due_days = due_days.iter().count() as u32;

    Ok(Duration::hours((meta.h_daily * n_due_days) as i64)
        + Duration::minutes((meta.m_daily * n_due_days) as i64)
        + Duration::seconds((meta.s_daily * n_due_days) as i64))
}

fn get_remaining_vacation(db: &commands::DB, meta: &commands::Meta) -> Result<i32, i32> {
    let vacation_days = db.get_vacation_days()?;
    let remaining_vacation =
        meta.vacation_last_year + meta.new_vacation_day - vacation_days.len() as i32;
    Ok(remaining_vacation)
}

fn fill_days(db: &commands::DB, start_date: &NaiveDate) -> Result<(), i32> {
    let mut date = *start_date;

    while date.year() == start_date.year() {
        let weekday = date.weekday();
        let is_weekend = weekday.number_from_monday() > 5;

        db.insert_day(&date, is_weekend)?;

        date = date.checked_add_days(Days::new(1)).unwrap();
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

    let db = open_db(&db_path, this_year)?;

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

fn open_db(db_path: &PathBuf, year: i32) -> Result<commands::DB, i32> {
    let connection = Connection::open(db_path);
    if connection.is_err() {
        println!("Database could not be opened, at '{:?}'", db_path);
        return Err(1);
    }
    let connection = connection.unwrap();

    Ok(commands::DB { year, connection })
}
