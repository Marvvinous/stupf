use core::fmt;
use std::{
    iter::Sum,
    ops::{Add, Sub},
};

use rusqlite::{Connection, Statement};

pub struct DB {
    pub connection: Connection,
}

#[derive(Copy, Clone, PartialEq, PartialOrd)]
pub struct Date {
    pub month: u32,
    pub day: u32,
}

#[derive(Copy, Clone, PartialEq, PartialOrd)]
pub struct FullDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl fmt::Display for FullDate {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day,)
    }
}

impl Date {
    pub fn to_full(&self, year: i32) -> FullDate {
        FullDate {
            year,
            month: self.month,
            day: self.day,
        }
    }
}

#[derive(Copy, Clone, PartialEq, PartialOrd)]
pub struct Time {
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
}

impl Time {
    pub fn new(seconds: u32) -> Time {
        let hours = seconds / 3600;
        let seconds = seconds % 3600;
        let minutes = seconds / 60;
        let seconds = seconds % 60;

        Time {
            hours,
            minutes,
            seconds,
        }
    }

    pub fn normalize(self) -> Time {
        Time::new(self.to_seconds())
    }

    pub fn to_seconds(&self) -> u32 {
        self.hours * 3600 + self.minutes * 60 + self.seconds
    }
}

impl Sub for Time {
    type Output = Time;

    fn sub(self, other: Self) -> Self {
        let self_seconds = self.to_seconds();
        let other_seconds = other.to_seconds();

        let diff = if self_seconds > other_seconds {
            self_seconds - other_seconds
        } else {
            other_seconds - self_seconds
        };

        Time::new(diff)
    }
}

impl Add for Time {
    type Output = Time;

    fn add(self, other: Self) -> Self {
        let self_seconds = self.to_seconds();
        let other_seconds = other.to_seconds();

        let sum = self_seconds + other_seconds;

        Time::new(sum)
    }
}

impl<'a> Sum<&'a Self> for Time {
    fn sum<I>(iter: I) -> Self
    where
        I: Iterator<Item = &'a Self>,
    {
        let time = iter.fold(
            Self {
                hours: 0,
                minutes: 0,
                seconds: 0,
            },
            |a, b| Self {
                hours: a.hours + b.hours,
                minutes: a.minutes + b.minutes,
                seconds: a.seconds + b.seconds,
            },
        );

        Time::new(time.to_seconds())
    }
}

impl<'a> Sum<Self> for Time {
    fn sum<I>(iter: I) -> Self
    where
        I: Iterator<Item = Self>,
    {
        let time = iter.fold(
            Self {
                hours: 0,
                minutes: 0,
                seconds: 0,
            },
            |a, b| Self {
                hours: a.hours + b.hours,
                minutes: a.minutes + b.minutes,
                seconds: a.seconds + b.seconds,
            },
        );

        Time::new(time.to_seconds())
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{:02}:{:02}:{:02}",
            self.hours, self.minutes, self.seconds,
        )
    }
}

#[derive(Copy, Clone)]
pub struct Session {
    pub date: Date,
    pub start: Time,
    pub end: Option<Time>,
}

