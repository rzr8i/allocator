mod mem;
use std::{
    env,
    io::{self, Write},
    process::exit,
};

use crate::mem::{AllocationStrategy, Memory};

fn main() {
    if env::args().count() < 2 {
        eprintln!("Usage: allocator <MAX>");
        exit(1);
    }

    let max_str = env::args().nth(1).unwrap();
    let max_mem: u128 = max_str
        .parse()
        .expect("Invalid number provided for max amount of memroy");

    let mut mem = Memory::new(max_mem);

    loop {
        print!("allocator> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let mut tokens = input.trim().split(" ");

        match tokens.next().map(str::to_uppercase) {
            Some(token) => match token.as_str() {
                "QUIT" => break,
                "RQ" => {
                    const USAGE: &str =
                        "Usage: RQ <process_name> <req_size> <alloc_strategy:F/B/W>";
                    let result = || -> Result<(), String> {
                        let process_name = tokens.next().ok_or(USAGE)?;
                        let req_size: u128 =
                            tokens.next().ok_or(USAGE)?.parse().map_err(|_| USAGE)?;
                        let strat_str = tokens.next().ok_or(USAGE)?.to_uppercase();
                        let strat = match strat_str.as_str() {
                            "F" => Some(AllocationStrategy::FirstFit),
                            "B" => Some(AllocationStrategy::BestFit),
                            "W" => Some(AllocationStrategy::WorstFit),
                            _ => None,
                        }
                        .ok_or(USAGE)?;
                        mem.request(process_name, req_size, strat)?;
                        Ok(())
                    }();

                    if let Err(e) = result {
                        println!("{}", e);
                    }
                }
                "RL" => {
                    tokens
                        .next()
                        .map(|p| mem.release(p))
                        .unwrap_or_else(|| println!("Usage: RL <process_name>"));
                }
                "C" => mem.compact(),
                "STAT" => mem.status(),
                _ => println!("Invalid command"),
            },
            None => println!("Invalid command"),
        }
    }
}
