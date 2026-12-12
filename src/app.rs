use crate::audio::Player;
use crate::engine;
use crate::rng::Rng;
use crate::sound::{slider_lock, wave_combo, Locks, Preset, SoundSettings, TEMP_LABEL, TEMP_NAME};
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


/// Una configuración del historial de la sesión.
#[derive(Clone)]
struct HistEntry {
    label: String,
    settings: SoundSettings,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum ExportFormat {
    #[default]
    Wav16,
    Wav8,
    Flac,
}

impl ExportFormat {
    fn all() -> &'static [ExportFormat] {
        &[ExportFormat::Wav16, ExportFormat::Wav8, ExportFormat::Flac]
    }
    fn label(&self) -> &'static str {
        match self {
            ExportFormat::Wav16 => "WAV 16-bit",
            ExportFormat::Wav8 => "WAV 8-bit",
            ExportFormat::Flac => "FLAC",
        }
    }
    fn ext(&self) -> &'static str {
        match self {
            ExportFormat::Wav16 | ExportFormat::Wav8 => "wav",
            ExportFormat::Flac => "flac",
        }
    }
    fn mime(&self) -> &'static str {
        match self {
            ExportFormat::Wav16 | ExportFormat::Wav8 => "audio/wav",
            ExportFormat::Flac => "audio/flac",
        }
    }
}

enum PresetAction {
    Select(usize),
    ToggleFav(String),
}

#[allow(dead_code)]
enum HistAction {
    Load(usize),
    Copy(usize),
    Download(usize),
    Clear,
}

