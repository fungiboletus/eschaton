use std::time::Duration;

use clap::Parser;
use tokio::time::{Instant, MissedTickBehavior, interval};

mod controller;
mod load;
mod machine;
mod matcher;

use crate::controller::{cycle, handle_timers};
use crate::load::load_rom;
use crate::machine::{Machine, Rand};
use crate::matcher::eschaton_detector;
use rand::SeedableRng;

/// CHIP-8 emulator.
#[derive(Parser)]
struct Args {
    /// RNG seed. If not provided, a random seed is drawn from OS entropy.
    #[arg(short = 's', long)]
    seed: Option<String>,

    /// Screen refresh rate in Hz.
    #[arg(short = 'r', long, default_value_t = 60)]
    screen_refresh_rate: u32,

    /// CPU clock rate in Hz (instructions per second).
    #[arg(short = 'c', long, default_value_t = 700)]
    cpu_clock_rate: u32,
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let args = Args::parse();
    let mut machine = init_machine(&args)?;

    run(&mut machine, args.cpu_clock_rate, args.screen_refresh_rate).await?;
    eprintln!("prout");
    Ok(())
}

fn init_machine(args: &Args) -> color_eyre::Result<Machine> {
    let mut machine = Machine::default();
    load_rom(&mut machine.memory)?;

    machine.rand = match args.seed {
        Some(ref seed) => rand_seeder::Seeder::from(seed).into_rng(),
        None => Rand::try_from_rng(&mut rand::rngs::SysRng)?,
    };

    Ok(machine)
}

async fn run(
    machine: &mut Machine,
    cpu_clock_rate: u32,
    screen_clock_rate: u32,
) -> color_eyre::Result<()> {
    assert!(cpu_clock_rate > 0, "CPU clock rate must be positive");
    assert!(screen_clock_rate > 0, "Screen clock rate must be positive");

    let cpu_duration = Duration::from_secs_f64(1.0 / cpu_clock_rate as f64);
    let screen_duration = Duration::from_secs_f64(1.0 / screen_clock_rate as f64);

    let mut tokio_interval = interval(screen_duration);
    tokio_interval.set_missed_tick_behavior(MissedTickBehavior::Skip);

    let mut cpu_accumulator = Duration::ZERO;
    let mut timer_accumulator = Duration::ZERO;
    let mut current_time = Instant::now();
    let max_frame_time = Duration::from_millis(25);

    loop {
        let new_time = Instant::now();
        let mut frame_time = new_time.duration_since(current_time);
        current_time = new_time;

        if frame_time > max_frame_time {
            frame_time = max_frame_time;
        }
        cpu_accumulator += frame_time;
        timer_accumulator += frame_time;

        while cpu_accumulator >= cpu_duration {
            if !cycle(machine) {
                panic!("Machine halted!");
            }
            cpu_accumulator -= cpu_duration;
            // No need to cycle fast when waiting for a key
            if machine.key_wait {
                break;
            }
        }

        while timer_accumulator >= screen_duration {
            handle_timers(machine);
            if machine.display_changed {
                if eschaton_detector(&machine.display) {
                    return Ok(());
                }
                machine.display_changed = false;
            }
            timer_accumulator -= screen_duration;
        }

        tokio_interval.tick().await;
    }
}
