use sound_maker::audio::Player;
use sound_maker::engine;
use sound_maker::sound::presets;

fn main() {
    let all = presets();
    let first = all.first().map(|p| p.settings).unwrap_or_default();
    let samples = engine::render(&first);
    let peak = engine::check_peak(&samples);
    eprintln!("[probe_app] muestras={} peak={peak:.4}", samples.len());
    let mut player = Player::new();
    match player.play_at(&samples, 0.0) {
        Ok(()) => {
            eprintln!("[probe_app] play OK");
            std::thread::sleep(std::time::Duration::from_millis(200));
            eprintln!(
                "[probe_app] tras 0.2s: position={:.3}s playing={} err=\"{}\"",
                player.position(),
                player.is_playing(),
                player.last_error()
            );
            std::thread::sleep(std::time::Duration::from_millis(600));
            eprintln!(
                "[probe_app] tras 0.8s: position={:.3}s playing={} err=\"{}\"",
                player.position(),
                player.is_playing(),
                player.last_error()
            );
            player.stop();
        }
        Err(e) => eprintln!("[probe_app] play ERROR: {e}"),
    }
}
