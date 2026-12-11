mod error;

use lib::{cheats::player, util};
use crate::error::Error;

macro_rules! handle_gass_cmd {
    ($($path_segment: ident)::*, $parts: ident, $pid: expr, $verbose: expr) => {
        {
            let name = $($path_segment)::*::NAME;
            if $parts.len() < 2 {
                println!("Usage: {name} <get|add|set|sub> [amount]");
                continue;
            }
            match $parts[1] {
                "get" => {
                    let result = $($path_segment)::*::get($pid);
                    if $verbose {
                        match result {
                            Ok(value) => println!("{name}: {value}"),
                            Err(e) => eprintln!("Couldn't get {name}: {e}"),
                        }
                    }
                },
                "add" | "set" | "sub" => {
                    if $parts.len() < 3 {
                        println!("Usage: {name} {} <amount>", $parts[1]);
                        continue
                    }
                    let amount = $parts[2].parse().map_err(|_| Error::InvalidParse)?;
                    match $parts[1] {
                        "add" => {
                            let result = $($path_segment)::*::add($pid, amount);
                            if $verbose {
                                match result {
                                    Ok(new_value) => println!("{name} added! New amount: {new_value}"),
                                    Err(e) => eprintln!("Couldn't add {name}: {e}"),
                                }
                            }
                        },
                        "set" => {
                            let result = $($path_segment)::*::set($pid, amount);
                            if $verbose {
                                match result {
                                    Ok(new_value) => println!("{name} set! New amount: {new_value}"),
                                    Err(e) => eprintln!("Couldn't set {name}: {e}"),
                                }
                            }
                        },
                        "sub" => {
                            let result = $($path_segment)::*::sub($pid, amount);
                            if $verbose {
                                match result {
                                    Ok(new_value) => println!("{name} subtracted! New amount: {new_value}"),
                                    Err(e) => eprintln!("Couldn't subtract {name}: {e}"),
                                }
                            }
                        },
                        _ => unreachable!()
                    }
                },
                cmd => eprintln!("Unknown subcommand: {cmd}")
            }
        }
    };
}

macro_rules! handle_enabler {
    ($cmd: literal, $($path_segment: ident)::*, $parts: ident, $pid: expr) => {
        {
            if $parts.len() < 2 {
                println!("Usage: {} <on|off>", $cmd);
                continue;
            }

            let name = $($path_segment)::*::NAME;

            match $parts[1] {
                "on" => match $($path_segment)::*::enable($pid) {
                    Ok(changed) => if changed {
                        println!("{name} enabled!");
                    } else {
                        println!("{name} already enabled!");
                    },
                    Err(e) => println!("Error enabling {name}: {e}"),
                },
                "off" => match $($path_segment)::*::disable($pid) {
                    Ok(changed) => if changed {
                        println!("{name} disabled!");
                    } else {
                        println!("{name} already disabled!");
                    },
                    Err(e) => println!("Error disabling {name}: {e}"),
                },
                cmd => println!("Unknown subcommand: {cmd}")
            }
        }
    };
}

fn main() -> Result<(), error::Error> {
    if let Some(pid) = util::get_gta_sa_pid() {
        let pid = pid.cast_signed();

        let mut rl = rustyline::DefaultEditor::new()?;

        println!("GTA:SA Trainer 0.0.1 for Linux");
        println!("By Rikai");
        println!("Type 'help' for a list of commands or 'quit' to quit");

        while let Ok(line) = rl.readline("gta:sa> ") {
            rl.add_history_entry(&line)?;
            let parts: Vec<&str> = line.split_whitespace().filter(|p| !p.is_empty()).collect();
            if parts.is_empty() { continue }
            match parts[0] {
                "help" | "h" => {
                    println!("Available commands:");
                    println!("armor  <get|add|set|sub> [amount]\tModify the player's armor");
                    println!("health <get|add|set|sub> [amount]\tModify the player's health");
                    println!("money  <get|add|set|sub> [amount]\tModify the player's money");
                    println!("moneyi <get|add|set|sub> [amount]\tModify the player's money without the rolling animation");
                    println!("infammo <on|off>\t\t\tToggle infinite ammo");
                    println!("dupammo <on|off>\t\t\tToggle duplicate ammo");
                    println!("quit\tCloses the program");
                },
                "armor" => handle_gass_cmd!(player::armor, parts, pid, true),
                "health" => handle_gass_cmd!(player::health, parts, pid, true),
                "money" => handle_gass_cmd!(player::money, parts, pid, true),
                "moneyi" => {
                    handle_gass_cmd!(player::money, parts, pid, true);
                    handle_gass_cmd!(player::money_anim, parts, pid, false);
                },
                "infammo" => handle_enabler!("infammo", player::infinite_ammo, parts, pid),
                "dupammo" => handle_enabler!("dupammo", player::duplicate_ammo, parts, pid),
                "." => match player::duplicate_ammo::try_find_aob(pid) {
                    Ok(finds) => println!("Found matches at: {finds:#X?}"),
                    Err(e) => println!("Error trying to find matches: {e}"),
                },
                "quit" | "q" => break,
                cmd => eprintln!("Unknown command: {cmd}"),
            }
        }
    } else {
        eprintln!("Game not found.");
    }
    Ok(())
}