mod config;
mod db;
mod download;
mod ui;

use chrono::{Datelike, Local};
use clap::{Parser, Subcommand};
use config::{create_cfg_and_data_path, read_config};
use db::{ensure, stupf::Stupf};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Start working
    Ein {
        /// ...at specific time
        #[arg(long, value_name = "HH:MM:SS")]
        at: Option<String>,
    },

    /// Stop working
    Aus {
        /// ...at specific (<optional> date) and time, separated by a T
        #[arg(long, value_name = "YYYY-mm-ddTHH:MM:SS | HH:MM:SS")]
        at: Option<String>,
    },

    /// List or set vacation days
    #[group(required = true, multiple = false)]
    Vacation {
        /// List days for which vacation is set
        #[arg(short, long)]
        list: bool,

        /// Marks day as vacation
        #[arg(short, long, value_name = "YYYY-mm-dd")]
        set: Option<String>,

        /// Removes day as vacation
        #[arg(long, value_name = "YYYY-mm-dd")]
        rm: Option<String>,
    },

    /// List or set holidays
    #[group(required = true, multiple = false)]
    Holidays {
        /// List days
        #[arg(short, long)]
        list: bool,

        /// Marks day as holiday
        #[arg(short, long, value_name = "YYYY-mm-dd")]
        set: Option<String>,

        /// Lists regions with shortcut, for which holidays can be set automatically
        #[arg(long)]
        list_regions: bool,

        /// Automatically sets holidays for specified region
        #[arg(long, value_name = "REGION")]
        set_for_region: Option<String>,

        /// Removes holiday
        #[arg(long, value_name = "YYYY-mm-dd")]
        rm: Option<String>,

        /// Removes all holidays
        #[arg(long)]
        rm_all: bool,
    },

    /// Fully logs working priod for a specific Day
    Log {
        /// Date (default is today)
        #[arg(short, long, value_name = "YYYY-mm-dd")]
        date: Option<String>,

        /// Start time
        #[arg(short, long, value_name = "HH:MM:SS")]
        start: String,

        /// End time
        #[arg(short, long, value_name = "HH:MM:SS")]
        end: String,
    },

    /// Shows todays working sessions, the sum of worked hours, and todays hours
    Show {
        /// Date (default is today)
        #[arg(short, long, value_name = "YYYY-mm-dd")]
        date: Option<String>,
    },

    /// Removes selected working period
    ///
    /// Once executed, this command will ask for confirmation before removing a session.
    /// Use `stupf show` to list the removable sessions with their respective IDs.
    #[group(verbatim_doc_comment)]
    Rm {
        /// Id to remove (run 'stupf --show' to list ids) <ID>
        id: usize,

        /// Date (default is today)
        #[arg(short, long, value_name = "YYYY-mm-dd")]
        date: Option<String>,
    },

    /// Cancels currently running stupf session
    Cancel,

    /// Subcommand to handle meta-informaiton about the data-base
    Meta {
        #[command(subcommand)]
        command: MetaCommands,
    },
}

#[derive(Subcommand, Debug)]
enum MetaCommands {
    /// Displays meta-informatino about the data-base
    Show,

    /// Enables the user to set some of the meta-information
    #[group(required = true, multiple = false)]
    Set {
        /// Daily hours that need to be worked (if no vacation, weekend, or holiday)
        #[arg(long, value_name = "H+:MM:SS")]
        daily_hours: Option<String>,

        /// Vacation days, that can be booked, this year
        #[arg(long, value_name = "INTEGER")]
        new_vacation: Option<u32>,

        /// Bonus hours, taken from last year
        #[arg(long, value_name = "H+:MM:SS")]
        bonus_hours: Option<String>,

        /// Remaning vacation days, taken from last year
        #[arg(long, value_name = "INTEGER")]
        last_year_vacation: Option<i32>,
    },
}

