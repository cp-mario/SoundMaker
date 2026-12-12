use crate::audio::Player;
use crate::engine;
use crate::rng::Rng;
use crate::sound::{slider_lock, wave_combo, Locks, Preset, SoundSettings};
use eframe::egui::{self, Color32, Context, FontId, RichText, Stroke};
use egui::CornerRadius;

// Paleta oscura estilo app nativa.
pub const BG: Color32 = Color32::from_rgb(22, 24, 31);
pub const PANEL: Color32 = Color32::from_rgb(32, 35, 46);
pub const PANEL2: Color32 = Color32::from_rgb(40, 44, 57);
pub const BORDER: Color32 = Color32::from_rgb(58, 62, 78);
pub const TEXT: Color32 = Color32::from_rgb(232, 234, 242);
pub const MUTED: Color32 = Color32::from_rgb(158, 164, 184);
pub const ACCENT: Color32 = Color32::from_rgb(64, 156, 255);
pub const ACCENT2: Color32 = Color32::from_rgb(88, 205, 255);
pub const GREEN: Color32 = Color32::from_rgb(110, 231, 160);
pub const RED: Color32 = Color32::from_rgb(255, 120, 120);

pub const BTN_H: f32 = 38.0;
/// Alto de los controles de la barra superior: más bajo que BTN_H.
pub const TOP_H: f32 = 32.0;

/// Mensajes cortos de estado (copiar, cargar, guardar o error) para la barra superior.
#[derive(Default)]
struct Status {
    text: String,
    error: bool,
}

pub fn apply_dark_style(ctx: &Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = Color32::from_rgb(16, 17, 23);
    style.visuals.faint_bg_color = PANEL2;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.selection.bg_fill = ACCENT;
    style.visuals.selection.stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.noninteractive.bg_fill = PANEL;
    style.visuals.widgets.noninteractive.weak_bg_fill = PANEL2;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.inactive.bg_fill = PANEL2;
    style.visuals.widgets.inactive.weak_bg_fill = PANEL2;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(52, 58, 74);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    style.visuals.widgets.active.bg_fill = ACCENT;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.open.bg_fill = Color32::from_rgb(52, 58, 74);
    style.visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    // Rounded corners on every widget and popup.
    style.visuals.window_corner_radius = CornerRadius::same(6);
    style.visuals.menu_corner_radius = CornerRadius::same(6);
    style.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(6);
    style.visuals.widgets.open.corner_radius = CornerRadius::same(6);
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(14.0, 7.0);
    style.spacing.window_margin = egui::Margin::same(14);
    style.spacing.menu_margin = egui::Margin::same(10);
    // La barra de desplazamiento ocupa su espacio: no tapa las tarjetas.
    style.spacing.scroll.floating = false;
    style.spacing.scroll.bar_width = 10.0;
    style.text_styles.insert(egui::TextStyle::Heading, FontId::proportional(21.0));
    style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(16.0));
    style.text_styles.insert(egui::TextStyle::Button, FontId::proportional(15.0));
    style.text_styles.insert(egui::TextStyle::Small, FontId::proportional(13.0));
    // Igual tamaño con el ratón encima que sin él: nada se expande al pasar el cursor.
    style.visuals.widgets.hovered.expansion = 0.0;
    style.visuals.widgets.active.expansion = 0.0;
    style.visuals.widgets.inactive.expansion = 0.0;
    style.visuals.widgets.noninteractive.expansion = 0.0;
    style.visuals.widgets.open.expansion = 0.0;
    ctx.set_style(style);
}

fn primary_btn(ui: &mut egui::Ui, text: &str) -> bool {
    let btn = egui::Button::new(RichText::new(text).color(Color32::WHITE).strong())
        .fill(ACCENT)
        .min_size(egui::vec2(150.0, BTN_H))
        .corner_radius(CornerRadius::same(6));
    ui.add(btn).clicked()
}

fn ghost_btn(ui: &mut egui::Ui, text: &str) -> bool {
    let btn = egui::Button::new(RichText::new(text).color(TEXT))
        .fill(PANEL2)
        .min_size(egui::vec2(0.0, TOP_H))
        .corner_radius(CornerRadius::same(6));
    ui.add(btn).clicked()
}

