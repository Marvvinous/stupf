# README
The `stupf`-tool is a CLI-tool with one major purpose: Log your working hours and calculate overtime.

At the same time, `stupf` aims to have minimal overhead to your daily working routine -- no more manual filling of Excel tables.

## Introduction
`stupf` assumes that every day which is no weekend, no holiday, and no vacation adds a fix (adjustable) amount of due hours to the time account.
Every logged session is then then added as fulfilled hours.
The difference of both (fulfilled - due) yields the overtime.

For correct calculation, you can set (and unset) days as holidays or vacation.
To adjust `stupf` to your needs, you can set the daily due hours,
the overtime that you carry over from last year,
the new number of vacation days,
and the vacation days that you carry over from last year.
(see `stupf meta --help` for more information)

`stupf` stores all the data in a SQLite data base.
Nothing is ever running in the background.
When a `stupf`-command returns, nothing is running, anymore.
It is always safe to shut down the machine.

## Installation
To use `stupf`, you need to have `sqlite` installed in your system.

You can install `stupf` with Rust's package manager cargo:
```shell
cargo install stupf
```

Alternatively, you can install `stupf` from source by cloning this repo and running:
```shell
cargo build
```
You can find the executable under `target/debug/stupf` or `target/release/stupf`.
Copy the executable to a place where you store binaries, that is listed in your `PATH` variable (e.g. `/usr/bin`, `/usr/local/bin`, `~/.local/bin`).

## Basic usage
You start your working session with the command (works only for today)
```shell
stupf ein
```

and stop the session with
```shell
stupf aus
```

With
```shell
stupf show
```
all sessions of the current day are displayed.

Adjustment for the overtime calculation can be done with the subcommand
```shell
stupf meta
```

Use
```shell
stupf help
```
for further documentation and read the User Stories, below for hands-on examples.

## User Stories
#### I started working, but forgot to `stupf ein`
```shell
stupf ein --at 07:13:00
```

#### I went to lunch and forgot to `stupf aus`
```shell
stupf aus --at 11:51:00
```

#### Yesterday, I went home and forgot to `stupf aus`
```shell
stupf aus --at 2026-04-03T18:00:00
```
note the `T` in between the date and the time.

#### Yesterday, I had a late working session, that I forgot to log
You cannot `stupf ein --at` yesterday.
Instead do
```shell
stupf log -s2026-04-03T21:05:00 -e2026-04-03T21:30:00
```

#### I worked over midnight
`stupf` is working day-wise.
Please `stupf out` at midnight for yesterday and `stupf ein` again, today.

#### I am tired of running `stupf show` all the time
Keep a shell open with
```shell
watch -n1 "stupf show"
```
This will display your working time and update it every second.

## Other useful command
- You can cancel and remove started or finished `stupf` sessions with `stupf cancel` and `stupf rm`, respectively. Read the documentation with `stupf rm --help` (instead of using the `-h` option ).
- With `stupf meta`, you can set useful things like daily due hours, yearly days of vacation, and more.
- With `stupf vacation` and `stupf holidays`, you can list and set vacation and holidays, respectively.
- For Germany, `stupf holidays` has a special feature to fetch the holidays from the internet for your state for the current year - please double-check, because there may be company-specific additional rules.

## Where is the Data Base Stored?
When starting `stupf` for the first time, you are asked for a target directory to store the data base.
This directory is stored under `~/.config/stupf.cfg`.
As of version 0.2.1, there is only the directory listed in that file and nothing else.
You can change the directory at any time and move your data base accordingly.

