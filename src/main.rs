mod app;
mod timer;
mod settings;
mod tasks;

/*
.with_icon(
                // NOTE: Adding an icon is optional
                eframe::icon_data::from_png_bytes(
                    &include_bytes!("../assets/favicon-512x512.png")[..],
                )
                .expect("Failed to load icon"),
            )

*/

fn main() -> eframe::Result {
    println!("Hello, world!");

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 300.0])
            .with_min_inner_size([300.0, 220.0]),
        ..Default::default()
    };
    eframe::run_native(
        "pomodoro",
        native_options,
        Box::new(|cc| Ok(Box::new(app::TemplateApp::new(cc)))),
    )
}
