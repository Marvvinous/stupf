use std::{
    fs::File,
    io::{BufRead, BufReader, Write},
    path::Path,
};

use clap::Parser;
use dirs::home_dir;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Start working
    #[arg(short, long, default_value_t = false)]
    ein: bool,

    /// Stop working
    #[arg(short, long, default_value_t = false)]
    aus: bool,
}

fn main() -> Result<(), i32> {
    let args = Args::parse();

    create_cfg_and_data_path()?;

    if args.ein && args.aus {
        println!("You cannot stupf ein and aus at the same time");
        return Err(1);
    }
    if args.ein {
        println!("Stupfed ein");
    } else if args.aus {
        println!("Stupfed aus");
    } else {
        println!("You need to either stupf ein or aus");
    }

    Ok(())
}

fn create_cfg_and_data_path() -> Result<(), i32> {
    if let Some(mut cfg_path) = home_dir() {
        println!("Home dir is {:?}", cfg_path);
        cfg_path.push(".config");
        cfg_path.push("stupf.cfg");
        println!("Searching for config at {:?}", cfg_path);

        let cfg_file = File::open(&cfg_path);
        if let Err(err) = &cfg_file {
            println!("Config file does not exist, yet: {:?}", err);
            println!("Please enter full path to dir, at which you want to store the stupfing-data");

            let mut stupf_data_path = String::new();
            let res = std::io::stdin().read_line(&mut stupf_data_path);
            if let Err(err) = res {
                println!("Fatal user input error: {:?}", err);
                return Err(1);
            }
            stupf_data_path = stupf_data_path.trim_end().to_string(); // removes line break
            let path = Path::new(&stupf_data_path);
            if !path.exists() {
                loop {
                    println!("Path '{:?}' does not yet exist. Create? (y|n)", path);
                    let mut y_n = String::new();
                    let res = std::io::stdin().read_line(&mut y_n);
                    if let Err(err) = res {
                        println!("Fatal user input error: {:?}", err);
                        return Err(1);
                    }
                    let y_n = y_n.trim_end().to_string(); // removes line break
                    println!("UserInput: '{}'", y_n);
                    if y_n == "y" {
                        let res = std::fs::create_dir_all(path);
                        if let Err(err) = res {
                            println!("Fatal: Directory could not be created: {:?}", err);
                            return Err(1);
                        }
                        break;
                    } else if y_n == "n" {
                        continue;
                    } else {
                        println!("Invalid Input");
                        continue;
                    }
                }
            }

            let cfg_file = File::create_new(&cfg_path);
            if let Err(err) = &cfg_file {
                println!(
                    "Fatal: Config file could not be created at '{:?}' - Error: {:?}",
                    cfg_path, err
                );
                return Err(1);
            }
            let res = cfg_file.unwrap().write(stupf_data_path.as_bytes());
            if let Err(err) = res {
                println!(
                    "Fatal: Could not write to file '{:?}' - Error: {:?}",
                    cfg_path, err
                );
            }
        }

        let cfg_file = File::open(&cfg_path);
        let cfg_file = BufReader::new(cfg_file.unwrap());
        let mut n_lines = 0;
        for _ in cfg_file.lines() {
            n_lines += 1;
        }
        println!("Config file found. Contains {} lines", n_lines);
    } else {
        println!("Fatal: Home dir not found.");
        return Err(1);
    }

    Ok(())
}
