# Eschaton

A crypto secure proof of work waiting utility running on a virtual machine from the 1970s.

It's waiting for a 64x32 monochrome bitmap to appear from pseudo-random noise generated on a 700Hz CHIP-8 VM.

Unless a bug happens, this program will likely never halt. But there is a possibility. Who knows.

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
  -s, --seed <SEED>
          RNG seed. If not provided, a random seed is drawn from OS entropy
  -r, --screen-refresh-rate <SCREEN_REFRESH_RATE>
          Screen refresh rate in Hz [default: 60]
  -c, --cpu-clock-rate <CPU_CLOCK_RATE>
          CPU clock rate in Hz (instructions per second) [default: 700]
  -h, --help
          Print help
```
