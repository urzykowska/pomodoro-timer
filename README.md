# Pomodoro

A desktop time-management app built around the Pomodoro technique: work in focused blocks, separated by short breaks, with a longer break after few blocks. There are many digital Pomodoro timers available, but they all, in my opinion, have a few flaws, the most notable being: almost no customization, which I hate, or payment in the app to unlock full functionality, which I hate even more. This app includes an almost fully customizable interface, and also a task list and weekly productivity statistics.

Written in Rust with egui/eframe.

### Main screen (with settings)
![Main screen](./docs/main.png)

### Customize window
![Customize](./docs/customize.png)

### Tasks window
![Tasks](./docs/tasks.png)

### Statistics window
![Statistics](./docs/statistics.png)

### Example customized screen
![Example](./docs/example.png)

Here: "customized" option clicked, so the grid and element borders are clearly visible.

## Features

### Timer
- Three phases: **work**, **short break** and **long break**.
- Configurable length of each phase and the number of work blocks before a long break.
- Start / Pause / Resume, Reset and Skip.
- Optional automatic start of the next phase.
- The app icon bounces in the Dock (macOS) / flashes in the taskbar when a phase ends.

### Tasks
- Add tasks (Enter or the **Add** button), mark them as done, delete them.
- Finished tasks are crossed out; **Clear done** removes all of them at once.
- The list is saved to `tasks.json` after every change, so nothing is lost when the app closes.

### Statistics
- Every completed work block is recorded in `history.json`.
- Weekly bar chart of productive time per day, with today highlighted.
- Weekly total, daily average and number of work blocks.
- Browse previous weeks with `<` / `>`.
- For the current week, the daily average is taken over the days so far (on Wednesday: Monday–Wednesday).
- Skipped blocks are not counted as productive time.

### Customization
- **Customize mode** (Settings → *customize*):
  - drag elements to move them,
  - drag the corner handle to scale the text,
  - double-click an element to edit its style,
  - double-click empty space to edit the app background.
- Per element: font, font size, text colour, background colour, margin and padding (each side separately), border (visibility, colour, thickness) and corner radius.
- App background: solid colour or an image (PNG / JPEG) chosen with the system file dialog.
- **Snap to grid** with adjustable grid size.
- **Saved layouts**: store the whole appearance under a name, load or delete it later.
- **Default** button restores the original look and centred layout.

## Building and running

```bash
# run in debug mode
cargo run

# run an optimised build (recommended for normal use)
cargo run --release

# run the unit tests
cargo test

# lint
cargo clippy
```

`tasks.json` and `history.json` are created in the folder the app is started from. With `cargo run` that is the project folder.

## How to use

1. Press **Start** to begin a work block. The same button becomes **Pause** / **Resume**.
2. **Skip** ends the current phase early; **Reset** returns to the first work block.
3. Use the menu bar to open **Settings**, **Tasks** and **Stats**. All three are floating windows that can be moved around.
4. To change the look, open **Settings** and tick **customize**. Then:
   - drag elements to rearrange them (they snap to the grid when released, if *Snap to grid* is on),
   - drag the small corner handle to resize the text,
   - double-click an element or the background to open its editor.
5. Save a look you like under **Layouts → Save**. **Default** brings back the original layout.

## Project structure

```
src/
├── main.rs              entry point: window options, starts eframe
├── app.rs               PomodoroApp: state, loading/saving, per-frame update()
├── app/                 one file per window (methods on PomodoroApp)
│   ├── timer_view.rs        main screen: background, grid, the six timer elements
│   ├── tasks_window.rs      task list window
│   ├── stats_window.rs      statistics window
│   ├── settings_window.rs   settings, customize options, saved layouts
│   └── editor_windows.rs    element / background edit windows
├── ui.rs                reusable widgets (no app state)
├── ui/
│   ├── elements.rs          element window & frame, default layout, dragging, snapping, scaling
│   ├── editors.rs           margin editor, background editor
│   └── chart.rs             weekly bar chart
├── timer.rs             timer state machine (no UI code)
├── tasks.rs             task list + JSON load/save
├── stats.rs             work history, weekly statistics + JSON load/save
├── settings.rs          timer settings, element ids, styles of all elements
└── style.rs             style types: font, colours, background, margins, border
```

## Tests
The logic modules (`timer`, `tasks`, `stats`) do not depend on egui, so they can be unit-tested without opening a window.

`cargo test` runs unit tests for:

- **timer**:
  - pause does not count paused time,
  - a phase ends exactly once,
  - a long break comes after N work blocks,
  - actions in the wrong state do nothing,
  - changing settings mid-phase has no effect,
  - a zero in the settings does not crash;
- **tasks**:
  - adding, removing, toggling and clearing tasks,
  - ids are never reused,
  - save/load round trip,
  - missing file and broken file handling;
- **stats**:
  - sessions go to the right day and week,
  - daily average for past, current and future weeks,
  - time formatting,
  - save/load round trip.

## Dependencies

| Crate | Purpose |
|---|---|
| `eframe` / `egui` 0.33 | window and GUI |
| `egui_extras` 0.33 | image loading for the background |
| `image` 0.25 | PNG / JPEG decoding |
| `serde`, `serde_json` | saving tasks and history as JSON |
| `chrono` | dates, weeks and timestamps for statistics |
| `rfd` | native file dialog for choosing a background image |

`eframe`, `egui` and `egui_extras` must always use the same version.

# LLM usage
Most of the code was written by me, although some of the features were co-created by an LLM:
- background editing window;
- the 'default' button and custom layouts;
- grid;
- after creating statistics, I asked an LLM to generate code for the same UI window as for settings and for tasks;
- some debugging and code fixes;
All of the code was reviewed by me, I tested it in the app, it works how intended.

After adding all of the UI the app.rs file was >1000 lines long, so I asked an LLM to divide it into smaller files. The code interference was not huge at all, I think all of it was just a logical derivation of what had been in app.rs (I reviewed all of it).

The tests are entirely AI-made.

This README has also been mostly generated by an LLM.
