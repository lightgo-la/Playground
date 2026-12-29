# Pour-Over Brew Assistant

<img src="assets/icon.png" width="72" alt="">

A desktop recipe calculator and timer for pour-over coffee, written in Rust with [iced](https://github.com/iced-rs/iced).
It tells you how much water to pour, when to pour it, and when to stop.

![Brewing: the first pour at 1:18, with the kettle pouring and 27 seconds until the next pour](docs/brewing.png)

| Bloom | Done |
|---|---|
| ![The bloom, with bubbles on the coffee bed](docs/bloom.png) | ![A full server with steam rising from it](docs/done.png) |

## The screen

The window is split like the drink. The latte side holds the recipe, the espresso side runs the brew.

- **Readable from the kettle.** Your hands are busy and you stand a step away, so the clock is the largest thing on
  screen. Above it is what to do now, below it is what comes next.
- **The drawing follows the timer.** Coffee rises in the server to the amount you should have poured by now, and the
  current target is marked on the glass. A bigger dose makes a deeper coffee bed.
- **One main button.** It reads Start, Pause, Resume or Brew another cup, depending on where you are.
- **You don't have to watch.** A short chime plays when a step changes and a longer one when the brew is done. Turn them
  off at the bottom right. Sound is Windows only.
- **Two keys.** Space starts and pauses, R resets. They are ignored while you type.

## The recipe

![Before starting: 20 g of coffee at 1:15, 300 ml of water in three steps](docs/ready.png)

Set the dose (10 to 40 g) and the ratio (1:12 to 1:18), and the water for every step is worked out for you. The recipe
and the sound setting are saved to `%APPDATA%\coffee-brew-timer\settings.json` as you change them. **Default** goes back
to the starting recipe, and **Undo** takes that back.

## Ask AI

![A recipe for two cups with the reason for the change below the input](docs/suggestion.png)

*Shown with a sample reply.*

Type your beans, the taste you want, or how the last cup turned out. The dose, ratio, temperature, grind and pour
schedule change together, and a line below says why. If the answer arrives while you are brewing, it waits for the next
cup.

Suggestions are written by AI and can be wrong, so check the recipe before you brew. This uses the Claude API and needs
a sign-in or an API key. Everything else works without one.

    ant auth login   # or set ANTHROPIC_API_KEY, ant CLI: https://platform.claude.com/docs/en/cli-sdks-libraries/cli/quickstart

What you type and the current recipe are sent to the API.

## Running it

Needs Rust 1.94.1 or later. Made for Windows and tested only there; the fonts are Malgun Gothic and Bahnschrift, which
come with Windows.

    cargo run --release
    cargo test

## Code

| File | What it does |
|---|---|
| [`app.rs`](src/app.rs) | State, messages and keyboard shortcuts |
| [`recipe.rs`](src/recipe.rs) | Water and time for each step |
| [`view.rs`](src/view.rs), [`style.rs`](src/style.rs) | Layout, colors and fonts |
| [`scene.rs`](src/scene.rs) | The dripper and server, drawn on a canvas |
| [`barista.rs`](src/barista.rs) | Recipe suggestions |
| [`settings.rs`](src/settings.rs), [`sound.rs`](src/sound.rs) | Saved settings and chimes |

## License

[Apache License 2.0](LICENSE). The libraries it uses are listed with their licenses in
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt). Include both files when you share the executable.
