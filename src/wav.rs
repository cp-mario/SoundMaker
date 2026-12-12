use crate::engine::SAMPLE_RATE;

fn put_u16(b: &mut Vec<u8>, v: u16) { b.extend_from_slice(&v.to_le_bytes()); }
fn put_u32(b: &mut Vec<u8>, v: u32) { b.extend_from_slice(&v.to_le_bytes()); }

/// WAV PCM 16 bits, estéreo, 44.1 kHz. `samples` va intercalado [L, R, L, R...].
pub fn encode_wav(samples: &[f32]) -> Vec<u8> {
    let channels: u16 = 2;
    let bits: u16 = 16;
    let data_size = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_size as usize);
    out.extend_from_slice(b"RIFF");
    put_u32(&mut out, 36 + data_size);
    out.extend_from_slice(b"WAVEfmt ");
    put_u32(&mut out, 16);
    put_u16(&mut out, 1); // PCM
    put_u16(&mut out, channels);
    put_u32(&mut out, SAMPLE_RATE);
    put_u32(&mut out, SAMPLE_RATE * channels as u32 * 2);
    put_u16(&mut out, channels * 2);
    put_u16(&mut out, bits);
    out.extend_from_slice(b"data");
    put_u32(&mut out, data_size);
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(target_arch = "wasm32")]
fn base64_encode(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}


/// WAV PCM 8 bits sin signo, estéreo, 44.1 kHz (retro, mitad de tamaño).
pub fn encode_wav8(samples: &[f32]) -> Vec<u8> {
    let channels: u16 = 2;
    let data_size = samples.len() as u32;
    let mut out = Vec::with_capacity(44 + data_size as usize);
    out.extend_from_slice(b"RIFF");
    put_u32(&mut out, 36 + data_size);
    out.extend_from_slice(b"WAVEfmt ");
    put_u32(&mut out, 16);
    put_u16(&mut out, 1);
    put_u16(&mut out, channels);
    put_u32(&mut out, SAMPLE_RATE);
    put_u32(&mut out, SAMPLE_RATE * channels as u32);
    put_u16(&mut out, channels);
    put_u16(&mut out, 8);
    out.extend_from_slice(b"data");
    put_u32(&mut out, data_size);
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 127.0).round() as i32 + 128;
        out.push(v.clamp(0, 255) as u8);
    }
    out
}

fn crc8(data: &[u8]) -> u8 {
    let mut crc: u8 = 0;
    for &b in data {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { (crc << 1) ^ 0x07 } else { crc << 1 };
        }
    }
    crc
}

fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { (crc << 1) ^ 0x8005 } else { crc << 1 };
        }
    }
    crc
}

fn utf8_coded(mut v: u32) -> Vec<u8> {
    if v < 0x80 {
        return vec![v as u8];
    } else if v < 0x800 {
        return vec![0xC0 | (v >> 6) as u8, 0x80 | (v & 0x3F) as u8];
    } else if v < 0x10000 {
        let a = v; v = a >> 12;
        return vec![0xE0 | v as u8, 0x80 | ((a >> 6) & 0x3F) as u8, 0x80 | (a & 0x3F) as u8];
    }
    vec![
        0xF0 | (v >> 18) as u8,
        0x80 | ((v >> 12) & 0x3F) as u8,
        0x80 | ((v >> 6) & 0x3F) as u8,
        0x80 | (v & 0x3F) as u8,
    ]
}

fn flac_frame(stereo: &[f32], frame_no: u32, n: usize) -> Vec<u8> {
    let full = n == 4096;
    let mut frame: Vec<u8> = Vec::with_capacity(16 + n * 4);
    frame.extend_from_slice(&0xFFF8u16.to_be_bytes()); // sync + reserved + bloqueo fijo
    let bs_code: u8 = if full { 0xC } else { 0x7 };
    frame.push((bs_code << 4) | 0xC); // bloque | 44100 Hz
    frame.push(0x18); // 2 canales independientes, 16 bits
    if !full {
        frame.push((n - 1) as u8);
    }
    frame.extend(utf8_coded(frame_no));
    let c8 = crc8(&frame);
    frame.push(c8);
    for ch in 0..2 {
        frame.push(0x02); // subframe verbatim, sin bits desperdiciados
        for i in 0..n {
            let v = stereo[i * 2 + ch].clamp(-1.0, 1.0);
            frame.extend(((v * 32767.0).round() as i16).to_be_bytes());
        }
    }
    let c16 = crc16(&frame);
    frame.extend_from_slice(&c16.to_be_bytes());
    frame
}

