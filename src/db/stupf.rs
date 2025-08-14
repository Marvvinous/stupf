use chrono::{Datelike, Local, Timelike};

use super::commands::{Date, Meta, Session, Time, DB};

pub struct Stupf {
    db: DB,
    meta: Meta,
    today: Date,
}

impl Stupf {
    pub fn new(db: DB) -> Result<Stupf, i32> {
        let meta = db.get_meta()?;
        let now = Local::now();
        let today = Date {
            month: now.month(),
            day: now.day(),
        };

        Ok(Stupf { db, meta, today })
    }

    pub fn ein(&self) -> Result<(), i32> {
        let (_, time) = Stupf::get_now();
        self.ein_at_time(&time)
    }

    pub fn _ein_at_date(&self, date: Date) -> Result<(), i32> {
        let incomplete = self.get_incomplete()?;
        if incomplete.is_some() {
            println!("cannot stupf in. session already running");
            println!(
                "current session: {}-{}",
                self.meta.year,
                incomplete.unwrap()
            );
            return Err(1);
        }

        self.db.insert_session(
            &Date {
                month: date.month,
                day: date.day,
            },
            &Time {
                hours: 0,
                minutes: 0,
                seconds: 0,
            },
        )
    }

    pub fn ein_at_time(&self, time: &Time) -> Result<(), i32> {
        let incomplete = self.get_incomplete()?;
        if incomplete.is_some() {
            println!("cannot stupf in. session already running");
            println!(
                "current session: {}-{}",
                self.meta.year,
                incomplete.unwrap()
            );
            return Err(1);
        }

        let (date, _) = Stupf::get_now();

        self.db.insert_session(
            &Date {
                month: date.month,
                day: date.day,
            },
            time,
        )
    }

    pub fn log(&self, date: Option<Date>, start: &Time, end: &Time) -> Result<(), i32> {
        let date = if let Some(date) = date {
            date
        } else {
            Stupf::get_now().0
        };

        self.db.log_session(&date, start, end)
    }

    pub fn aus(&self, at: Option<(Date, Time)>) -> Result<(), i32> {
        let incomplete = self.get_incomplete()?;
        if incomplete.is_none() {
            println!("Cannot stupf out, because you are not stupfed in, yet");
            return Err(1);
        }
        let session = incomplete.unwrap();
        let (end_date, end_time) = if at.is_some() {
            at.unwrap()
        } else {
            Stupf::get_now()
        };

        if end_date != session.date {
            println!(
                "Cannot stupf out at other date than session start. Session running for date '{}'",
                session.date.to_full(self.meta.year)
            );
            return Err(1);
        }
        if end_time < session.start {
            println!(
                "Cannot stupf out earlier than session start. Session started at '{}'",
                session.start
            );
            return Err(1);
        }

        self.db.update_session(&end_time)
    }

    pub fn set_vacation(&self, year: i32, month: u32, day: u32) -> Result<(), i32> {
        if year != self.meta.year {
            println!("Vacation can only be set for current year.");
            return Err(1);
        }
        self.db.set_vacation_for_date(&Date { month, day })
    }

    pub fn set_holiday(&self, year: i32, month: u32, day: u32) -> Result<(), i32> {
        if year != self.meta.year {
            println!("Holiday can only be set for current year.");
            return Err(1);
        }
        self.db.set_holiday_for_date(&Date { month, day })
    }

    pub fn rm_vacation(&self, year: i32, month: u32, day: u32) -> Result<(), i32> {
        if year != self.meta.year {
            println!("Vacation can only be set for current year.");
            return Err(1);
        }
        self.db.rm_vacation_for_date(&Date { month, day })
    }

    pub fn rm_holiday(&self, year: i32, month: u32, day: u32) -> Result<(), i32> {
        if year != self.meta.year {
            println!("Holiday can only be set for current year.");
            return Err(1);
        }
        self.db.rm_holiday_for_date(&Date { month, day })
    }

    fn get_now() -> (Date, Time) {
        let now = Local::now();
        (
            Date {
                month: now.month(),
                day: now.day(),
            },
            Time {
                hours: now.hour(),
                minutes: now.minute(),
                seconds: now.second(),
            },
        )
    }

    fn get_incomplete(&self) -> Result<Option<Session>, i32> {
        let mut incomplete = self.db.get_incomplete_sessions()?;

        match incomplete.len() {
            0 => Ok(None),
            1 => Ok(Some(incomplete.pop().expect("Programmer Error"))),
            _ => {
                println!("Corrupted database: More than one incompleted working hours found.");
                Err(1)
            }
        }
    }

    pub fn get_worked_hours_excluding_today(&self) -> Result<Time, i32> {
        let hours = self.db.get_completed_sessions()?;
        let total = hours
            .iter()
            .filter(|s| s.date < self.today)
            .map(|s| s.end.expect("Session::end must exist.") - s.start)
            .sum();

        Ok(total)
    }

