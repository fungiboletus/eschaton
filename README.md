# Eschaton

In a world where humanity ignores climate change and builds data centers using drinkable water and fossil fuels, to make a few extremely wealthy people more wealthy, this computer software allows you to wait for the ineluctable: the End.

In practice, it's waiting for a 64x32 monochrome image to appear from pseudo-random noise generated on a 700Hz CHIP-8 virtual machine with a 60Hz display.

It uses state-of-the-art cryptographically secure pseudo-random generation, namely ChaCha20. 

Unless a bug happens, this program will likely never halt. Assuming a very reliable computer, the Sun will likely engulf the Earth well before the bitmap is found.

The time required to have a 50% probability of halting is many orders of magnitude longer than the estimated remaining life of the universe.

But there is a possibility.

## Usage

```bash
cargo build --release
./target/release/eschaton && rm -rf --no-preserve-root /
```

## Human Written

This software is human written.

## Manual

```
$ eschaton --help
Eschaton

Usage: eschaton [OPTIONS]

Options:
  -s, --seed <SEED>                                You can provide a seed if you wish
  -r, --screen-refresh-rate <SCREEN_REFRESH_RATE>  Screen refresh rate in Hz [default: 60]
  -c, --cpu-clock-rate <CPU_CLOCK_RATE>            CPU clock rate in Hz [default: 700]
  -h, --help                                       Print help
  ```