/// FLAC sin compresión (subframes verbatim): válido y sin dependencias.
/// Mismo tamaño que WAV, pero es un formato estándar de audio sin pérdida.
pub fn encode_flac(samples: &[f32]) -> Vec<u8> {
    let total = (samples.len() / 2) as u64;
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"fLaC");
    out.push(0x80); // último bloque de metadatos, tipo STREAMINFO
    out.extend_from_slice(&[0, 0, 34]);
    out.extend_from_slice(&4096u16.to_be_bytes()); // bloque mínimo
    out.extend_from_slice(&4096u16.to_be_bytes()); // bloque máximo
    out.extend_from_slice(&[0, 0, 0]); // tamaño de frame mínimo (desconocido)
    out.extend_from_slice(&[0, 0, 0]); // tamaño de frame máximo (desconocido)
    let packed: u64 = ((SAMPLE_RATE as u64) << 44) | (1u64 << 41) | (15u64 << 36) | total;
    out.extend_from_slice(&packed.to_be_bytes());
    out.extend_from_slice(&[0u8; 16]); // MD5 sin calcular (0 = no disponible)
    let frames_total = (samples.len() / 2) as usize;
    let mut pos = 0usize;
    let mut no = 0u32;
    while pos < frames_total {
        let n = 4096.min(frames_total - pos);
        out.extend(flac_frame(&samples[pos * 2..(pos + n) * 2], no, n));
        no += 1;
        pos += n;
    }
    out
}

/// Descarga bytes arbitrarios: enlace `data:` en web, archivo en escritorio
/// (en escritorio la app prefiere el diálogo de guardar de `rfd`).
#[allow(dead_code)]
#[allow(dead_code, unused_variables)]
pub fn download_bytes(bytes: &[u8], filename: &str, mime: &str) -> Result<String, String> {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let window = web_sys::window().ok_or("no window")?;
        let document = window.document().ok_or("no document")?;
        let url = format!("data:{mime};base64,{}", base64_encode(bytes));
        let el = document.create_element("a").map_err(|_| "no link".to_string())?;
        let a = el.dyn_into::<web_sys::HtmlAnchorElement>().map_err(|_| "invalid link".to_string())?;
        a.set_href(&url);
        a.set_download(filename);
        a.click();
        Ok(filename.to_string())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::write(filename, bytes).map_err(|e| e.to_string())?;
        Ok(filename.to_string())
    }
}

/// Descarga el WAV. En WASM crea un enlace `data:`; en escritorio escribe
/// el archivo en la carpeta actual y devuelve su nombre.
pub fn download_wav(samples: &[f32], filename: &str) -> Result<String, String> {
    let bytes = encode_wav(samples);
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let window = web_sys::window().ok_or("no window")?;
        let document = window.document().ok_or("no document")?;
        let url = format!("data:audio/wav;base64,{}", base64_encode(&bytes));
        let el = document.create_element("a").map_err(|_| "no link".to_string())?;
        let a = el.dyn_into::<web_sys::HtmlAnchorElement>().map_err(|_| "invalid link".to_string())?;
        a.set_href(&url);
        a.set_download(filename);
        a.click();
        Ok(filename.to_string())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::write(filename, &bytes).map_err(|e| e.to_string())?;
        Ok(filename.to_string())
    }
}

/// Abre el selector de archivos del navegador y llama a `on_text` con el
/// contenido del archivo elegido. En escritorio no hace nada.
#[cfg(target_arch = "wasm32")]
pub fn pick_file_text<F>(accept: &str, on_text: F)
where
    F: FnMut(String) + 'static,
{
    use wasm_bindgen::{prelude::*, JsCast};
    let window = match web_sys::window() {
        Some(w) => w,
        None => return,
    };
    let document = match window.document() {
        Some(d) => d,
        None => return,
    };
    let input = match document.create_element("input") {
        Ok(el) => match el.dyn_into::<web_sys::HtmlInputElement>() {
            Ok(i) => i,
            Err(_) => return,
        },
        Err(_) => return,
    };
    input.set_type("file");
    input.set_accept(accept);
    let on_text = std::rc::Rc::new(std::cell::RefCell::new(Some(Box::new(on_text) as Box<dyn FnMut(String)>)));
    let input_clone = input.clone();
    let handler = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
        let files = input_clone.files();
        let file = files.as_ref().and_then(|fl| fl.item(0));
        if let Some(file) = file {
            let promise = file.text();
            let on_text = on_text.clone();
            let fut = async move {
                if let Ok(val) = wasm_bindgen_futures::JsFuture::from(promise).await {
                    if let Some(text) = val.as_string() {
                        if let Some(mut f) = on_text.borrow_mut().take() {
                            f(text);
                        }
                    }
                }
            };
            wasm_bindgen_futures::spawn_local(fut);
        }
    }) as Box<dyn FnMut(web_sys::Event)>);
    let _ = input.add_event_listener_with_callback("change", handler.as_ref().unchecked_ref());
    std::mem::forget(handler);
    input.click();
}
