use crate::ui;

use chrono::{Datelike, NaiveDate, NaiveTime, TimeDelta, Timelike};
use core::fmt;

use rusqlite::{Connection, Statement};

pub struct DB {
    pub year: i32,
    pub connection: Connection,
}

#[derive(Copy, Clone)]
pub struct Session {
    pub date: NaiveDate,
    pub start: NaiveTime,
    pub end: Option<NaiveTime>,
}

impl fmt::Display for Session {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(end) = self.end {
            let diff = end - self.start;
            write!(
                f,
                "{} | start: {} | end: {} | duration: {}",
                self.date,
                self.start,
                end,
                ui::display_time_delta(&diff),
            )
        } else {
            write!(f, "{} | start: {} | running...", self.date, self.start,)
        }
    }
}

pub struct Meta {
    pub year: i32,
    pub new_vacation_day: i32,
    pub h_daily: u32,
    pub m_daily: u32,
    pub s_daily: u32,
    pub vacation_last_year: i32,
    pub h_last_year: i32,
    pub m_last_year: i32,
    pub s_last_year: i32,
}

impl Meta {
    pub fn worked_last_year(&self) -> TimeDelta {
        let is_negative = self.h_last_year < 0 || self.m_last_year < 0 || self.s_last_year < 0;
        let sign = if is_negative { -1 } else { 1 };
        TimeDelta::new(
            sign * (self.h_last_year.abs() * 3600
                + self.m_last_year.abs() * 60
                + self.s_last_year.abs()) as i64,
            0,
        )
        .unwrap_or(TimeDelta::new(0, 0).unwrap())
    }
}

impl DB {
    fn execute(&self, command: &str) -> Result<(), i32> {
        let result = self.connection.execute(command, ());

        if result.is_err() {
            println!(
                "Error when executing SQLite command:\n'{}'\nSQLite Error:\n{:?}",
                command,
                result.err()
            );
            return Err(1);
        }
        Ok(())
    }

    fn prepare(&self, command: &str) -> Result<Statement<'_>, i32> {
        let statement = self.connection.prepare(command);
        if statement.is_err() {
            println!(
                "Programmer error: could not run select command:\n'{}'\nSQLite Error:\n{:?}.",
                command,
                statement.err()
            );
            return Err(1);
        }

