pub mod app;
pub mod audio;
pub mod engine;
pub mod rng;
pub mod sound;
pub mod wav;

/// Punto de entrada común: crea la app egui.
pub fn make_app(cc: &eframe::CreationContext<'_>) -> Box<dyn eframe::App> {
    Box::new(app::SoundApp::new(cc))
}
