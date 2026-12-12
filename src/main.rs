#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1500.0, 900.0])
            .with_min_inner_size([1000.0, 640.0])
            .with_title("Sound Maker")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../icon.png"))
                    .unwrap_or_default(),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "Sound Maker",
        options,
        Box::new(|cc| Ok(sound_maker::make_app(cc))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast;
    install_panic_hook();
    let web_options = eframe::WebOptions::default();
    wasm_bindgen_futures::spawn_local(async move {
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("the_canvas"))
            .and_then(|el| el.dyn_into::<web_sys::HtmlCanvasElement>().ok());
        let Some(canvas) = canvas else {
            return;
        };
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(sound_maker::make_app(cc))),
            )
            .await;
        if let Err(e) = result {
            let _msg = e.as_string().unwrap_or_else(|| "unknown error".to_string());
        }
    });
}

/// En el navegador un fallo antes dejaba la pantalla en blanco, sin pistas.
#[cfg(target_arch = "wasm32")]
fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let text = format!("Sound Maker stopped: {info}");
        web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(&text));
    }));
}
