mod config;
mod db;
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
        /// ...at specific time <hh:mm:ss>
        #[arg(long)]
        at: Option<String>,
    },

    /// Stop working
    Aus {
        /// ...at specific (<optional> date) and time, separated by a T <YYYY-MM-DDThh:mm:ss | hh:mm:ss>
        #[arg(long)]
        at: Option<String>,
    },

    /// List or set vacation days
    #[group(required = true, multiple = false)]
    Vacation {
        /// List days for which vacation is set
        #[arg(short, long)]
        list: bool,

        /// Marks day as vacation <YYYY-MM-DD>
        #[arg(short, long)]
        set: Option<String>,

        /// Removes day as vacation <YYYY-MM-DD>
        #[arg(long)]
        rm: Option<String>,
    },

    /// List or set holidays
    #[group(required = true, multiple = false)]
    Holidays {
        /// List days
        #[arg(short, long)]
        list: bool,

        /// Marks day as holiday <YYYY-MM-DD>
        #[arg(short, long)]
        set: Option<String>,

        /// Lists regions with shortcut, for which holidays can be set automatically
        #[arg(long)]
        list_regions: bool, // TODO

        /// Automatically sets holidays for specified region <REGION>
        #[arg(long)]
        set_for_region: Option<String>, // TODO

        /// Removes holiday <YYYY-MM-DD>
        #[arg(long)]
        rm: Option<String>,
    },

    /// Fully logs working priod for a specific Day
    Log {
        // Date <YYYY-MM-DD> (default is today)
        #[arg(short, long)]
        date: Option<String>,

        /// Start <hh:mm:ss>
        #[arg(short, long)]
        start: String,

        /// End <hh:mm:ss>
        #[arg(short, long)]
        end: String,
    },

    /// Shows all working sessions and the sum of worked hours
    Show {
        // Date <YYYY-MM-DD> (default is today)
        #[arg(short, long)]
        date: Option<String>,
    },

    /// Removes selected working period
    Rm {
        /// Id to remove (run 'stupf --show' to list ids) <ID>
        id: usize,

        // Date <YYYY-MM-DD> (default is today)
        #[arg(short, long)]
        date: Option<String>,
    },

    /// Cancels currently running stupf session
    Cancel,

    /// Subcommand to handle meta-informaiton about the data-base
    Meta {
        #[command(subcommand)]
        commands: MetaCommands,
    },
}

#[derive(Subcommand, Debug)]
enum MetaCommands {
    /// Displays meta-informatino about the data-base
    Show, // TODO

    /// Enables the user to set some of the meta-information
    Set {
        /// Daily hours that need to be worked (if no vacation, weekend, or holiday)
        #[arg(short, long)]
        daily_hours: Option<String>, // TODO

        /// Vacation days, that can be booked, this year
        #[arg(short, long)]
        new_vacation: Option<u32>, // TODO

        /// Bonus hours, taken from last year
        #[arg(short, long)]
        bonus_hours: Option<String>, // TODO

        /// Remaning vacation days, taken from last year
        #[arg(short, long)]
        last_year_vacation: Option<u32>, // TODO
    },
}

fn main() -> Result<(), i32> {
    let cli = Cli::parse();

    create_cfg_and_data_path()?;
    let config = read_config()?;
    let db = ensure::db_exists(&config.db_folder)?;
    let stupf = Stupf::new(db)?;

    match &cli.command {
        Commands::Ein { at } => match at {
            None => {
                stupf.ein()?;
                let msg = stupf.get_status_message()?;
                println!("{msg}");
            }
            Some(date) => match ui::parse_date_time(&date)? {
                (None, Some(time)) => stupf.ein_at_time(&time)?,
                _ => {
                    println!("Please enter time in format [hh:mm:ss]",);
                    return Err(1);
                }
            },
        },
        Commands::Aus { at } => match at {
            None => {
                stupf.aus(None)?;
                let msg = stupf.get_status_message()?;
                println!("{msg}");
            }
            Some(date_time) => match ui::parse_date_time(&date_time)? {
                (Some(date), Some(time)) => stupf.aus(Some((date, time)))?,
                (None, Some(time)) => stupf.aus(Some((ui::get_now_date(), time)))?,
                _ => {
                    println!("Please provide date and/or time. [YYYY-MM-DDThh:mm:ss|hh:mm:ss]");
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
                    (Some(date), None) => {
                        stupf.set_vacation(Local::now().year(), date.month, date.day)?
                    }
                    _ => {
                        println!("Please enter date in format [YYYY-MM-dd]",);
                        return Err(1);
                    }
                }
            } else if let Some(date) = rm {
                match ui::parse_date_time(&date)? {
                    (Some(date), None) => {
                        stupf.rm_vacation(Local::now().year(), date.month, date.day)?
                    }
                    _ => {
                        println!("Please enter date in format [YYYY-MM-dd]",);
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
            list_regions: _,
            set_for_region: _,
            rm,
        } => {
            if *list {
                let msg = stupf.list_holidays()?;
                println!("{msg}");
            } else if let Some(date) = set {
                match ui::parse_date_time(&date)? {
                    (Some(date), None) => {
                        stupf.set_holiday(Local::now().year(), date.month, date.day)?
                    }
                    _ => {
                        println!("Please enter date in format [YYYY-MM-dd]",);
                        return Err(1);
                    }
                }
            } else if let Some(date) = rm {
                match ui::parse_date_time(&date)? {
                    (Some(date), None) => {
                        stupf.rm_holiday(Local::now().year(), date.month, date.day)?
                    }
                    _ => {
                        println!("Please enter date in format [YYYY-MM-dd]",);
                        return Err(1);
                    }
                }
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
                    println!("Please enter date in format [YYYY-MM-dd]",);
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
                    println!("Please enter date in format [YYYY-MM-dd]",);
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
                        println!("Date '{}' could not be parsed. Please enter date in format [YYYY-MM-DD]", date);
                        return Err(1);
                    }
                },
                None => None,
            };

            let start = match ui::parse_date_time(&start) {
                Ok((None, Some(start))) => start,
                _ => {
                    println!("Start-time '{}' could not be parsed. Please enter time in format [hh-mm-ss]", start);
                    return Err(1);
                }
            };

            let end = match ui::parse_date_time(&end) {
                Ok((None, Some(end))) => end,
                _ => {
                    println!(
                        "End-time '{}' could not be parsed. Please enter time in format [hh-mm-ss]",
                        end
                    );
                    return Err(1);
                }
            };
            stupf.log(date, &start, &end)?
        }
        Commands::Cancel => stupf.cancel()?,
        _ => {
            println!("Command not supported, yet.");
            return Err(1);
        }
    };

    Ok(())
}
