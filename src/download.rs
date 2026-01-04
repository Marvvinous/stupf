use std::process::Command;

use chrono::NaiveDate;

use crate::ui;

fn curl_exists() -> Result<bool, i32> {
    let output = Command::new("curl").arg("--version").output();
    if let Ok(output) = output {
        Ok(output.status.success())
    } else {
        println!("Not able to run commands.");
        Err(1)
    }
}

fn grep_exists() -> Result<bool, i32> {
    let output = Command::new("grep").arg("--version").output();
    if let Ok(output) = output {
        Ok(output.status.success())
    } else {
        println!("Not able to run commands.");
        Err(1)
    }
}

fn sed_exists() -> Result<bool, i32> {
    let output = Command::new("sed").arg("--version").output();
    if let Ok(output) = output {
        Ok(output.status.success())
    } else {
        println!("Not able to run commands.");
        Err(1)
    }
}

fn try_curl_holidays(state: &str, year: i32) -> Result<String, i32> {
    let command = format!(
        r#"curl https://www.ferienwiki.de/feiertage/de/{} | grep '{} ([MDFS]' | sed "s/ *<td>\\([0-9][0-9]\\.[0-9][0-9]\\.[0-9][0-9][0-9][0-9]\\) .*/\\1/g""#,
        state, year
    );
    println!("Curling from\n{}", command);
    let output = Command::new("sh").arg("-c").arg(&command).output();

    if let Ok(output) = output {
        if output.status.success() {
            Ok(std::format!(
                "{}",
                String::from_utf8_lossy(&output.stdout).trim()
            ))
        } else {
            println!(
                "Command\n'{}'\nfailed. Error Message:\n{}",
                command,
                std::format!("{}", String::from_utf8_lossy(&output.stderr))
            );
            Err(1)
        }
    } else {
        println!("Not able to run commands.");
        Err(1)
    }
}

pub struct State {
    pub internet_name: &'static str,
    pub short: &'static str,
}

impl State {
    pub const BADEN_WÜRTTEMBERG: State = State {
        internet_name: "baden-wuerttemberg",
        short: "BW",
    };
    pub const BAYERN: State = State {
        internet_name: "bayern",
        short: "BY",
    };
    pub const BERLIN: State = State {
        internet_name: "berlin",
        short: "BE",
    };
    pub const BRANDENBURG: State = State {
        internet_name: "brandenburg",
        short: "BB",
    };
    pub const BREMEN: State = State {
        internet_name: "bremen",
        short: "HB",
    };
    pub const HAMBURG: State = State {
        internet_name: "hamburg",
        short: "HH",
    };
    pub const HESSEN: State = State {
        internet_name: "hessen",
        short: "HE",
    };
    pub const MECKLENBURG_VORPOMMERN: State = State {
        internet_name: "mecklenburg-vorpommern",
        short: "MV",
    };
    pub const NIEDERSACHSEN: State = State {
        internet_name: "niedersachsen",
        short: "NI",
    };
    pub const NORDRHEIN_WESTFALEN: State = State {
        internet_name: "nordrhein-westfalen",
        short: "NW",
    };
    pub const RHEINLAND_PFALZ: State = State {
        internet_name: "rheinland-pfalz",
        short: "RP",
    };
    pub const SAARLAND: State = State {
        internet_name: "saarland",
        short: "SL",
    };
    pub const SACHSEN: State = State {
        internet_name: "sachsen",
        short: "SN",
    };
    pub const SACHSEN_ANHALT: State = State {
        internet_name: "sachsen-anhalt",
        short: "ST",
    };
    pub const SCHLESWIG_HOLSTEIN: State = State {
        internet_name: "schleswig-holstein",
        short: "SH",
    };
    pub const THÜRINGEN: State = State {
        internet_name: "thueringen",
        short: "TH",
    };

    pub const STATES: [State; 16] = [
        State::BADEN_WÜRTTEMBERG,
        State::BAYERN,
        State::BERLIN,
        State::BRANDENBURG,
        State::BREMEN,
        State::HAMBURG,
        State::HESSEN,
        State::MECKLENBURG_VORPOMMERN,
        State::NIEDERSACHSEN,
        State::NORDRHEIN_WESTFALEN,
        State::RHEINLAND_PFALZ,
        State::SAARLAND,
        State::SACHSEN,
        State::SACHSEN_ANHALT,
        State::SCHLESWIG_HOLSTEIN,
        State::THÜRINGEN,
    ];
}

pub fn parse_state(short: &str) -> Result<State, i32> {
    for state in State::STATES {
        if short == state.short {
            return Ok(state);
        }
    }

    println!("Could not find state '{}'. Please enter one of:", short);
    list_states();
    Err(1)
}

pub fn list_states() {
    for state in State::STATES {
        println!("{}: {}", state.short, state.internet_name);
    }
}

pub fn get_holidays(state: &State, year: i32) -> Result<Vec<NaiveDate>, i32> {
    if !curl_exists()? {
        println!("curl is not installed on system.");
    }
    if !grep_exists()? {
        println!("grep is not installed on system.");
    }
    if !sed_exists()? {
        println!("sed is not installed on system.");
    }

    let res = try_curl_holidays(&state.internet_name, year)?;

    println!("Sucessfully curled holidays for {}.", state.internet_name);
    let mut dates: Vec<NaiveDate> = vec![];
    for date in res.split("\n") {
        println!("{}", date);
        let date = ui::parse_date_german(date)?;
        dates.push(date);
    }

    Ok(dates)
}
