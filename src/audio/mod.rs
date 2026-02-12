#[cfg(feature = "audio")]
mod inner {
    use rodio::source::Source;
    use rodio::{OutputStream, OutputStreamHandle, Sink};
    use std::time::Duration;

    fn sine_tone(freq: f32, duration_ms: u64, amplitude: f32) -> rodio::source::Amplify<rodio::source::TakeDuration<rodio::source::SineWave>> {
        rodio::source::SineWave::new(freq)
            .take_duration(Duration::from_millis(duration_ms))
            .amplify(amplitude)
    }

    pub struct AudioManager {
        _stream: OutputStream,
        handle: OutputStreamHandle,
    }

    impl AudioManager {
        pub fn new() -> Option<Self> {
            match OutputStream::try_default() {
                Ok((stream, handle)) => {
                    eprintln!("[audio] initialized OK");
                    Some(Self {
                        _stream: stream,
                        handle,
                    })
                }
                Err(e) => {
                    eprintln!("[audio] failed to init: {e}");
                    None
                }
            }
        }

        fn fire_and_forget(&self, build: impl FnOnce(&Sink)) {
            if let Ok(sink) = Sink::try_new(&self.handle) {
                build(&sink);
                sink.detach();
            }
        }

        pub fn play_shoot(&self) {
            self.fire_and_forget(|sink| {
                sink.append(sine_tone(880.0, 150, 0.5));
            });
        }

        pub fn play_explosion(&self) {
            self.fire_and_forget(|sink| {
                sink.append(sine_tone(400.0, 120, 0.5));
                sink.append(sine_tone(200.0, 120, 0.5));
            });
        }

        pub fn play_step(&self, index: u8) {
            const FREQUENCIES: [f32; 4] = [220.0, 193.0, 165.0, 138.0];
            let freq = FREQUENCIES[(index % 4) as usize];
            self.fire_and_forget(|sink| {
                sink.append(sine_tone(freq, 80, 0.5));
            });
        }

        pub fn play_player_death(&self) {
            self.fire_and_forget(|sink| {
                sink.append(sine_tone(600.0, 100, 0.5));
                sink.append(sine_tone(500.0, 100, 0.5));
                sink.append(sine_tone(400.0, 100, 0.5));
                sink.append(sine_tone(300.0, 100, 0.5));
                sink.append(sine_tone(200.0, 100, 0.5));
            });
        }

        pub fn play_game_over(&self) {
            self.fire_and_forget(|sink| {
                sink.append(sine_tone(440.0, 300, 0.5));
                sink.append(sine_tone(392.0, 300, 0.5));
                sink.append(sine_tone(349.0, 300, 0.5));
                sink.append(sine_tone(330.0, 300, 0.5));
                sink.append(sine_tone(262.0, 600, 0.5));
            });
        }
    }
}

#[cfg(not(feature = "audio"))]
mod inner {
    pub struct AudioManager;

    impl AudioManager {
        pub fn new() -> Option<Self> {
            Some(Self)
        }

        pub fn play_shoot(&self) {}
        pub fn play_explosion(&self) {}
        pub fn play_step(&self, _index: u8) {}
        pub fn play_player_death(&self) {}
        pub fn play_game_over(&self) {}
    }
}

pub use inner::AudioManager;
