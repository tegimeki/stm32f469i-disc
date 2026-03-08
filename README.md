stm32f469i-disc
===============
Board support package for the STM32F469I-DISCOVERY kit.

Peripheral Support
------------------
- [x] Green, Orange, Red, Blue user LEDs
- [x] 16MB SDRAM on FMC interface
- [x] OTM8009A LCD
- [x] SDIO microSD card slot (4-bit; see [SDIO clock speeds](docs/SDIO-CLOCK-SPEEDS.md))
- [ ] FT6206 touch controller (i2c)
- [ ] Other on-board peripherals

Examples
--------
- `gpio_hal_blinky` – cycle LEDs
- `fmc_sdram_test` – SDRAM test (requires `--features fmc_sdram_test` or `defmt`)
- `display_dsi_lcd` – DSI LCD (requires `--features display_dsi_lcd` or `defmt`)
- `sdio_raw_test` – SD card raw block read, 10 MiB at 1 MHz (requires `--features defmt`)
- `sdio_speed_sweep` – SDIO clock speed sweep; see [docs/SDIO-CLOCK-SPEEDS.md](docs/SDIO-CLOCK-SPEEDS.md) (requires `--features sdio-speed-test,defmt`)

Build/run examples (with defmt for logging):
  cargo run --example sdio_raw_test --target thumbv7em-none-eabihf --features defmt
  cargo run --example sdio_speed_sweep --target thumbv7em-none-eabihf --features sdio-speed-test,defmt

Credits
-------
Thanks to the authors of [stm32f429i-disc](https://github.com/stm32-rs/stm32f429i-disc.git) and [stm32f407g-disc](https://github.com/stm32-rs/stm32f407g-disc.git) crates for solid starting points.

License
-------

[0-clause BSD license](LICENSE-0BSD.txt).
