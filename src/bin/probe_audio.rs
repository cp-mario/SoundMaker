use cpal::traits::{DeviceTrait, HostTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

fn main() {
    let host = cpal::default_host();
    println!("host: {:?}", host.id());
    let Some(device) = host.default_output_device() else {
        println!("SIN DISPOSITIVO DE SALIDA");
        return;
    };
    println!("device: {:?}", device.name());
    let supported = match device.default_output_config() {
        Ok(c) => c,
        Err(e) => {
            println!("SIN CONFIG POR DEFECTO: {e}");
            return;
        }
    };
    println!(
        "format={:?} sr={} channels={} buffer={:?}",
        supported.sample_format(),
        supported.sample_rate().0,
        supported.channels(),
        supported.buffer_size()
    );
    let fmt = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();

    // Genera 1 segundo de tono a 440 Hz ya remuestreado a la salida.
    let sr = config.sample_rate.0 as f32;
    let ch = config.channels as usize;
    let frames = sr as usize;
    let mut data = Vec::with_capacity(frames * ch);
    for i in 0..frames {
        let v = ((2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr).sin() * 0.7).clamp(-1.0, 1.0);
        for _ in 0..ch {
            data.push(v);
        }
    }
    let state = std::sync::Arc::new(std::sync::Mutex::new((data, 0usize)));
    let st = state.clone();

    fn run<T>(device: &cpal::Device, config: &cpal::StreamConfig, st: std::sync::Arc<std::sync::Mutex<(Vec<f32>, usize)>>) -> Result<cpal::Stream, String>
    where
        T: SizedSample + FromSample<f32> + Send + 'static,
    {
        use cpal::traits::StreamTrait;
        let stream = device
            .build_output_stream(
                config,
                move |out: &mut [T], _| {
                    let mut g = st.lock().unwrap();
                    let (data, pos) = &mut *g;
                    for slot in out.iter_mut() {
                        if *pos < data.len() {
                            *slot = T::from_sample_(data[*pos]);
                            *pos += 1;
                        } else {
                            *slot = T::from_sample_(0.0);
                        }
                    }
                },
                |e| eprintln!("callback error: {e}"),
                None,
            )
            .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(stream)
    }

    let stream = match fmt {
        SampleFormat::F32 => run::<f32>(&device, &config, st),
        SampleFormat::I16 => run::<i16>(&device, &config, st),
        SampleFormat::U16 => run::<u16>(&device, &config, st),
        SampleFormat::I8 => run::<i8>(&device, &config, st),
        SampleFormat::U8 => run::<u8>(&device, &config, st),
        SampleFormat::I32 => run::<i32>(&device, &config, st),
        SampleFormat::U32 => run::<u32>(&device, &config, st),
        SampleFormat::I64 => run::<i64>(&device, &config, st),
        SampleFormat::U64 => run::<u64>(&device, &config, st),
        SampleFormat::F64 => run::<f64>(&device, &config, st),
        other => Err(format!("formato no soportado {other}")),
    };
    match stream {
        Ok(_s) => {
            println!("STREAM OK: reproduciendo 1 s de tono");
            std::thread::sleep(std::time::Duration::from_millis(1300));
            let pos = state.lock().unwrap().1;
            println!("posicion tras 1.3 s: {pos} muestras de {}", frames * ch);
        }
        Err(e) => println!("STREAM ERROR: {e}"),
    }
}
