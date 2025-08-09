use std::{
    fs::File,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
};

use dirs::home_dir;

pub fn create_cfg_and_data_path() -> Result<(), i32> {
    let cfg_path = get_config_path()?;
    // println!("Searching for config at {:?}", cfg_path);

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

    //    let cfg_file = File::open(&cfg_path);
    //    let cfg_file = BufReader::new(cfg_file.unwrap());
    //    let mut n_lines = 0;
    //    for _ in cfg_file.lines() {
    //        n_lines += 1;
    //    }
    // println!("Config file found. Contains {} lines", n_lines);

    Ok(())
}

pub struct Config {
    pub db_folder: PathBuf,
}

pub fn read_config() -> Result<Config, i32> {
    let cfg_path = get_config_path()?;
    let cfg_file = File::open(&cfg_path);
    if cfg_file.is_err() {
        println!(
            "Fatal error: Config file does not exist at '{:?}'",
            cfg_path
        );
        return Err(1);
    }
    let cfg_file = BufReader::new(cfg_file.unwrap());

    let mut counter: u32 = 0;
    let mut db_path: Option<String> = None;
    for line in cfg_file.lines().filter_map(|r| r.ok()) {
        if counter == 0 {
            db_path = Some(line);
            // println!("db folder found: '{}'", db_path.as_ref().unwrap());
        } else {
            println!("unexpected line in config file: '{line}'");
        }
        counter += 1;
    }

    if counter > 1 {
        println!("Found unexpected lines in config-file at '{:?}'", cfg_path);
        return Err(1);
    }
    if db_path.is_none() {
        println!(
            "No data-base-folder found in config-file at '{:?}'",
            cfg_path
        );
        return Err(1);
    }

    let mut db_folder_buf = PathBuf::new();
    db_folder_buf.push(db_path.unwrap());

    Ok(Config {
        db_folder: db_folder_buf,
    })
}

fn get_config_path() -> Result<PathBuf, i32> {
    let cfg_path = home_dir();
    if let None = cfg_path {
        println!("Fatal: Home dir not found.");
        return Err(1);
    }
    let mut cfg_path = cfg_path.unwrap();
    cfg_path.push(".config");
    cfg_path.push("stupf.cfg");

    Ok(cfg_path)
}