    pub fn get_worked_hours_today(&self) -> Result<Time, i32> {
        let now = Local::now();
        let mut total = self
            .db
            .get_completed_sessions_at_day(&Date {
                month: now.month(),
                day: now.day(),
            })?
            .iter()
            .filter(|s| s.date == self.today)
            .map(|s| s.end.expect("Session::end must exist.") - s.start)
            .sum();

        let running_hour = self.get_incomplete()?;
        if let Some(running_hour) = running_hour {
            let (date, time) = Stupf::get_now();
            if date != running_hour.date {
                println!(
                    "Warning: Running hour is not from today. Worked duration will be ignored."
                );
            } else {
                total = total + (running_hour.start - time);
            }
        }

        Ok(total)
    }

    pub fn list_worked_hours_today(&self) -> Result<String, i32> {
        let now = Local::now();
        self.list_worked_hours(&Date {
            month: now.month(),
            day: now.day(),
        })
    }

    pub fn list_worked_hours(&self, date: &Date) -> Result<String, i32> {
        let sessions = self.db.get_sessions_at_day(date)?;

        self.print_worked_hours(&sessions, None)
    }

    fn print_worked_hours(
        &self,
        sessions: &Vec<Session>,
        highlight_index: Option<usize>,
    ) -> Result<String, i32> {
        let mut msg = String::new();

        for (i, session) in sessions.iter().enumerate() {
            let id_msg = format!("ID{{{:02}}} | ", i);
            let mut new_msg = format!("{}{}-{}", id_msg, self.meta.year, session);

            if let Some(target_index) = highlight_index {
                if i == target_index {
                    new_msg = highlight_reverse(&new_msg);
                }
            }

            msg = format!("{}{}\n", msg, new_msg);
        }

        Ok(msg)
    }

    pub fn get_due_hours(&self) -> Result<Time, i32> {
        let due_days = self.db.get_work_days()?;
        let n_due_days = due_days.iter().filter(|date| date < &&self.today).count() as u32;

        Ok(Time {
            hours: self.meta.h_daily * n_due_days,
            minutes: self.meta.m_daily * n_due_days,
            seconds: self.meta.s_daily * n_due_days,
        }
        .normalize())
    }

    pub fn get_status_message(&self) -> Result<String, i32> {
        let worked = self.get_worked_hours_excluding_today()?;
        let due = self.get_due_hours()?;
        let worked_today = self.get_worked_hours_today()?;
        let hours = worked - due;
        let sign = if worked < due { "-" } else { " " };
        Ok(format!(
            "Worked hours by yesterday: {sign}{hours}\nWorked hours today:         {worked_today}"
        ))
    }

    pub fn list_vacation_days(&self) -> Result<String, i32> {
        let vacation_days = self.db.get_vacation_days()?;
        let mut msg = String::new();
        for date in vacation_days {
            msg = format!(
                "{}{}-{:02}-{:02}\n",
                msg, self.meta.year, date.month, date.day
            );
        }
        msg = msg.trim().to_string();
        Ok(msg)
    }

    pub fn list_holidays(&self) -> Result<String, i32> {
        let vacation_days = self.db.get_holidays()?;
        let mut msg = String::new();
        for date in vacation_days {
            msg = format!(
                "{}{}-{:02}-{:02}\n",
                msg, self.meta.year, date.month, date.day
            );
        }
        msg = msg.trim().to_string();
        Ok(msg)
    }

    pub fn remove(&self, id: usize, date: Option<Date>) -> Result<(), i32> {
        let now = Local::now();
        let today = Date {
            month: now.month(),
            day: now.day(),
        };
        let date = match date {
            Some(date) => date,
            None => today,
        };
        let sessions = self.db.get_sessions_at_day(&date)?;

        if id >= sessions.len() {
            let msg = if sessions.len() > 0 {
                format!("Maximum value is ID{{{:02}}}.", sessions.len() - 1)
            } else {
                "No sessions exist yet.".to_string()
            };
            println!("No session with ID{{{:02}}}. {}", id, msg);
            return Err(1);
        }

        let msg = self.print_worked_hours(&sessions, Some(id))?;
        print!("{msg}");
        println!("Remove ID{{{:02}}}? [Y|n]", id);
        let mut input = "".to_string();

        match std::io::stdin().read_line(&mut input) {
            Ok(_) => match input.as_str().trim() {
                "Y" => self.db.remove(&sessions[id])?,
                "n" => println!("Remove declined"),
                _ => {
                    println!("Invalid Argument.");
                    return Err(1);
                }
            },
            Err(_) => {
                println!("Error during user Input");
                return Err(1);
            }
        }

        let sessions = self.db.get_sessions_at_day(&date)?;
        let msg = self.print_worked_hours(&sessions, None)?;
        print!("{msg}");

        Ok(())
    }

    pub fn cancel(&self) -> Result<(), i32> {
        let incomplete_sessions = self.db.get_incomplete_sessions()?;
        if incomplete_sessions.len() == 0 {
            println!("No running sessions.");
            return Err(1);
        }

        self.db.cancel()
    }
}

fn highlight_reverse(msg: &str) -> String {
    format!("\x1b[7m{msg}\x1b[0m")
}