impl fmt::Display for Session {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.end.is_some() {
            let end = self.end.unwrap();
            let diff: Time = end - self.start;
            write!(
                f,
                "{:02}-{:02} | start: {} | end: {} | duration: {}",
                self.date.month, self.date.day, self.start, end, diff,
            )
        } else {
            write!(
                f,
                "{:02}-{:02} | start: {} | running...",
                self.date.month, self.date.day, self.start,
            )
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
    pub h_last_year: u32,
    pub m_last_year: u32,
    pub s_last_year: u32,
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

    fn prepare(&self, command: &str) -> Result<Statement, i32> {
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

    pub fn insert_day(&self, date: &Date, is_weekend: bool) -> Result<(), i32> {
        let is_weekend = if is_weekend { 1 } else { 0 };
        let command = format!(
            "INSERT INTO days (month, day, is_weekend, is_holiday, is_vacation)
VALUES({}, {}, {}, 0, 0);",
            date.month, date.day, is_weekend
        );

        self.execute(&command)
    }

    pub fn insert_session(&self, date: &Date, time: &Time) -> Result<(), i32> {
        let command = format!(
            "INSERT INTO worked_hours(month, day, h_start, m_start, s_start, complete)
Values({}, {}, {}, {}, {}, 0)",
            date.month, date.day, time.hours, time.minutes, time.seconds
        );
        self.execute(&command)
    }

    pub fn log_session(&self, date: &Date, start: &Time, end: &Time) -> Result<(), i32> {
        let command = format!(
            "INSERT INTO worked_hours(month, day, h_start, m_start, s_start, h_end, m_end, s_end, complete)
Values({}, {}, {}, {}, {}, {}, {}, {}, 1)",
            date.month,
            date.day,
            start.hours,
            start.minutes,
            start.seconds,
            end.hours,
            end.minutes,
            end.seconds
        );
        self.execute(&command)
    }

    pub fn update_session(&self, time: &Time) -> Result<(), i32> {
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
            time.hours, time.minutes, time.seconds
        );

        self.execute(&command)
    }

    pub fn insert_meta(&self, meta: Meta) -> Result<(), i32> {
        let command = format!("INSERT INTO meta_data (year, new_vacation_this_year, h_daily, m_daily, s_daily, vacation_last_year, h_last_year, m_last_year, s_last_year)
VALUES({}, {}, {}, {}, {}, {}, {}, {}, {});", meta.year, meta.new_vacation_day, meta.h_daily, meta.m_daily, meta.s_daily, meta.vacation_last_year, meta.h_last_year, meta.m_last_year, meta.s_last_year);

        self.execute(&command)
    }

    pub fn set_vacation_for_date(&self, date: &Date) -> Result<(), i32> {
        let command = format!(
            "
UPDATE days
SET is_vacation = 1
WHERE
    month = {} AND day = {}
",
            date.month, date.day
        );

        self.execute(&command)
    }

    pub fn set_holiday_for_date(&self, date: &Date) -> Result<(), i32> {
        let command = format!(
            "
UPDATE days
SET is_holiday = 1
WHERE
    month = {} AND day = {}
",
            date.month, date.day
        );

        self.execute(&command)
    }

    pub fn rm_vacation_for_date(&self, date: &Date) -> Result<(), i32> {
        let command = format!(
            "
UPDATE days
SET is_vacation = 0
WHERE
    month = {} AND day = {}
",
            date.month, date.day
        );

        self.execute(&command)
    }

    pub fn rm_holiday_for_date(&self, date: &Date) -> Result<(), i32> {
        let command = format!(
            "
UPDATE days
SET is_holiday = 0
WHERE
    month = {} AND day = {}
",
            date.month, date.day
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
                vacation_last_year: row.get::<usize, i32>(4).unwrap(),
                h_last_year: row.get::<usize, u32>(5).unwrap(),
                m_last_year: row.get::<usize, u32>(6).unwrap(),
                s_last_year: row.get::<usize, u32>(7).unwrap(),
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

    pub fn get_completed_sessions_at_day(&self, date: &Date) -> Result<Vec<Session>, i32> {
        let command = format!("SELECT month, day, h_start, m_start, s_start, h_end, m_end, s_end, complete FROM worked_hours WHERE complete = 1 AND month = {} AND day = {}", date.month, date.day);

        let statement = self.prepare(&command)?;
        self.parse_statement_for_sessions(statement)
    }

    pub fn get_sessions_at_day(&self, date: &Date) -> Result<Vec<Session>, i32> {
        let command = format!("SELECT month, day, h_start, m_start, s_start, h_end, m_end, s_end, complete FROM worked_hours WHERE month = {} AND day = {}", date.month, date.day);

        let statement = self.prepare(&command)?;
        self.parse_statement_for_sessions(statement)
    }

    fn parse_statement_for_sessions(&self, mut statement: Statement) -> Result<Vec<Session>, i32> {
        let iter = statement.query_map([], |row| {
            let is_complete = row.get::<usize, bool>(8).unwrap();
            Ok(Session {
                date: Date {
                    month: row.get::<usize, u32>(0).unwrap(),
                    day: row.get::<usize, u32>(1).unwrap(),
                },
                start: Time {
                    hours: row.get::<usize, u32>(2).unwrap(),
                    minutes: row.get::<usize, u32>(3).unwrap(),
                    seconds: row.get::<usize, u32>(4).unwrap(),
                },
                end: if is_complete {
                    Some(Time {
                        hours: row.get::<usize, u32>(5).unwrap(),
                        minutes: row.get::<usize, u32>(6).unwrap(),
                        seconds: row.get::<usize, u32>(7).unwrap(),
                    })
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

    pub fn get_work_days(&self) -> Result<Vec<Date>, i32> {
        let command = "SELECT month, day FROM days WHERE is_weekend = 0 AND is_holiday = 0 AND is_vacation = 0";

        let statement = self.prepare(command)?;
        self.parse_statement_for_month_day(statement)
    }

    pub fn get_vacation_days(&self) -> Result<Vec<Date>, i32> {
        let command = "SELECT month, day FROM days WHERE is_vacation = 1";

        let statement = self.prepare(command)?;
        self.parse_statement_for_month_day(statement)
    }

    pub fn get_holidays(&self) -> Result<Vec<Date>, i32> {
        let command = "SELECT month, day FROM days WHERE is_holiday = 1";

        let statement = self.prepare(command)?;
        self.parse_statement_for_month_day(statement)
    }

    fn parse_statement_for_month_day(&self, mut statement: Statement) -> Result<Vec<Date>, i32> {
        let iter = statement.query_map([], |row| {
            Ok(Date {
                month: row.get::<usize, u32>(0).unwrap(),
                day: row.get::<usize, u32>(1).unwrap(),
            })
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
            session.date.month, session.date.day, session.start.hours, session.start.minutes, session.start.seconds);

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
