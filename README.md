## Starter project for stm32f4xx-hal

Simple blinker program for STM32F401 Black Pill that uses stm32f4xx-hal v0.2.7 crate.

Features:

* Tuned for STM32F401. See Cargo.toml, .cargo/config.toml, memory.x.
* Support for probe-rs flashing/vscode debug
* Support for defmt RTT output and panic handler
* Also added embedded-hal crates v1.0 and v0.2.7 for generic trait bounds.
* probe-attach*.sh scripts for attaching probe-rs to a runnung MC. **CHANGE BINARY NAME!**
* openocd configuration for STM32F4. See openocd.cfg, openocd.gdb, .cargo/config.toml
* some extra features in .cargo/config.toml
* minimal tuning for zed and vscode editors