        Ok(statement.unwrap())
    }

    pub fn insert_day(&self, date: &NaiveDate, is_weekend: bool) -> Result<(), i32> {
        let is_weekend = if is_weekend { 1 } else { 0 };
        let command = format!(
            "INSERT INTO days (month, day, is_weekend, is_holiday, is_vacation)
VALUES({}, {}, {}, 0, 0);",
            date.month(),
            date.day(),
            is_weekend
        );

        self.execute(&command)
    }

    pub fn insert_session(&self, date: &NaiveDate, time: &NaiveTime) -> Result<(), i32> {
        let command = format!(
            "INSERT INTO worked_hours(month, day, h_start, m_start, s_start, complete)
Values({}, {}, {}, {}, {}, 0)",
            date.month(),
            date.day(),
            time.hour(),
            time.minute(),
            time.second()
        );
        self.execute(&command)
    }

    pub fn log_session(
        &self,
        date: &NaiveDate,
        start: &NaiveTime,
        end: &NaiveTime,
    ) -> Result<(), i32> {
        let command = format!(
            "INSERT INTO worked_hours(month, day, h_start, m_start, s_start, h_end, m_end, s_end, complete)
Values({}, {}, {}, {}, {}, {}, {}, {}, 1)",
            date.month(),
            date.day(),
            start.hour(),
            start.minute(),
            start.second(),
            end.hour(),
            end.minute(),
            end.second(),
        );
        self.execute(&command)
    }

    pub fn update_session(&self, time: &NaiveTime) -> Result<(), i32> {
        let command = format!(
            "
UPDATE worked_hours
SET h_end = {},
    m_end = {},
    s_end = {},
    complete = 1
WHERE
    complete = 0
",
            time.hour(),
            time.minute(),
            time.second()
        );

        self.execute(&command)
    }

    pub fn insert_meta(&self, meta: Meta) -> Result<(), i32> {
        let command = format!("INSERT INTO meta_data (year, new_vacation_this_year, h_daily, m_daily, s_daily, vacation_last_year, h_last_year, m_last_year, s_last_year)
VALUES({}, {}, {}, {}, {}, {}, {}, {}, {});", meta.year, meta.new_vacation_day, meta.h_daily, meta.m_daily, meta.s_daily, meta.vacation_last_year, meta.h_last_year, meta.m_last_year, meta.s_last_year);

        self.execute(&command)
    }

    pub fn set_vacation_for_date(&self, date: &NaiveDate) -> Result<(), i32> {
        let command = format!(
            "
UPDATE days
SET is_vacation = 1
WHERE
    month = {} AND day = {}
",
            date.month(),
            date.day()
        );

        self.execute(&command)
    }

    pub fn set_holiday_for_date(&self, date: &NaiveDate) -> Result<(), i32> {
        let command = format!(
            "
UPDATE days
SET is_holiday = 1
WHERE
    month = {} AND day = {}
",
            date.month(),
            date.day()
        );

        self.execute(&command)
    }

    pub fn rm_vacation_for_date(&self, date: &NaiveDate) -> Result<(), i32> {
        let command = format!(
            "
UPDATE days
SET is_vacation = 0
WHERE
    month = {} AND day = {}
",
            date.month(),
            date.day()
        );

        self.execute(&command)
    }

    pub fn rm_holiday_for_date(&self, date: &NaiveDate) -> Result<(), i32> {
        let command = format!(
            "
UPDATE days
SET is_holiday = 0
WHERE
    month = {} AND day = {}
",
            date.month(),
            date.day()
        );

        self.execute(&command)
    }

    pub fn rm_all_holidays(&self) -> Result<(), i32> {
        let command = "
UPDATE days
SET is_holiday = 0
WHERE
    is_holiday = 1
";

        self.execute(&command)
    }

    pub fn set_meta_new_vacation(&self, vacation: u32) -> Result<(), i32> {
        let command = format!(
            "
UPDATE meta_data
SET new_vacation_this_year = {}
WHERE
    year = {}
",
            vacation, self.year
        );

        self.execute(&command)
    }

    pub fn set_meta_vacation_last_year(&self, vacation: i32) -> Result<(), i32> {
        let command = format!(
            "
UPDATE meta_data
SET vacation_last_year = {}
WHERE
    year = {}
",
            vacation, self.year
        );

        self.execute(&command)
    }

    pub fn set_meta_daily_hours(&self, h: i32, m: i32, s: i32) -> Result<(), i32> {
        let command = format!(
            "
UPDATE meta_data
SET h_daily = {},
    m_daily = {},
    s_daily = {}
WHERE
    year = {}
",
            h, m, s, self.year
        );

        self.execute(&command)
    }

    pub fn set_meta_bonus_hours(&self, h: i32, m: i32, s: i32) -> Result<(), i32> {
        let command = format!(
            "
UPDATE meta_data
SET h_last_year = {},
    m_last_year = {},
    s_last_year = {}
WHERE
    year = {}
",
            h, m, s, self.year
        );

        self.execute(&command)
    }

    pub fn get_meta(&self) -> Result<Meta, i32> {
        let command = "SELECT year, new_vacation_this_year, h_daily, m_daily, s_daily, vacation_last_year, h_last_year, m_last_year, s_last_year FROM meta_data ";
        let mut statement = self.prepare(command)?;

        let iter = statement.query_map([], |row| {
            Ok(Meta {
                year: row.get::<usize, i32>(0).unwrap(),
                new_vacation_day: row.get::<usize, i32>(1).unwrap(),
                h_daily: row.get::<usize, u32>(2).unwrap(),
                m_daily: row.get::<usize, u32>(3).unwrap(),
                s_daily: row.get::<usize, u32>(4).unwrap(),
                vacation_last_year: row.get::<usize, i32>(5).unwrap(),
                h_last_year: row.get::<usize, i32>(6).unwrap(),
                m_last_year: row.get::<usize, i32>(7).unwrap(),
                s_last_year: row.get::<usize, i32>(8).unwrap(),
            })
        });

        if iter.is_err() {
            println!("Error: could not query for meta row");
            return Err(1);
        }
        let iter = iter.unwrap();
        let mut meta: Vec<_> = iter.filter_map(|res| res.ok()).collect();
        if meta.len() != 1 {
            println!("Error: could not query for incomplete sessions");
            return Err(1);
        }

        Ok(meta.pop().unwrap())
    }

    pub fn get_incomplete_sessions(&self) -> Result<Vec<Session>, i32> {
        let command = "SELECT month, day, h_start, m_start, s_start, h_end, m_end, s_end, complete FROM worked_hours WHERE complete = 0";

        let statement = self.prepare(command)?;
        self.parse_statement_for_sessions(statement)
    }

    pub fn get_completed_sessions(&self) -> Result<Vec<Session>, i32> {
        let command = "SELECT month, day, h_start, m_start, s_start, h_end, m_end, s_end, complete FROM worked_hours WHERE complete = 1";

        let statement = self.prepare(command)?;
        self.parse_statement_for_sessions(statement)
    }

    pub fn get_completed_sessions_at_day(&self, date: &NaiveDate) -> Result<Vec<Session>, i32> {
        let command = format!("SELECT month, day, h_start, m_start, s_start, h_end, m_end, s_end, complete FROM worked_hours WHERE complete = 1 AND month = {} AND day = {}", date.month(), date.day());

        let statement = self.prepare(&command)?;
        self.parse_statement_for_sessions(statement)
    }

    pub fn get_sessions_at_day(&self, date: &NaiveDate) -> Result<Vec<Session>, i32> {
        let command = format!("SELECT month, day, h_start, m_start, s_start, h_end, m_end, s_end, complete FROM worked_hours WHERE month = {} AND day = {}", date.month(), date.day());

        let statement = self.prepare(&command)?;
        self.parse_statement_for_sessions(statement)
    }

    fn parse_statement_for_sessions(&self, mut statement: Statement) -> Result<Vec<Session>, i32> {
        let iter = statement.query_map([], |row| {
            let is_complete = row.get::<usize, bool>(8).unwrap();
            Ok(Session {
                date: NaiveDate::from_ymd_opt(
                    self.year,
                    row.get::<usize, u32>(0).unwrap(),
                    row.get::<usize, u32>(1).unwrap(),
                )
                .unwrap(),
                start: NaiveTime::from_hms_opt(
                    row.get::<usize, u32>(2).unwrap(),
                    row.get::<usize, u32>(3).unwrap(),
                    row.get::<usize, u32>(4).unwrap(),
                )
                .unwrap(),
                end: if is_complete {
                    Some(
                        NaiveTime::from_hms_opt(
                            row.get::<usize, u32>(5).unwrap(),
                            row.get::<usize, u32>(6).unwrap(),
                            row.get::<usize, u32>(7).unwrap(),
                        )
                        .unwrap(),
                    )
                } else {
                    None
                },
            })
        });

        if iter.is_err() {
            println!("Error: could not query for completed sessions");
            return Err(1);
        }
        let iter = iter.unwrap();
        Ok(iter.filter_map(|res| res.ok()).collect())
    }

    pub fn get_work_days(&self) -> Result<Vec<NaiveDate>, i32> {
        let command = "SELECT month, day FROM days WHERE is_weekend = 0 AND is_holiday = 0 AND is_vacation = 0";

        let statement = self.prepare(command)?;
        self.parse_statement_for_month_day(statement)
    }

    pub fn get_vacation_days(&self) -> Result<Vec<NaiveDate>, i32> {
        let command = "SELECT month, day FROM days WHERE is_vacation = 1";

        let statement = self.prepare(command)?;
        self.parse_statement_for_month_day(statement)
    }

    pub fn get_holidays(&self) -> Result<Vec<NaiveDate>, i32> {
        let command = "SELECT month, day FROM days WHERE is_holiday = 1";

        let statement = self.prepare(command)?;
        self.parse_statement_for_month_day(statement)
    }

    fn parse_statement_for_month_day(
        &self,
        mut statement: Statement,
    ) -> Result<Vec<NaiveDate>, i32> {
        let iter = statement.query_map([], |row| {
            Ok(NaiveDate::from_ymd_opt(
                self.year,
                row.get::<usize, u32>(0).unwrap(),
                row.get::<usize, u32>(1).unwrap(),
            )
            .unwrap())
        });

        if iter.is_err() {
            println!("Error: could not query for days.");
            return Err(1);
        }
        let iter = iter.unwrap();
        Ok(iter.filter_map(|res| res.ok()).collect())
    }

    pub fn remove(&self, session: &Session) -> Result<(), i32> {
        let command = format!("DELETE FROM worked_hours WHERE month = {} AND day = {} AND h_start = {} AND m_start = {} AND s_start = {}",
            session.date.month(), session.date.day(), session.start.hour(), session.start.minute(), session.start.second());

        self.execute(&command)
    }

    pub fn cancel(&self) -> Result<(), i32> {
        let command = "DELETE FROM worked_hours WHERE complete = 0";

        self.execute(command)
    }

    pub fn create_meta_table(&self) -> Result<(), i32> {
        let command = "
CREATE TABLE meta_data (
    year INTEGER PRIMARY KEY UNIQUE NOT NULL,
    new_vacation_this_year INTEGER NOT NULL,
    h_daily INTEGER NOT NULL,
    m_daily INTEGER NOT NULL,
    s_daily INTEGER NOT NULL,
    vacation_last_year INTEGER NOT NULL,
    h_last_year INTEGER NOT NULL,
    m_last_year INTEGER NOT NULL,
    s_last_year INTEGER NOT NULL
)";

        self.execute(command)
    }

    pub fn create_days_table(&self) -> Result<(), i32> {
        let command = "
CREATE TABLE days (
    month INTEGER NOT NULL,
    day INTEGER NOT NULL,
    is_weekend INTEGER NOT NULL,
    is_holiday INTEGER NOT NULL,
    is_vacation INTEGER NOT NULL
)";
        self.execute(command)
    }

    pub fn create_worked_hours_table(&self) -> Result<(), i32> {
        let command = "
CREATE TABLE worked_hours (
    month INTEGER NOT NULL,
    day INTEGER NOT NULL,
    h_start INTEGER NOT NULL,
    m_start INTEGER NOT NULL,
    s_start INTEGER NOT NULL,
    h_end INTEGER,
    m_end INTEGER,
    s_end INTEGER,
    complete INTEGER NOT NULL
)";
        self.execute(command)
    }

    pub fn create_date_days_idx(&self) -> Result<(), i32> {
        let command = "
CREATE UNIQUE INDEX idx_date_days ON days(month, day)";
        self.execute(command)
    }

    pub fn create_date_worked_hours_idx(&self) -> Result<(), i32> {
        let command = "
CREATE INDEX idx_date_worked_hours ON worked_hours(month, day)";
        self.execute(command)
    }
}