fn small_btn(ui: &mut egui::Ui, text: &str, tip: &str) -> bool {
    let btn = egui::Button::new(RichText::new(text).color(TEXT))
        .fill(PANEL2)
        .min_size(egui::vec2(32.0, TOP_H))
        .corner_radius(CornerRadius::same(6));
    ui.add(btn).on_hover_text(tip).clicked()
}

/// Botón cuadrado de icono (Info). Sin texto: solo el símbolo.
fn icon_btn(ui: &mut egui::Ui, text: &str, active: bool, tip: &str) -> bool {
    let btn = egui::Button::new(
        RichText::new(text)
            .size(16.0)
            .strong()
            .color(if active { Color32::WHITE } else { TEXT }),
    )
    .fill(if active { ACCENT } else { PANEL2 })
    .min_size(egui::vec2(28.0, 28.0))
    .corner_radius(CornerRadius::same(6));
    ui.add(btn).on_hover_text(tip).clicked()
}

pub struct SoundApp {
    settings: SoundSettings,
    // Copia del sonido inicial (preset elegido, código cargado o aleatorio
    // total). «Aleatorio en preset» siempre parte de aquí, nunca del
    // resultado anterior, para que las variaciones no se acumulen.
    base_settings: SoundSettings,
    locks: Locks,
    presets: Vec<Preset>,
    selected_preset: Option<String>,
    player: Player,
    preview_mono: Vec<f32>,
    preview_stereo: Vec<f32>,
    import_text: String,
    rng: Rng,
    pending_preset: Option<usize>,
    playhead: f32,
    playing: bool,
    show_info: bool,
    status: Status,
    last_audio_error: String,
    // Tamaño de la ventana en el último frame y frames extra para recolocar
    // los paneles: al redimensionar, egui no repinta solo y el contenido
    // quedaba cortado hasta mover el ratón.
    last_screen: egui::Vec2,
    settle_frames: u8,
}

