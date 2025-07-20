mod config;
mod db;

use clap::Parser;
use config::{create_cfg_and_data_path, read_config};
use db::{ensure, stupf::Stupf};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Start working
    #[arg(short, long, default_value_t = false)]
    ein: bool,

    /// Stop working
    #[arg(short, long, default_value_t = false)]
    aus: bool,

    /// Stupfing out at given time at the day [00:00:00]
    #[arg(long, default_value_t = String::new())]
    aus_at: String,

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
    } else if args.aus {
        stupf.aus(None)?;
        let msg = stupf.get_status_message()?;
        println!("{msg}");
    } else {
        println!("You need to either stupf ein or aus");
    }

    Ok(())
}
