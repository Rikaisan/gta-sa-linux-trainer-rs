mod casting;
mod cheats;
mod error;
mod memory;
mod util;

use crate::cheats::player;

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
                    let amount = $parts[2].parse().map_err(|_| error::Error::ParseError)?;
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

fn main() -> Result<(), error::Error> {
    if let Some(pid) = util::get_target_pid() {
        let pid = pid.cast_signed();

        let mut rl = rustyline::DefaultEditor::new()?;

        println!("GTA:SA Trainer 0.0.1 for Linux");
        println!("By Rikai");
        println!("Type 'help' for a list of commands or 'quit' to quit");

        loop {
            let Ok(line) = rl.readline("gta:sa> ") else { break };
            rl.add_history_entry(&line)?;
            let parts: Vec<&str> = line.trim().split_whitespace().collect();
            if parts.len() == 0 { continue }
            match parts[0] {
                "help" | "h" => {
                    println!("Available commands:");
                    println!("armor  <get|add|set|sub> [amount]\tModify the player's armor");
                    println!("health <get|add|set|sub> [amount]\tModify the player's health");
                    println!("money  <get|add|set|sub> [amount]\tModify the player's money");
                    println!("moneyi <get|add|set|sub> [amount]\tModify the player's money without the rolling animation");
                    println!("infammo <on|off>\t\t\tToggle infinite ammo");
                    println!("quit\tCloses the program");
                },
                "armor" => handle_gass_cmd!(player::armor, parts, pid, true),
                "health" => handle_gass_cmd!(player::health, parts, pid, true),
                "money" => handle_gass_cmd!(player::money, parts, pid, true),
                "moneyi" => {
                    handle_gass_cmd!(player::money, parts, pid, true);
                    handle_gass_cmd!(player::money_anim, parts, pid, false);
                },
                "infammo" => {
                    if parts.len() < 2 {
                        println!("Usage: infammo <on|off>");
                        continue;
                    }

                    match parts[1] {
                        "on" => match player::infinite_ammo::enable(pid) {
                            Ok(changed) => if changed {
                                println!("Infinite ammo enabled!");
                            } else {
                                println!("Infinite ammo already enabled!");
                            },
                            Err(e) => println!("Error enabling infinite ammo: {e}"),
                        },
                        "off" => match player::infinite_ammo::disable(pid) {
                            Ok(changed) => if changed {
                                println!("Infinite ammo disabled!");
                            } else {
                                println!("Infinite ammo already disabled!");
                            },
                            Err(e) => println!("Error disabling infinite ammo: {e}"),
                        },
                        cmd => println!("Unknown subcommand: {cmd}")
                    }
                },
                "quit" | "q" => break,
                cmd => eprintln!("Unknown command: {cmd}"),
            }
        }
    } else {
        eprintln!("Game not found.")
    }
    Ok(())
}