fn main() -> Result<(), i32> {
    let cli = Cli::parse();

    create_cfg_and_data_path()?;
    let config = read_config()?;
    let db = ensure::db_exists(&config.db_folder)?;
    let stupf = Stupf::new(db)?;

    let now = Local::now();

    match &cli.command {
        Commands::Ein { at } => match at {
            None => {
                stupf.ein()?;
                let msg = stupf.get_status_message()?;
                println!("{msg}");
            }
            Some(time) => stupf.ein_at_time(&ui::parse_time(&time)?)?,
        },
        Commands::Aus { at } => match at {
            None => {
                stupf.aus(None)?;
                let msg = stupf.get_status_message()?;
                println!("{msg}");
            }
            Some(date_time) => match ui::parse_date_time(&date_time)? {
                (Some(date), Some(time)) => stupf.aus(Some((date, time)))?,
                (None, Some(time)) => stupf.aus(Some((now.date_naive(), time)))?,
                _ => {
                    println!("Please provide date and/or time. [YYYY-mm-ddTHH:MM:SS|HH:MM:SS]");
                    return Err(1);
                }
            },
        },
        Commands::Vacation { list, set, rm } => {
            if *list {
                let msg = stupf.list_vacation_days()?;
                println!("{msg}");
            } else if let Some(date) = set {
                match ui::parse_date_time(&date)? {
                    (Some(date), None) => stupf.set_vacation(&date)?,
                    _ => {
                        println!("Please enter date in format [YYYY-mm-dd]",);
                        return Err(1);
                    }
                }
            } else if let Some(date) = rm {
                match ui::parse_date_time(&date)? {
                    (Some(date), None) => stupf.rm_vacation(&date)?,
                    _ => {
                        println!("Please enter date in format [YYYY-mm-dd]",);
                        return Err(1);
                    }
                }
            } else {
                panic!("Progamming Error: Unreachable.")
            }
        }
        Commands::Holidays {
            list,
            set,
            list_regions,
            set_for_region,
            rm,
            rm_all,
        } => {
            if *list {
                let msg = stupf.list_holidays()?;
                println!("{msg}");
            } else if let Some(date) = set {
                match ui::parse_date_time(&date)? {
                    (Some(date), None) => stupf.set_holiday(&date)?,
                    _ => {
                        println!("Please enter date in format [YYYY-mm-dd]",);
                        return Err(1);
                    }
                }
            } else if let Some(date) = rm {
                match ui::parse_date_time(&date)? {
                    (Some(date), None) => stupf.rm_holiday(&date)?,
                    _ => {
                        println!("Please enter date in format [YYYY-mm-dd]",);
                        return Err(1);
                    }
                }
            } else if *list_regions {
                download::list_states();
            } else if let Some(region) = set_for_region {
                let state = download::parse_state(region)?;
                let holidays = download::get_holidays(&state, now.year())?;
                for holiday in holidays {
                    stupf.set_holiday(&holiday)?;
                }
            } else if *rm_all {
                stupf.rm_all_holidays()?;
            } else {
                panic!("Progamming Error: Unreachable.")
            }
        }
        Commands::Show { date } => match date {
            Some(date) => match ui::parse_date_time(&date)? {
                (Some(date), None) => {
                    let msg_worked_hours = stupf.list_worked_hours(&date)?;
                    println!("{msg_worked_hours}");
                }
                _ => {
                    println!("Please enter date in format [YYYY-mm-dd]",);
                    return Err(1);
                }
            },
            None => {
                let msg_worked_hours = stupf.list_worked_hours_today()?;
                let msg_status = stupf.get_status_message()?;
                println!("{msg_worked_hours}{msg_status}");
            }
        },
        Commands::Rm { id, date } => match date {
            Some(date) => match ui::parse_date_time(&date)? {
                (Some(date), None) => stupf.remove(*id, Some(date))?,
                _ => {
                    println!("Please enter date in format [YYYY-mm-dd]",);
                    return Err(1);
                }
            },
            None => {
                stupf.remove(*id, None)?;
            }
        },
        Commands::Log { date, start, end } => {
            let date = match date {
                Some(date) => match ui::parse_date_time(date) {
                    Ok((Some(date), None)) => Some(date),
                    _ => {
                        println!("Date '{}' could not be parsed. Please enter date in format [YYYY-mm-dd]", date);
                        return Err(1);
                    }
                },
                None => None,
            };

            let start = match ui::parse_date_time(&start) {
                Ok((None, Some(start))) => start,
                _ => {
                    println!("Start-time '{}' could not be parsed. Please enter time in format [HH-MM-SS]", start);
                    return Err(1);
                }
            };

            let end = match ui::parse_date_time(&end) {
                Ok((None, Some(end))) => end,
                _ => {
                    println!(
                        "End-time '{}' could not be parsed. Please enter time in format [HH-MM-SS]",
                        end
                    );
                    return Err(1);
                }
            };
            stupf.log(date, &start, &end)?
        }
        Commands::Cancel => stupf.cancel()?,
        Commands::Meta { command } => match command {
            MetaCommands::Show => stupf.meta_list(),
            MetaCommands::Set {
                daily_hours,
                new_vacation,
                bonus_hours,
                last_year_vacation,
            } => {
                if let Some(daily_hours) = daily_hours {
                    let (h, m, s) = ui::parse_hours(daily_hours)?;
                    stupf.meta_set_daily_hours(h, m, s)?;
                }
                if let Some(new_vacation) = new_vacation {
                    stupf.meta_set_new_vacation(*new_vacation)?;
                }
                if let Some(bonus_hours) = bonus_hours {
                    let (h, m, s) = ui::parse_hours(bonus_hours)?;
                    stupf.meta_set_bonus_hours(h, m, s)?;
                }
                if let Some(last_year_vacation) = last_year_vacation {
                    stupf.meta_set_vacation_last_year(*last_year_vacation)?;
                }
            }
        },
    };

    Ok(())
}