impl SoundApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_dark_style(&cc.egui_ctx);
        let all = crate::sound::presets();
        let first = all.first().map(|p| p.settings).unwrap_or_default();
        let mut app = Self {
            settings: first,
            base_settings: first,
            locks: Locks::default(),
            presets: all,
            selected_preset: crate::sound::presets().first().map(|p| p.name.to_string()),
            player: Player::new(),
            preview_mono: Vec::new(),
            preview_stereo: Vec::new(),
            import_text: String::new(),
            rng: Rng::new(0xC0FFEE),
            pending_preset: None,
            playhead: 0.0,
            playing: false,
            show_info: false,
            status: Status::default(),
            last_audio_error: String::new(),
            last_screen: egui::Vec2::ZERO,
            settle_frames: 0,
        };
        app.regenerate_preview();
        app
    }

    fn say(&mut self, text: impl Into<String>) {
        self.status = Status { text: text.into(), error: false };
    }

    fn fail(&mut self, text: impl Into<String>) {
        self.status = Status { text: text.into(), error: true };
    }

    fn regenerate_preview(&mut self) {
        // Un sonido nuevo no se puede seguir reproduciendo con el buffer viejo.
        if self.playing {
            self.stop();
        }
        self.preview_stereo = engine::render(&self.settings);
        self.preview_mono = self
            .preview_stereo
            .chunks_exact(2)
            .map(|c| (c[0] + c[1]) * 0.5)
            .collect();
        self.playhead = 0.0;
    }

    fn play(&mut self) {
        if self.preview_stereo.is_empty() {
            self.regenerate_preview();
        }
        match self.player.play_at(&self.preview_stereo, 0.0) {
            Ok(()) => {
                self.playhead = 0.0;
                self.playing = true;
                if self.status.error {
                    self.status = Status::default();
                }
            }
            Err(e) => {
                self.playing = false;
                self.fail(format!("Could not play the sound: {e}"));
            }
        }
    }

    fn stop(&mut self) {
        self.player.stop();
        self.playing = false;
        self.playhead = 0.0;
    }

    fn randomize_total(&mut self) {
        let seed = self.rng.next_u64();
        let mut r = Rng::new(seed);
        self.settings = SoundSettings::random(&mut r, self.locks, &self.settings);
        self.settings.seed = seed;
        self.base_settings = self.settings;
        self.selected_preset = None;
        self.regenerate_preview();
    }

    fn randomize_in_preset(&mut self) {
        // Siempre desde el sonido inicial guardado, no desde el resultado
        // anterior: así las variaciones no se alejan poco a poco del preset.
        let mut start = self.base_settings;
        // Los parámetros bloqueados conservan su valor actual (no el inicial).
        start.keep_locked(&self.settings, &self.locks);
        self.settings = start;
        let seed = self.rng.next_u64();
        let mut r = Rng::new(seed);
        self.settings.randomize_around(&mut r, self.locks);
        self.settings.seed = seed;
        self.regenerate_preview();
    }

    fn apply_preset(&mut self, idx: usize) {
        if let Some((name, settings, _label)) = self.presets.get(idx).map(|p| p.as_parts()) {
            self.settings = settings;
            self.base_settings = settings;
            self.selected_preset = Some(name.to_string());
            self.regenerate_preview();
        }
    }

    fn download(&mut self) {
        if self.preview_stereo.is_empty() {
            self.regenerate_preview();
        }
        match crate::wav::download_wav(&self.preview_stereo, "sound.wav") {
            Ok(name) => self.say(format!("Saved {name}")),
            Err(e) => self.fail(format!("Could not save the WAV: {e}")),
        }
    }

    fn copy_share(&mut self, ctx: &Context) {
        let code = self.settings.to_share_string();
        ctx.copy_text(code);
        self.say("Code copied to the clipboard.");
    }

    fn import_share(&mut self) {
        let text = self.import_text.trim().to_string();
        if text.is_empty() {
            self.fail("Paste a code first.");
            return;
        }
        match SoundSettings::from_share_string(&text) {
            Some(s) => {
                self.settings = s;
                self.base_settings = s;
                self.selected_preset = None;
                self.import_text.clear();
                self.regenerate_preview();
                self.say("Code loaded.");
            }
            None => self.fail("That code is not valid."),
        }
    }

    fn draw_waveform(&mut self, ui: &mut egui::Ui, height: f32) {
        let (rect, _resp) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(16, 18, 25));
        painter.rect_stroke(
            rect,
            CornerRadius::same(6),
            Stroke::new(1.0_f32, BORDER),
            egui::StrokeKind::Inside,
        );
        let mid = rect.center().y;
        painter.line_segment(
            [egui::pos2(rect.left() + 6.0, mid), egui::pos2(rect.right() - 6.0, mid)],
            Stroke::new(1.0_f32, Color32::from_rgb(74, 80, 102)),
        );
        if self.preview_mono.is_empty() || rect.width() < 8.0 {
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, "No sound", FontId::proportional(15.0), MUTED);
            return;
        }
        let w = rect.width() - 12.0;
        let h = (rect.height() * 0.44).max(4.0);
        let n = self.preview_mono.len();
        let cols = (w as usize).max(1);
        let mut pts_lo: Vec<egui::Pos2> = Vec::with_capacity(cols + 1);
        let mut pts_hi: Vec<egui::Pos2> = Vec::with_capacity(cols + 1);
        for c in 0..cols {
            let start = c * n / cols;
            let end = ((c + 1) * n / cols).max(start + 1).min(n);
            let mut lo = f32::INFINITY;
            let mut hi = f32::NEG_INFINITY;
            for &v in &self.preview_mono[start..end.min(n)] {
                lo = lo.min(v);
                hi = hi.max(v);
            }
            if !lo.is_finite() {
                lo = 0.0;
                hi = 0.0;
            }
            let x = rect.left() + 6.0 + c as f32 * (w / cols as f32);
            pts_lo.push(egui::pos2(x, mid - lo * h));
            pts_hi.push(egui::pos2(x, mid - hi * h));
        }
        for c in 0..cols {
            painter.line_segment([pts_hi[c], pts_lo[c]], Stroke::new(1.6_f32, ACCENT2));
        }
        let total = self.preview_mono.len() as f32 / engine::SAMPLE_RATE as f32;
        let mut env_pts: Vec<egui::Pos2> = Vec::with_capacity(cols + 1);
        for c in 0..=cols {
            let t = c as f32 / cols as f32 * total;
            let v = env_at(t, &self.settings);
            let x = rect.left() + 6.0 + c as f32 * (w / cols as f32);
            env_pts.push(egui::pos2(x, mid - v * h * self.settings.volume));
        }
        if env_pts.len() > 1 {
            painter.add(egui::Shape::line(env_pts, Stroke::new(1.8_f32, GREEN)));
        }
        // Indicador de progreso: solo se ve mientras el sonido suena.
        if self.playing {
            let dur = total.max(0.001);
            let frac = (self.playhead / dur).clamp(0.0, 1.0);
            let head_x = (rect.left() + 6.0 + frac * w).clamp(rect.left() + 6.0, rect.right() - 6.0);
            let head_top = rect.top() + 3.0;
            let head_bot = rect.bottom() - 4.0;
            let tri_h = 9.0;
            painter.line_segment(
                [egui::pos2(head_x, head_top + tri_h), egui::pos2(head_x, head_bot)],
                Stroke::new(2.0_f32, Color32::WHITE),
            );
            // Triángulo con la punta hacia abajo, en la cabeza de la línea.
            painter.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(head_x - 6.0, head_top),
                    egui::pos2(head_x + 6.0, head_top),
                    egui::pos2(head_x, head_top + tri_h),
                ],
                Color32::WHITE,
                Stroke::NONE,
            ));
        }
        painter.text(
            egui::pos2(rect.right() - 10.0, rect.bottom() - 6.0),
            egui::Align2::RIGHT_BOTTOM,
            format!("{total:.2} s"),
            FontId::monospace(11.0),
            MUTED,
        );
    }

    fn draw_preset_picker(&mut self, ui: &mut egui::Ui) {
        // Same line and same height as every other button (BTN_H).
        ui.horizontal(|ui| {
            if small_btn(ui, "\u{25c0}", "Previous preset") { self.step_preset(-1); }
            let selected = self.selected_preset.clone();
            let label = self
                .presets
                .iter()
                .find(|p| Some(p.name) == selected.as_deref())
                .map(|p| p.label)
                .unwrap_or("No preset");
            let mut clicked: Option<usize> = None;
            egui::ComboBox::from_id_salt("preset_combo")
                .width(220.0)
                .height(320.0)
                .selected_text(RichText::new(label).size(15.0))
                .show_ui(ui, |ui| {
                    ui.set_width(280.0);
                    egui::ScrollArea::vertical()
                        .id_salt("preset_combo_scroll")
                        .max_height(320.0)
                        .show(ui, |ui| {
                            for (i, pr) in self.presets.iter().enumerate() {
                                let is_sel = selected.as_deref() == Some(pr.name);
                                if ui.selectable_label(is_sel, pr.label).clicked() {
                                    clicked = Some(i);
                                }
                            }
                        });
                });
            if let Some(i) = clicked { self.pending_preset = Some(i); }
            if small_btn(ui, "\u{25b6}", "Next preset") { self.step_preset(1); }
        });
    }

    fn step_preset(&mut self, delta: i32) {
        let n = self.presets.len() as i32;
        if n == 0 { return; }
        let cur = self.selected_preset.as_deref()
            .and_then(|name| self.presets.iter().position(|p| p.name == name))
            .map(|i| i as i32)
            .unwrap_or(0);
        let idx = ((cur + delta) % n + n) % n;
        self.apply_preset(idx as usize);
        self.play();
    }
}

