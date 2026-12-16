# To-Do

<img width="1028" height="759" alt="To-do" src="https://github.com/user-attachments/assets/d2a57c7f-eb30-4b25-a7b0-c0483d5f9fa0" />

A to-do app for Windows with a desktop window (GUI) and a command line (CLI) that share the same task list. The CLI is built twice, once with Thor and once with dry-cli, so you can compare the two.

Running from source requires Ruby 4.0 from RubyInstaller with the Devkit (MSYS2).

## Using the window

Double-click `todo-gui.bat`. The first run may take a while because it installs the required gems.

| To do this | Do this |
|---|---|
| Add a task | Type in the card at the top and press Enter. Pick the due date from the calendar |
| Complete / reopen | Click the circle, or press Space |
| Edit, add a note | Double-click, press Enter, or click the pencil that appears when you hover over a row |
| Delete | Press Del, or click the trash can that appears when you hover over a row |
| Select several rows | Ctrl+click or Shift+click. Ctrl+A selects all |
| Undo | Click "Undo" in the notification bar, or press Ctrl+Z in the list (last action only) |
| Search / new task | Ctrl+F / Ctrl+N |
| Switch the left menu | Ctrl+1 to Ctrl+4 |

Tasks are grouped as Overdue, Today, Upcoming, No due date and Done. Within a group, tasks that are due sooner and have a higher priority come first.

The window code is split into parts under `lib/todo/gui/`. Colors and fonts are set at the top of `theme.rb`.
The app uses Noto Sans KR and falls back to Malgun Gothic if it is not installed.

## Language

Korean and English are supported. At first the app follows the Windows display language (English unless it is Korean). Once you choose a language, the app remembers it.

- **Window**: click `한국어  English` at the bottom left. The change is immediate.
- **Command line**: run `ruby bin/todo-thor lang en` or `lang ko`. The window shares this setting and picks it up the next time it opens.
- **Just this once**: set the `TODO_LANG` environment variable to `ko` or `en`. It takes priority over the saved setting.

The setting is saved in `settings.json`, in the same folder as the task file. All interface text is in `lib/todo/lang.rb`.
Due dates accept both `tomorrow` and `내일`, whatever the display language is.

## Using the command line

```powershell
bundle install

ruby bin/todo-thor add Buy milk -p high -d tomorrow
ruby bin/todo-thor list --pending
ruby bin/todo-thor done 1
ruby bin/todo-thor remove 1 -y
ruby bin/todo-thor menu
```

Replace `todo-thor` with `todo-dry` and everything works the same way. For help on a command, add `--help`, as in `add --help`.

Tasks are saved in `data/tasks.json`. To use another file, put its path in the `TODO_FILE` environment variable.

## Gems

| Gem | Version | Used in |
|---|---|---|
| thor | 1.5.0 | `bin/todo-thor`, `lib/todo/thor_cli.rb` |
| dry-cli | 1.4.1 | `bin/todo-dry`, `lib/todo/dry_cli.rb` |
| tty-prompt | 0.23.1 | Menu and delete confirmation, `lib/todo/interactive.rb` |
| tty-table | 0.12.0 | Task table, `lib/todo/view.rb` |
| tk | 0.6.0 | Window, `lib/todo/gui.rb` and `lib/todo/gui/` |

Tasks are stored by `lib/todo/store.rb`, which the window and both CLIs share.

## Building a single executable

```powershell
gem install ocran -v 1.5.1
ruby packaging/build_exe.rb
```

This creates `Todo.exe` and `THIRD-PARTY-NOTICES.txt` in `dist/`. Ruby and Tcl/Tk are included, so the app is designed to run on 64-bit Windows without Ruby installed.
The executable contains only the window, not the command-line tools. When you share it, include the notices file.

The executable keeps its tasks and settings in `%APPDATA%\yhlee\Todo`, separate from the `data/` folder used when running from source.

## Tests

```powershell
bundle exec rake
```

The GUI tests open a real but transparent window, so keyboard focus may move briefly while they run.

## Notes for Windows and Ruby 4.0

- **fiddle**: no longer a default gem as of Ruby 4.0. Without it in the Gemfile, tty-prompt fails with a `LoadError`.
- **Korean input**: `prompt.ask` garbles Korean text on Windows. The app uses `prompt.reader.read_line(label, raw: false)` instead.
- **Long titles**: tty-table switches to a vertical layout when a table is wider than the screen, so titles are wrapped beforehand.
- **tk gem**: it has to be compiled. The RubyInstaller Devkit (MSYS2) needs gcc and Tk.
- **ttk image elements**: the center of an image is tiled, not stretched. Small images can freeze the window for several seconds, so do not reduce the size used in `Theme.slice`.

## License

Released under the [MIT License](LICENSE). Copyright (c) 2026 yhlee <lightgo1320@gmail.com>

The gems, Ruby and Tcl/Tk are not included in this source and have their own licenses. An executable that bundles them must be distributed with `THIRD-PARTY-NOTICES.txt`.
No font files are included anywhere. The app uses the fonts installed on the PC.
