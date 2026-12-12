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
