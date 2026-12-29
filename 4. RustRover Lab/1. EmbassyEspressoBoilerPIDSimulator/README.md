# Embassy Espresso Boiler PID Simulator

A desktop simulator of an espresso machine boiler, written in Rust. The heater is run by real
[Embassy](https://embassy.dev) async tasks: the firmware is a separate `no_std` crate, and the app gives it a clock, pins
and a boiler to control.

![Pulling a shot at 5x speed: the boiler has dipped to 88.6 °C and the PID is at 55% duty](docs/shot.png)

*Two minutes in, a shot is pulled. Cold water flows in, the temperature dips and the PID turns the heater back up.*

## What you can try

- **Pull a shot.** Cold water replaces what leaves the boiler. Watch the dip, then turn it off and watch the recovery.
- **Switch to steam.** The button goes through the firmware's falling-edge interrupt and 50 ms debounce, and the target
  moves from 93 °C to 135 °C.
- **Tune the PID while it runs.** Kp, Ki and Kd take effect on the next sample. The bars show what each term adds.
- **Break it.** Inject an overheat fault and the safety cutoff takes over.
- **Control time.** Pause, run at 1x, 2x or 5x, or start again cold (25 °C) or preheated (90 °C).

## Safety cutoff

![The boiler at 157 °C with the heater forced off and the heater task marked as faulted](docs/cutoff.png)

At 145 °C the firmware forces the heater off and keeps it off. Cooling down is not enough to restart it: you have to clear
the cutoff, and that is refused while the boiler is still too hot. A sensor that reads NaN also counts as too hot. In the
picture the temperature keeps rising because the injected fault adds heat of its own.

## Options & Calculate

![Boiler options on the left, calculated results on the right](docs/options.png)

Heater power, water volume, brass mass, heat loss, room temperature, both targets and the shot can be changed, and they
apply to the running simulation right away.

**Calculate** runs the same firmware from a cold start: heat up, hold for five minutes, pull a shot, recover, switch to
steam. Change something and calculate again to see the previous result next to the new one. The default boiler gives:

| | |
|---|---|
| Heat-up to brew target | 57.3 s |
| Overshoot | 1.77 °C |
| Power to hold 93 °C | 136 W |
| Drop during a 28 s shot | 4.93 °C |
| Recovery after the shot | 44.0 s |

## How it works

| Task | Wakes on | Does |
|---|---|---|
| `temp_sensor` | a 200 ms ticker | Reads the boiler temperature and signals it |
| `pid_heater` | a new temperature, a command or the next PWM edge | PID, 1 s slow PWM on the SSR pin, safety cutoff |
| `mode_switch` | a falling edge on the button pin | Debounces and signals the new target |

The app runs these tasks on Embassy's executor with its own time driver. The clock only moves when the simulator moves it,
which is what makes pausing, changing speed and repeatable tests possible. The boiler is a simple model with two parts
that store heat, the heating element and the water with its brass body.

The firmware reaches its pins and sensor only through traits, mostly from `embedded-hal`, and compiles for the RP2040's
core (`thumbv6m-none-eabi`). There is no RP2040 binary yet and it has not run on hardware. The log panel looks like a
defmt console, but on the desktop the messages come through the `log` crate.

**This is a simulator.** Don't connect the code to a real heater without an independent thermal fuse. A cutoff in software
is not enough on its own.

## Running it

Needs Rust 1.95 or later. Tested on Windows only.

    cargo run --release
    cargo test

`pwsh -File package.ps1` builds a copy to share in `dist`, with the license files next to the executable. It needs
PowerShell 7 and Python.

## Code

| Path | What it does |
|---|---|
| [`firmware/src/tasks.rs`](firmware/src/tasks.rs) | The three tasks and the signals between them |
| [`firmware/src/pid.rs`](firmware/src/pid.rs), [`pwm.rs`](firmware/src/pwm.rs) | PID with anti-windup, slow PWM |
| [`src/sim/plant.rs`](src/sim/plant.rs) | The boiler's heat model |
| [`src/sim/clock.rs`](src/sim/clock.rs), [`board.rs`](src/sim/board.rs) | Virtual clock, pins and sensor |
| [`src/sim/calc.rs`](src/sim/calc.rs) | The Calculate run |
| [`src/ui`](src/ui) | The window, drawn with [egui](https://github.com/emilk/egui) |

## License

[Apache License 2.0](LICENSE). The libraries and fonts it uses are listed with their licenses in
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt). Include both files when you share the executable.
