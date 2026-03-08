# SDIO clock speeds on STM32F469I-DISCO

The on-board microSD slot is driven over SDIO at configurable data-transfer frequencies. This doc records tested speeds and how to run the speed sweep.

## Tested frequencies

The HAL supports up to 48 MHz; we test only up to **24 MHz** because 48 MHz is known to cause SDIO clock issues on STM32F4 in practice.

| Frequency | Status | Notes |
|----------|--------|--------|
| 1 MHz    | Tested | Default; most reliable |
| 4 MHz    | Tested | |
| 8 MHz    | Tested | |
| 12 MHz   | Tested | |
| 24 MHz   | Tested | HAL practical max we use |

Copy sweep results from the example output into the table above when you run the sweep.

## When to run the sweep

- **Optional.** Only run when you want to characterize your specific SD card or find the highest stable speed.
- Repeated runs can stress the card; use sparingly.
- **Tradeoffs:** Lower MHz = more reliable, less wear; higher MHz = faster, may timeout on some cards.

## How to run

- **Raw read test (10 MiB at 1 MHz):**  
  `cargo run --example sdio_raw_test --target thumbv7em-none-eabihf --features defmt`

- **Full speed sweep (1, 4, 8, 12, 24 MHz + 10 MiB at 1 MHz):**  
  `cargo run --example sdio_speed_sweep --target thumbv7em-none-eabihf --features sdio-speed-test,defmt`

- **Single frequency (e.g. 4 MHz only):**  
  `cargo run --example sdio_speed_sweep --target thumbv7em-none-eabihf --features sdio-speed-test,defmt,sweep-4mhz`  
  Use `sweep-1mhz`, `sweep-4mhz`, `sweep-8mhz`, `sweep-12mhz`, or `sweep-24mhz` as needed.

Requires a microSD card in the slot. Output is over defmt/RTT; use a debug probe to view it.