/// Etiqueta legible para un nombre de archivo: minúsculas, guiones.
fn file_stem(label: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    let mut cur = String::new();
    for c in label.to_lowercase().chars() {
        if c.is_alphanumeric() {
            cur.push(c);
        } else if !cur.is_empty() {
            words.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    if words.is_empty() {
        "sound".to_string()
    } else {
        words.join("-")
    }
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
    /// Texto leído de un archivo en web; se carga al inicio del siguiente frame.
    pending_file_text: Option<String>,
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
    // Historial para deshacer/rehacer y el panel de últimas configuraciones.
    // Los candados no se guardan: la sesión empieza siempre sin ninguno.
    undo_stack: Vec<SoundSettings>,
    redo_stack: Vec<SoundSettings>,
    history: Vec<HistEntry>,
    favorites: Vec<String>,
    favorites_only: bool,
    preset_search: String,
    preset_search_focused: bool,
    import_focused: bool,
    show_history: bool,
    export_format: ExportFormat,
    slider_active: bool,
    // Preset temporal de la sesión («Use as preset»): visible en la lista,
    // base de laser variaciones, y no se guarda al salir.
    temp_preset: Option<SoundSettings>,
    base_label: Option<String>,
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
            pending_file_text: None,
            rng: Rng::new(0xC0FFEE),
            pending_preset: None,
            playhead: 0.0,
            playing: false,
            show_info: false,
            status: Status::default(),
            last_audio_error: String::new(),
            last_screen: egui::Vec2::ZERO,
            settle_frames: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            history: Vec::new(),
            favorites: Vec::new(),
            favorites_only: false,
            preset_search: String::new(),
            preset_search_focused: false,
            import_focused: false,
            show_history: false,
            export_format: ExportFormat::default(),
            slider_active: false,
            temp_preset: None,
            base_label: crate::sound::presets().first().map(|p| p.name.to_string()),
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

    fn push_undo_snapshot(&mut self, snap: SoundSettings) {
        if self.undo_stack.last() == Some(&snap) {
            return;
        }
        self.undo_stack.push(snap);
        if self.undo_stack.len() > 100 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn push_history(&mut self, label: String) {
        if let Some(last) = self.history.last() {
            if last.settings == self.settings {
                return;
            }
        }
        self.history.push(HistEntry { label, settings: self.settings });
        if self.history.len() > 100 {
            self.history.remove(0);
        }
    }

    fn preset_list(&self) -> Vec<(String, String, SoundSettings)> {
        let mut v: Vec<(String, String, SoundSettings)> = self
            .presets
            .iter()
            .map(|p| (p.name.to_string(), p.label.to_string(), p.settings))
            .collect();
        if let Some(t) = self.temp_preset {
            v.insert(0, (TEMP_NAME.to_string(), TEMP_LABEL.to_string(), t));
        }
        v
    }

    fn label_of(&self, name: &str) -> String {
        self.preset_list()
            .iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, l, _)| l.clone())
            .unwrap_or_else(|| "Custom sound".to_string())
    }

    fn current_label_text(&self) -> String {
        if let Some(n) = &self.selected_preset {
            let l = self.label_of(n);
            if self.settings == self.base_settings {
                l
            } else {
                format!("{l} *")
            }
        } else if self.settings == self.base_settings {
            "Custom sound".to_string()
        } else {
            "Edited sound".to_string()
        }
    }

    /// Al editar un parámetro, el nombre del preset deja de ser el original
    /// (vuelve si el sonido regresa a la base con deshacer).
    fn mark_edited(&mut self) {
        if self.settings == self.base_settings {
            self.selected_preset = self.base_label.clone();
        } else {
            self.selected_preset = None;
        }
    }

    fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.settings);
            self.settings = prev;
            self.mark_edited();
            self.regenerate_preview();
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.settings);
            self.settings = next;
            self.mark_edited();
            self.regenerate_preview();
        }
    }

    fn seek_to(&mut self, t: f32) {
        match self.player.play_at(&self.preview_stereo, t) {
            Ok(()) => {
                self.playing = true;
                self.playhead = t;
            }
            Err(e) => self.fail(format!("Could not play the sound: {e}")),
        }
    }

    fn encode_samples(&self, samples: &[f32]) -> Vec<u8> {
        match self.export_format {
            ExportFormat::Wav16 => crate::wav::encode_wav(samples),
            ExportFormat::Wav8 => crate::wav::encode_wav8(samples),
            ExportFormat::Flac => crate::wav::encode_flac(samples),
        }
    }

    fn download_name(&self, ext: &str) -> String {
        let base = self
            .selected_preset
            .as_deref()
            .map(|n| self.label_of(n))
            .unwrap_or_else(|| "sound".to_string());
        format!("{}.{ext}", file_stem(&base))
    }

    /// Guarda bytes: en escritorio pregunta la ruta con el diálogo del
    /// sistema (nunca sobrescribe en silencio); en web descarga el archivo.
    fn save_bytes(&mut self, bytes: &[u8], filename: &str, ext: &str, mime: &str, kind: &str) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = mime;
            let picked = rfd::FileDialog::new()
                .set_file_name(filename)
                .add_filter(kind, &[ext])
                .save_file();
            match picked {
                Some(path) => match std::fs::write(&path, bytes) {
                    Ok(()) => self.say(format!("Saved {}", path.display())),
                    Err(e) => self.fail(format!("Could not save: {e}")),
                },
                None => self.say("Save cancelled."),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (ext, kind);
            match crate::wav::download_bytes(bytes, filename, mime) {
                Ok(name) => self.say(format!("Saved {name}")),
                Err(e) => self.fail(format!("Could not save: {e}")),
            }
        }
    }

    fn download_audio(&mut self) {
        if self.preview_stereo.is_empty() {
            self.regenerate_preview();
        }
        let bytes = self.encode_samples(&self.preview_stereo);
        let name = self.download_name(self.export_format.ext());
        self.save_bytes(&bytes, &name, self.export_format.ext(), self.export_format.mime(), "Audio");
    }

    fn download_settings_audio(&mut self, s: &SoundSettings, label: &str) {
        let samples = engine::render(s);
        let bytes = self.encode_samples(&samples);
        let name = format!("{}.{}", file_stem(label), self.export_format.ext());
        self.save_bytes(&bytes, &name, self.export_format.ext(), self.export_format.mime(), "Audio");
    }

    fn download_skc(&mut self) {
        let code = self.settings.to_share_string();
        let name = self.download_name("skc");
        self.save_bytes(code.as_bytes(), &name, "skc", "text/plain", "Sound Maker preset");
    }

    /// En escritorio importa el contenido de un .skc (texto plano con el
    /// código). En web, el campo «Paste a code...» acepta el mismo texto.
    #[cfg(not(target_arch = "wasm32"))]
    fn import_skc_file(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Sound Maker preset", &["skc", "txt"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => match SoundSettings::from_share_string(text.trim()) {
                Some(s) => {
                    self.push_undo_snapshot(self.settings);
                    self.settings = s;
                    self.base_settings = s;
                    self.base_label = None;
                    self.selected_preset = None;
                    self.regenerate_preview();
                    self.push_history("Imported .skc".to_string());
                    self.say("Preset loaded.");
                }
                None => self.fail("That file is not a valid preset."),
            },
            Err(e) => self.fail(format!("Could not read the file: {e}")),
        }
    }

    fn toggle_favorite(&mut self, name: &str) {
        if let Some(pos) = self.favorites.iter().position(|f| f == name) {
            self.favorites.remove(pos);
            self.say("Favourite removed.");
        } else {
            self.favorites.push(name.to_string());
            self.say("Favourite added.");
        }
    }

    /// Guarda el sonido actual como preset temporal de la sesión: aparece
    /// en la lista y «Random in preset» varía desde él, como los demás.
    /// No se guarda al salir de la app.
    fn use_as_temp_preset(&mut self) {
        self.push_undo_snapshot(self.settings);
        self.temp_preset = Some(self.settings);
        self.base_settings = self.settings;
        self.base_label = Some(TEMP_NAME.to_string());
        self.selected_preset = Some(TEMP_NAME.to_string());
        self.push_history(TEMP_LABEL.to_string());
        self.say("Stored as the temporary preset for this session.");
    }

    fn randomize_total(&mut self) {
        self.push_undo_snapshot(self.settings);
        let seed = self.rng.next_u64();
        let mut r = Rng::new(seed);
        self.settings = SoundSettings::random(&mut r, self.locks, &self.settings);
        self.settings.seed = seed;
        self.base_settings = self.settings;
        self.base_label = None;
        self.selected_preset = None;
        self.regenerate_preview();
        self.push_history("Full random".to_string());
    }

    fn randomize_in_preset(&mut self) {
        self.push_undo_snapshot(self.settings);
        let base_name = self
            .base_label
            .as_deref()
            .map(|n| self.label_of(n))
            .unwrap_or_else(|| "Custom sound".to_string());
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
        self.push_history(format!("Random in {base_name}"));
    }

    fn apply_preset(&mut self, idx: usize) {
        let list = self.preset_list();
        if let Some((name, label, settings)) = list.get(idx).cloned() {
            self.push_undo_snapshot(self.settings);
            self.settings = settings;
            self.base_settings = settings;
            self.base_label = Some(name.clone());
            self.selected_preset = Some(name);
            self.regenerate_preview();
            self.push_history(label);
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
                self.push_undo_snapshot(self.settings);
                self.settings = s;
                self.base_settings = s;
                self.base_label = None;
                self.selected_preset = None;
                self.import_text.clear();
                self.regenerate_preview();
                self.push_history("Imported code".to_string());
                self.say("Code loaded.");
            }
            None => self.fail("That code is not valid."),
        }
    }

    fn draw_waveform(&mut self, ui: &mut egui::Ui, height: f32) {
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), height),
            egui::Sense::click_and_drag(),
        );
        if resp.dragged() || resp.clicked() {
            if let Some(p) = resp.interact_pointer_pos() {
                let total = self.preview_mono.len() as f32 / engine::SAMPLE_RATE as f32;
                let w = (rect.width() - 12.0).max(1.0);
                let frac = ((p.x - rect.left() - 6.0) / w).clamp(0.0, 1.0);
                self.seek_to(frac * total);
            }
        }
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
        ui.horizontal(|ui| {
            if small_btn(ui, "\u{25c0}", "Previous preset") { self.step_preset(-1); }
            let selected = self.selected_preset.clone().unwrap_or_default();
            let list = self.preset_list();
            let mut label = if selected.is_empty() {
                self.current_label_text()
            } else {
                self.label_of(&selected)
            };
            if !selected.is_empty() && self.settings != self.base_settings {
                label.push_str(" *");
            }
            let mut action: Option<PresetAction> = None;
            egui::ComboBox::from_id_salt("preset_combo")
                .width(220.0)
                .height(360.0)
                .selected_text(RichText::new(label).size(15.0))
                .show_ui(ui, |ui| {
                    ui.set_width(300.0);
                    let search_resp = ui.add(
                        egui::TextEdit::singleline(&mut self.preset_search)
                            .hint_text("Search presets...")
                            .desired_width(f32::INFINITY),
                    );
                    if search_resp.gained_focus() {
                        self.preset_search_focused = true;
                    }
                    if search_resp.lost_focus() {
                        self.preset_search_focused = false;
                    }
                    let fav_label = if self.favorites_only { "★ Favourites only" } else { "☆ All presets" };
                    if ghost_btn(ui, fav_label) {
                        self.favorites_only = !self.favorites_only;
                    }
                    let q = self.preset_search.trim().to_lowercase();
                    let favs = self.favorites.clone();
                    let mut clicked: Option<usize> = None;
                    let mut fav_click: Option<String> = None;
                    egui::ScrollArea::vertical()
                        .id_salt("preset_combo_scroll")
                        .max_height(300.0)
                        .show(ui, |ui| {
                            for (i, (name, lab, _st)) in list.iter().enumerate() {
                                if self.favorites_only && !favs.contains(name) {
                                    continue;
                                }
                                if !q.is_empty()
                                    && !lab.to_lowercase().contains(&q)
                                    && !name.to_lowercase().contains(&q)
                                {
                                    continue;
                                }
                                let is_fav = favs.contains(name);
                                let is_sel = selected == *name;
                                ui.horizontal(|ui| {
                                    let star = if is_fav { "\u{2605}" } else { "\u{2606}" };
                                    let sc = if is_fav {
                                        Color32::from_rgb(255, 190, 60)
                                    } else {
                                        MUTED
                                    };
                                    let b = egui::Button::new(RichText::new(star).size(15.0).color(sc))
                                        .fill(if is_sel { ACCENT } else { PANEL2 })
                                        .min_size(egui::vec2(26.0, 26.0))
                                        .corner_radius(CornerRadius::same(4));
                                    if ui.add(b).on_hover_text("Favourite").clicked() {
                                        fav_click = Some(name.clone());
                                    }
                                    let lbl = if *name == TEMP_NAME {
                                        format!("{lab} (this session)")
                                    } else {
                                        lab.clone()
                                    };
                                    if ui.selectable_label(is_sel, lbl).clicked() {
                                        clicked = Some(i);
                                    }
                                });
                            }
                        });
                    if let Some(n) = fav_click {
                        action = Some(PresetAction::ToggleFav(n));
                    }
                    if let Some(i) = clicked {
                        action = Some(PresetAction::Select(i));
                    }
                });
            if let Some(a) = action {
                match a {
                    PresetAction::Select(i) => self.pending_preset = Some(i),
                    PresetAction::ToggleFav(n) => self.toggle_favorite(&n),
                }
            }
            if small_btn(ui, "\u{25b6}", "Next preset") { self.step_preset(1); }
        });
    }

    fn step_preset(&mut self, delta: i32) {
        let list = self.preset_list();
        let n = list.len() as i32;
        if n == 0 { return; }
        let cur = self.selected_preset.as_deref()
            .and_then(|name| list.iter().position(|(p, _, _)| p == name))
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

        if let Some(text) = self.pending_file_text.take() {
            self.import_text = text;
            self.import_share();
        }
        if let Some(text) = ctx.data(|d| d.get_temp::<String>(egui::Id::new("pending_file_text"))) {
            self.import_text = text;
            self.import_share();
            ctx.data_mut(|d| d.remove::<String>(egui::Id::new("pending_file_text")));
        }

        let typing = self.import_focused
            || self.preset_search_focused
            || ctx.input(|i| {
                i.focused && (i.events.iter().any(|e| matches!(e, egui::Event::Text(_))))
            });
        if !typing {
            if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
                if self.playing {
                    self.stop();
                } else {
                    self.play();
                }
            }
            if ctx.input(|i| i.modifiers.ctrl || i.modifiers.mac_cmd) {
                if ctx.input(|i| i.key_pressed(egui::Key::Z) && i.modifiers.shift) {
                    self.redo();
                } else if ctx.input(|i| i.key_pressed(egui::Key::Y)) {
                    self.redo();
                } else if ctx.input(|i| i.key_pressed(egui::Key::Z)) {
                    self.undo();
                }
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
                self.step_preset(1);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
                self.step_preset(-1);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::R) && i.modifiers.alt) {
                self.randomize_in_preset();
                self.play();
            }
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


        if self.show_history {
            let mut open = true;
            let mut action: Option<HistAction> = None;
            let mut copy_idx: Option<usize> = None;
            egui::Window::new("History")
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(520.0)
                .max_height(420.0)
                .show(ctx, |ui| {
                    if self.history.is_empty() {
                        ui.label("No sounds yet. Pick a preset, randomize or import a code.");
                    }
                    egui::ScrollArea::vertical()
                        .id_salt("history_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let entries: Vec<(usize, String, SoundSettings)> = self.history.iter().enumerate().map(|(i, h)| (i, h.label.clone(), h.settings)).collect();
                            let total = entries.len();
                            let mut play_idx: Option<usize> = None;
                            for (i, lab, _st) in entries.iter().rev() {
                                ui.horizontal(|ui| {
                                    ui.label(format!("{}. {}", total - i, lab));
                                    if ghost_btn(ui, "\u{25b6} Play") {
                                        play_idx = Some(*i);
                                    }
                                    if ghost_btn(ui, "Copy code") {
                                        copy_idx = Some(*i);
                                    }
                                    if ghost_btn(ui, "\u{2b07} Download") {
                                        action = Some(HistAction::Download(*i));
                                    }
                                });
                            }
                            if let Some(i) = play_idx {
                                if let Some(h) = self.history.get(i).cloned() {
                                    self.push_undo_snapshot(self.settings);
                                    self.settings = h.settings;
                                    self.base_settings = h.settings;
                                    self.base_label = None;
                                    self.selected_preset = None;
                                    self.regenerate_preview();
                                    self.play();
                                }
                            }
                        });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Download format:");
                        egui::ComboBox::from_id_salt("history_export_format")
                            .width(110.0)
                            .selected_text(self.export_format.label())
                            .show_ui(ui, |ui| {
                                for f in ExportFormat::all() {
                                    ui.selectable_value(&mut self.export_format, *f, f.label());
                                }
                            });
                    });
                    ui.add_space(6.0);
                    if ghost_btn(ui, "Clear history") {
                        action = Some(HistAction::Clear);
                    }
                });
            if !open {
                self.show_history = false;
            }
            if let Some(i) = copy_idx {
                if let Some(h) = self.history.get(i) {
                    ctx.copy_text(h.settings.to_share_string());
                    self.say("Code copied to the clipboard.");
                }
            }
            match action {
                Some(HistAction::Download(i)) => {
                    if let Some(h) = self.history.get(i).cloned() {
                        self.download_settings_audio(&h.settings, &h.label);
                    }
                }
                Some(HistAction::Clear) => {
                    self.history.clear();
                    self.say("History cleared.");
                }
                _ => {}
            }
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
                    if icon_btn(ui, "\u{21a9}", false, "Undo (Ctrl+Z)") {
                        self.undo();
                    }
                    if icon_btn(ui, "\u{21aa}", false, "Redo (Ctrl+Shift+Z)") {
                        self.redo();
                    }
                    if icon_btn(ui, "\u{2195}", self.show_history, "History (last 100 configurations)") {
                        self.show_history = !self.show_history;
                    }
                    ui.separator();
                    if ghost_btn(ui, "\u{1f3b2} Random in preset") {
                        self.randomize_in_preset();
                        self.play();
                    }
                    if ghost_btn(ui, "\u{1f3b2}\u{2728} Full random") {
                        self.randomize_total();
                        self.play();
                    }
                    egui::ComboBox::from_id_salt("export_format")
                        .width(110.0)
                        .selected_text(self.export_format.label())
                        .show_ui(ui, |ui| {
                            for f in ExportFormat::all() {
                                ui.selectable_value(&mut self.export_format, *f, f.label());
                            }
                        });
                    if ghost_btn(ui, "\u{2b07} Download") {
                        self.download_audio();
                    }
                    if ghost_btn(ui, "Use as preset") {
                        self.use_as_temp_preset();
                    }
                    ui.separator();
                    // Share sound, beside the WAV export.
                    if ghost_btn(ui, "Copy code") { self.copy_share(ctx); }
                    if ghost_btn(ui, "Download code") {
                        self.download_skc();
                    }
                    // add_sized: el campo mide lo mismo que los botones (TOP_H).
                    let field = ui.add_sized(
                        [190.0, TOP_H],
                        egui::TextEdit::singleline(&mut self.import_text)
                            .margin(egui::Margin::symmetric(8, 6))
                            .hint_text("Paste a code..."),
                    );
                    self.import_focused = field.has_focus();
                    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ghost_btn(ui, "Load") || enter { self.import_share(); }
                    if ghost_btn(ui, "Load code from file") {
                        #[cfg(not(target_arch = "wasm32"))]
                        self.import_skc_file();
                        #[cfg(target_arch = "wasm32")]
                        {
                            let ctx2 = ctx.clone();
                            crate::wav::pick_file_text(".skc,.txt,text/plain", move |text| {
                                ctx2.data_mut(|d| d.insert_temp(egui::Id::new("pending_file_text"), text));
                            });
                        }
                    }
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
                        self.slider_active = false;

                        self.draw_waveform(ui, 150.0);
                        ui.add_space(10.0);

                        // Dos columnas solo si cada tarjeta cabe entera
                        // (candado + nombre + slider + valor).
                        let two_col = content_w > 900.0;
                        let draw_left = |ui: &mut egui::Ui, app: &mut SoundApp| {
                            card_frame(ui, "Wave and pitch", |ui| {
                                if wave_combo(ui, &mut app.settings.wave, &mut app.locks.wave) {
                                    app.slider_active = true;
                                }
                                { let (_t, _rel) =                                 slider_lock(ui, "Start frequency", &mut app.settings.freq_start, 20.0..=4000.0, &mut app.locks.freq_start, "Low ↔ high sound at the start.", |v| format!("{v:.0} Hz")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "End frequency", &mut app.settings.freq_end, 20.0..=4000.0, &mut app.locks.freq_end, "Where the pitch goes: a laser falls, a jump rises.", |v| format!("{v:.0} Hz")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Slide curve", &mut app.settings.slide_curve, -1.0..=1.0, &mut app.locks.slide_curve, "Shape of the pitch change: straight, fast at the start, or late.", |v| format!("{v:+.2}")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Sub oscillator", &mut app.settings.sub_mix, 0.0..=1.0, &mut app.locks.sub_mix, "A sine one octave below. Adds body and depth.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Duty start", &mut app.settings.duty, 0.02..=0.98, &mut app.locks.duty, "Width of the square wave. It changes the timbre.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Duty end", &mut app.settings.duty_end, 0.02..=0.98, &mut app.locks.duty_end, "Width at the end of the sound.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Duration", &mut app.settings.duration, 0.03..=2.5, &mut app.locks.duration, "How long the sound lasts in total.", |v| format!("{v:.2} s")); if _rel { app.slider_active = true; } }
                            });
                            ui.add_space(10.0);
                            card_frame(ui, "Volume and envelope", |ui| {
                                { let (_t, _rel) =                                 slider_lock(ui, "Volume", &mut app.settings.volume, 0.0..=1.0, &mut app.locks.volume, "Overall volume.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Attack", &mut app.settings.attack, 0.0..=0.5, &mut app.locks.attack, "How fast the volume rises at the start.", |v| format!("{v:.3} s")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Decay", &mut app.settings.decay, 0.0..=1.0, &mut app.locks.decay, "Initial drop to the sustain level.", |v| format!("{v:.2} s")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Sustain", &mut app.settings.sustain, 0.0..=1.0, &mut app.locks.sustain, "Level while it plays, before it fades out.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Release", &mut app.settings.release, 0.0..=1.0, &mut app.locks.release, "How fast it fades out at the end.", |v| format!("{v:.2} s")); if _rel { app.slider_active = true; } }
                            });
                        };
                        let draw_effects = |ui: &mut egui::Ui, app: &mut SoundApp| {
                            card_frame(ui, "Pitch movement", |ui| {
                                { let (_t, _rel) =                                 slider_lock(ui, "Vibrato (depth)", &mut app.settings.vibrato_depth, 0.0..=1.0, &mut app.locks.vibrato_depth, "The pitch wobbles: 0 = no wobble.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Vibrato (speed)", &mut app.settings.vibrato_freq, 0.0..=30.0, &mut app.locks.vibrato_freq, "Times per second the pitch wobbles.", |v| format!("{v:.0} Hz")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Pitch push", &mut app.settings.pitch_env_amount, -1.0..=1.0, &mut app.locks.pitch_env_amount, "Fast rise/fall at the start (laser, shot).", |v| format!("{v:+.2}")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Push (time)", &mut app.settings.pitch_env_time, 0.0..=0.5, &mut app.locks.pitch_env_time, "How long the initial pitch push lasts.", |v| format!("{v:.2} s")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Pitch jump (amount)", &mut app.settings.pitch_jump_amount, -1.0..=1.0, &mut app.locks.pitch_jump_amount, "Alternating pitch jump, in octaves.", |v| format!("{v:+.2}")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Pitch jump (interval)", &mut app.settings.pitch_jump_interval, 0.0..=0.5, &mut app.locks.pitch_jump_interval, "How often the pitch alternates. 0 = no jump.", |v| format!("{v:.2} s")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Tremolo (depth)", &mut app.settings.tremolo_depth, 0.0..=1.0, &mut app.locks.tremolo_depth, "The volume pulses: 0 = no pulsing.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Tremolo (speed)", &mut app.settings.tremolo_freq, 0.0..=30.0, &mut app.locks.tremolo_freq, "Times per second the volume pulses.", |v| format!("{v:.0} Hz")); if _rel { app.slider_active = true; } }
                            });
                            ui.add_space(10.0);
                            card_frame(ui, "Texture and space", |ui| {
                                { let (_t, _rel) =                                 slider_lock(ui, "Noise mix", &mut app.settings.noise_level, 0.0..=1.0, &mut app.locks.noise_level, "Amount of noise: explosions and dirty sound.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Noise (cutoff)", &mut app.settings.noise_cutoff, 50.0..=16000.0, &mut app.locks.noise_cutoff, "Lower or higher noise.", |v| format!("{v:.0} Hz")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Low-pass filter", &mut app.settings.filter_cutoff, 80.0..=20000.0, &mut app.locks.filter_cutoff, "Cuts the highs: it sounds muffled or underwater.", |v| format!("{v:.0} Hz")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Filter sweep", &mut app.settings.filter_sweep, -1.0..=1.0, &mut app.locks.filter_sweep, "The filter opens or closes during the sound.", |v| format!("{v:+.2}")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Distortion", &mut app.settings.distortion, 0.0..=1.0, &mut app.locks.distortion, "Raspy guitar-like sound.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Echo (time)", &mut app.settings.echo_time, 0.0..=1.0, &mut app.locks.echo_time, "Sound repeat. 0 = no echo.", |v| format!("{v:.2} s")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Echo (repeat)", &mut app.settings.echo_feedback, 0.0..=0.9, &mut app.locks.echo_feedback, "How many times the echo repeats.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Reverb (mix)", &mut app.settings.reverb_mix, 0.0..=1.0, &mut app.locks.reverb_mix, "Room tail. 0 = dry sound.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Reverb (decay)", &mut app.settings.reverb_decay, 0.05..=1.5, &mut app.locks.reverb_decay, "How long the room tail lasts.", |v| format!("{v:.2} s")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Chorus (depth)", &mut app.settings.chorus_depth, 0.0..=1.0, &mut app.locks.chorus_depth, "A detuned copy of the sound. 0 = no chorus.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Chorus (speed)", &mut app.settings.chorus_rate, 0.1..=10.0, &mut app.locks.chorus_rate, "How fast the detuned copy moves.", |v| format!("{v:.1} Hz")); if _rel { app.slider_active = true; } }
                                { let (_t, _rel) =                                 slider_lock(ui, "Bitcrush (8-bit)", &mut app.settings.bitcrush, 0.0..=1.0, &mut app.locks.bitcrush, "Crushed retro digital sound.", |v| format!("{:.0}%", v * 100.0)); if _rel { app.slider_active = true; } }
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
                            self.mark_edited();
                            if self.slider_active {
                                self.push_undo_snapshot(before);
                            }
                        }
                        if self.slider_active {
                            self.play();
                        }
                    });
                });
        });
    }
}