fn env_at(t: f32, s: &SoundSettings) -> f32 {
    let a = s.attack.max(0.0);
    let d = s.decay.max(0.0);
    let r = s.release.max(0.0);
    let dur = s.duration;
    let sus = s.sustain.clamp(0.0, 1.0);
    if t < a {
        if a <= 0.0 { 1.0 } else { t / a }
    } else if t < a + d {
        if d <= 0.0 { sus } else { 1.0 - (1.0 - sus) * ((t - a) / d) }
    } else if t < dur - r {
        sus
    } else if t < dur {
        if r <= 0.0 { sus } else { sus * (1.0 - (t - (dur - r)) / r) }
    } else { 0.0 }
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.label(RichText::new(title).size(16.0).strong().color(TEXT));
    ui.add_space(2.0);
}

fn card_frame(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            section(ui, title);
            add(ui);
        });
}

impl eframe::App for SoundApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Tras un cambio de tamaño, dos frames más dejan los paneles en su sitio.
        let screen = ctx.screen_rect().size();
        if (screen - self.last_screen).length() > 0.5 {
            self.last_screen = screen;
            self.settle_frames = 2;
        }
        if self.settle_frames > 0 {
            self.settle_frames -= 1;
            ctx.request_repaint();
        }
        let gesture = ctx.input(|i| i.pointer.any_click() || i.pointer.any_pressed() || !i.keys_down.is_empty());
        if gesture { self.player.unlock(); }
        if self.playing {
            self.playhead = self.player.position();
            if self.player.is_playing() {
                ctx.request_repaint();
            } else {
                self.playing = false;
                self.playhead = 0.0;
            }
        }
        // Errores del hilo de audio: antes se perdían en silencio.
        let audio_err = self.player.last_error().to_string();
        if !audio_err.is_empty() && audio_err != self.last_audio_error {
            self.last_audio_error = audio_err.clone();
            self.fail(format!("Audio: {audio_err}"));
        }
        if let Some(i) = self.pending_preset.take() {
            self.apply_preset(i);
            self.play();
        }

        // Info window (rights note lives here, not in a footer bar).
        if self.show_info {
            let mut open = self.show_info;
            let mut close_info = false;
            egui::Window::new("About Sound Maker")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(440.0)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("\u{1f50a} Sound Maker").size(20.0).strong());
                    });
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label("The sounds you generate are 100% yours.");
                    ui.label("You can use, share and sell them with no royalties and no credit needed.");
                    ui.add_space(6.0);
                    ui.label("Everything is synthesized in your browser. There are no third-party samples and no copyrighted audio.");
                    ui.add_space(10.0);
                    ui.vertical_centered(|ui| {
                        if primary_btn(ui, "Close") { close_info = true; }
                    });
                });
            if close_info || !open { self.show_info = false; }
        }

        // Top bar in its own panel. It only takes a strip at the top.
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(PANEL)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 8)),
            )
            .show(ctx, |ui| {
                // Controles compactos y todos del mismo alto en esta barra.
                ui.spacing_mut().interact_size.y = TOP_H;
                ui.spacing_mut().button_padding = egui::vec2(10.0, 4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("\u{1f50a} Sound Maker").size(20.0).strong().color(TEXT));
                    if icon_btn(ui, "i", self.show_info, "About this app and the license") {
                        self.show_info = !self.show_info;
                    }
                    // Estado de la última acción, a la derecha.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !self.status.text.is_empty() {
                            let color = if self.status.error { RED } else { GREEN };
                            ui.label(RichText::new(&self.status.text).size(13.0).color(color));
                        }
                    });
                });
                ui.add_space(6.0);
                // Controls row: Play left of the presets, share code beside WAV.
                // Todos los controles miden TOP_H, así la fila queda alineada.
                ui.horizontal_wrapped(|ui| {
                    // Play: same height as all the other buttons.
                    let icon = if self.playing { "\u{23f9}" } else { "\u{25b6}" };
                    let btn = egui::Button::new(
                        RichText::new(icon).size(18.0).color(Color32::WHITE).strong(),
                    )
                    .fill(if self.playing { PANEL2 } else { ACCENT })
                    .min_size(egui::vec2(38.0, TOP_H))
                    .corner_radius(CornerRadius::same(6));
                    if ui.add(btn).on_hover_text(if self.playing { "Stop" } else { "Play" }).clicked() {
                        if self.playing { self.stop(); } else { self.play(); }
                    }
                    self.draw_preset_picker(ui);
                    ui.separator();
                    if ghost_btn(ui, "\u{1f3b2} Random in preset") {
                        self.randomize_in_preset();
                        self.play();
                    }
                    if ghost_btn(ui, "\u{1f3b2}\u{2728} Full random") {
                        self.randomize_total();
                        self.play();
                    }
                    if ghost_btn(ui, "\u{2b07} WAV") { self.download(); }
                    ui.separator();
                    // Share sound, beside the WAV export.
                    if ghost_btn(ui, "Copy code") { self.copy_share(ctx); }
                    // add_sized: el campo mide lo mismo que los botones (TOP_H).
                    let field = ui.add_sized(
                        [190.0, TOP_H],
                        egui::TextEdit::singleline(&mut self.import_text)
                            .margin(egui::Margin::symmetric(8, 6))
                            .hint_text("Paste a code..."),
                    );
                    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ghost_btn(ui, "Load") || enter { self.import_share(); }
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);

            egui::ScrollArea::vertical()
                .id_salt("main_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let content_w = ui.available_width();
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(content_w);
                        let before = self.settings;

                        self.draw_waveform(ui, 150.0);
                        ui.add_space(10.0);

                        // Dos columnas solo si cada tarjeta cabe entera
                        // (candado + nombre + slider + valor).
                        let two_col = content_w > 900.0;
                        let draw_left = |ui: &mut egui::Ui, app: &mut SoundApp| {
                            card_frame(ui, "Wave and pitch", |ui| {
                                wave_combo(ui, &mut app.settings.wave, &mut app.locks.wave);
                                slider_lock(ui, "Start frequency", &mut app.settings.freq_start, 20.0..=4000.0, &mut app.locks.freq_start, "Low ↔ high sound at the start.", |v| format!("{v:.0} Hz"));
                                slider_lock(ui, "End frequency", &mut app.settings.freq_end, 20.0..=4000.0, &mut app.locks.freq_end, "Where the pitch goes: a laser falls, a jump rises.", |v| format!("{v:.0} Hz"));
                                slider_lock(ui, "Slide curve", &mut app.settings.slide_curve, -1.0..=1.0, &mut app.locks.slide_curve, "Shape of the pitch change: straight, fast at the start, or late.", |v| format!("{v:+.2}"));
                                slider_lock(ui, "Sub oscillator", &mut app.settings.sub_mix, 0.0..=1.0, &mut app.locks.sub_mix, "A sine one octave below. Adds body and depth.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Duty start", &mut app.settings.duty, 0.02..=0.98, &mut app.locks.duty, "Width of the square wave. It changes the timbre.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Duty end", &mut app.settings.duty_end, 0.02..=0.98, &mut app.locks.duty_end, "Width at the end of the sound.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Duration", &mut app.settings.duration, 0.03..=2.5, &mut app.locks.duration, "How long the sound lasts in total.", |v| format!("{v:.2} s"));
                            });
                            ui.add_space(10.0);
                            card_frame(ui, "Volume and envelope", |ui| {
                                slider_lock(ui, "Volume", &mut app.settings.volume, 0.0..=1.0, &mut app.locks.volume, "Overall volume.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Attack", &mut app.settings.attack, 0.0..=0.5, &mut app.locks.attack, "How fast the volume rises at the start.", |v| format!("{v:.3} s"));
                                slider_lock(ui, "Decay", &mut app.settings.decay, 0.0..=1.0, &mut app.locks.decay, "Initial drop to the sustain level.", |v| format!("{v:.2} s"));
                                slider_lock(ui, "Sustain", &mut app.settings.sustain, 0.0..=1.0, &mut app.locks.sustain, "Level while it plays, before it fades out.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Release", &mut app.settings.release, 0.0..=1.0, &mut app.locks.release, "How fast it fades out at the end.", |v| format!("{v:.2} s"));
                            });
                        };
                        let draw_effects = |ui: &mut egui::Ui, app: &mut SoundApp| {
                            card_frame(ui, "Pitch movement", |ui| {
                                slider_lock(ui, "Vibrato (depth)", &mut app.settings.vibrato_depth, 0.0..=1.0, &mut app.locks.vibrato_depth, "The pitch wobbles: 0 = no wobble.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Vibrato (speed)", &mut app.settings.vibrato_freq, 0.0..=30.0, &mut app.locks.vibrato_freq, "Times per second the pitch wobbles.", |v| format!("{v:.0} Hz"));
                                slider_lock(ui, "Pitch push", &mut app.settings.pitch_env_amount, -1.0..=1.0, &mut app.locks.pitch_env_amount, "Fast rise/fall at the start (laser, shot).", |v| format!("{v:+.2}"));
                                slider_lock(ui, "Push (time)", &mut app.settings.pitch_env_time, 0.0..=0.5, &mut app.locks.pitch_env_time, "How long the initial pitch push lasts.", |v| format!("{v:.2} s"));
                                slider_lock(ui, "Pitch jump (amount)", &mut app.settings.pitch_jump_amount, -1.0..=1.0, &mut app.locks.pitch_jump_amount, "Alternating pitch jump, in octaves.", |v| format!("{v:+.2}"));
                                slider_lock(ui, "Pitch jump (interval)", &mut app.settings.pitch_jump_interval, 0.0..=0.5, &mut app.locks.pitch_jump_interval, "How often the pitch alternates. 0 = no jump.", |v| format!("{v:.2} s"));
                                slider_lock(ui, "Tremolo (depth)", &mut app.settings.tremolo_depth, 0.0..=1.0, &mut app.locks.tremolo_depth, "The volume pulses: 0 = no pulsing.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Tremolo (speed)", &mut app.settings.tremolo_freq, 0.0..=30.0, &mut app.locks.tremolo_freq, "Times per second the volume pulses.", |v| format!("{v:.0} Hz"));
                            });
                            ui.add_space(10.0);
                            card_frame(ui, "Texture and space", |ui| {
                                slider_lock(ui, "Noise mix", &mut app.settings.noise_level, 0.0..=1.0, &mut app.locks.noise_level, "Amount of noise: explosions and dirty sound.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Noise (cutoff)", &mut app.settings.noise_cutoff, 50.0..=16000.0, &mut app.locks.noise_cutoff, "Lower or higher noise.", |v| format!("{v:.0} Hz"));
                                slider_lock(ui, "Low-pass filter", &mut app.settings.filter_cutoff, 80.0..=20000.0, &mut app.locks.filter_cutoff, "Cuts the highs: it sounds muffled or underwater.", |v| format!("{v:.0} Hz"));
                                slider_lock(ui, "Filter sweep", &mut app.settings.filter_sweep, -1.0..=1.0, &mut app.locks.filter_sweep, "The filter opens or closes during the sound.", |v| format!("{v:+.2}"));
                                slider_lock(ui, "Distortion", &mut app.settings.distortion, 0.0..=1.0, &mut app.locks.distortion, "Raspy guitar-like sound.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Echo (time)", &mut app.settings.echo_time, 0.0..=1.0, &mut app.locks.echo_time, "Sound repeat. 0 = no echo.", |v| format!("{v:.2} s"));
                                slider_lock(ui, "Echo (repeat)", &mut app.settings.echo_feedback, 0.0..=0.9, &mut app.locks.echo_feedback, "How many times the echo repeats.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Reverb (mix)", &mut app.settings.reverb_mix, 0.0..=1.0, &mut app.locks.reverb_mix, "Room tail. 0 = dry sound.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Reverb (decay)", &mut app.settings.reverb_decay, 0.05..=1.5, &mut app.locks.reverb_decay, "How long the room tail lasts.", |v| format!("{v:.2} s"));
                                slider_lock(ui, "Chorus (depth)", &mut app.settings.chorus_depth, 0.0..=1.0, &mut app.locks.chorus_depth, "A detuned copy of the sound. 0 = no chorus.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Chorus (speed)", &mut app.settings.chorus_rate, 0.1..=10.0, &mut app.locks.chorus_rate, "How fast the detuned copy moves.", |v| format!("{v:.1} Hz"));
                                slider_lock(ui, "Bitcrush (8-bit)", &mut app.settings.bitcrush, 0.0..=1.0, &mut app.locks.bitcrush, "Crushed retro digital sound.", |v| format!("{:.0}%", v * 100.0));
                                slider_lock(ui, "Pan (left ↔ right)", &mut app.settings.pan, -1.0..=1.0, &mut app.locks.pan, "Sounds more to the left or to the right.", |v| if v < -0.05 { "Left".into() } else if v > 0.05 { "Right".into() } else { "Center".into() });
                                slider_lock(ui, "End pan", &mut app.settings.pan_end, -1.0..=1.0, &mut app.locks.pan_end, "Where the sound moves by the end.", |v| if v < -0.05 { "Left".into() } else if v > 0.05 { "Right".into() } else { "Center".into() });
                            });
                        };

                        if two_col {
                            ui.columns(2, |cols| {
                                draw_left(&mut cols[0], self);
                                draw_effects(&mut cols[1], self);
                            });
                        } else {
                            draw_left(ui, self);
                            ui.add_space(10.0);
                            draw_effects(ui, self);
                        }

                        // Un solo render por cambio: antes se hacía dos veces.
                        if self.settings != before {
                            self.regenerate_preview();
                        }
                    });
                });
        });
    }
}
