mod app;
mod timer;
mod settings;
mod tasks;
mod style;
mod stats;
mod ui;

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 300.0])
            .with_min_inner_size([300.0, 220.0]),
        ..Default::default()
    };
    eframe::run_native(
        "pomodoro",
        native_options,
        Box::new(|cc| Ok(Box::new(app::PomodoroApp::new(cc)))),
    )
}
