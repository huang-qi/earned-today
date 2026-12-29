//! A short synthesized cue. The user's sound preference is off by default.
use super::Preset;
use sdl3_sys::everything::*;
use std::{f32::consts::TAU, ptr::NonNull};

const RATE: i32 = 24000;

pub struct Chime(NonNull<SDL_AudioStream>);

impl Chime {
    pub fn open() -> Option<Self> {
        let spec = SDL_AudioSpec {
            format: SDL_AUDIO_F32,
            channels: 1,
            freq: RATE,
        };
        unsafe {
            if !SDL_InitSubSystem(SDL_INIT_AUDIO) {
                return None;
            }
            let stream = SDL_OpenAudioDeviceStream(
                SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK,
                &spec,
                None,
                std::ptr::null_mut(),
            );
            let Some(ptr) = NonNull::new(stream) else {
                SDL_QuitSubSystem(SDL_INIT_AUDIO);
                return None;
            };
            let sound = Self(ptr);
            SDL_ResumeAudioStreamDevice(stream).then_some(sound)
        }
    }

    pub fn play(&self, preset: Preset, gain: f32) {
        let samples = cue(preset, gain);
        // SDL copies this buffer into its queue.
        unsafe {
            SDL_PutAudioStreamData(
                self.0.as_ptr(),
                samples.as_ptr().cast(),
                std::mem::size_of_val(samples.as_slice()) as i32,
            );
        }
    }
}

fn cue(preset: Preset, gain: f32) -> Vec<f32> {
    let (hz, decay) = match preset {
        Preset::Soft => (660., 22.),
        Preset::Arcade => (1175., 29.),
        Preset::Mechanical => (520., 70.),
        Preset::Pixel => (880., 43.),
        Preset::Minimal => (988., 50.),
    };
    (0..RATE / 5)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let phase = t * TAU * hz;
            let wave = match preset {
                Preset::Pixel => (phase.sin().signum() + 0.2 * (phase * 2.).sin()) * 0.52,
                Preset::Mechanical => phase.sin() + 0.45 * (phase * 3.82).sin(),
                _ => phase.sin() + 0.32 * (phase * 1.5).sin(),
            };
            let envelope = (t * 320.).min(1.) * (-t * decay).exp() * (1. - 5. * t);
            0.09 * gain * envelope * wave
        })
        .collect()
}

impl Drop for Chime {
    fn drop(&mut self) {
        unsafe {
            SDL_DestroyAudioStream(self.0.as_ptr());
            SDL_QuitSubSystem(SDL_INIT_AUDIO);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quiet_attack_and_decay() {
        for preset in [
            Preset::Soft,
            Preset::Arcade,
            Preset::Mechanical,
            Preset::Pixel,
            Preset::Minimal,
        ] {
            let wave = cue(preset, 1.35);
            assert_eq!(wave[0], 0.);
            assert!(wave.last().unwrap().abs() < 0.0001);
            let peak = wave.into_iter().map(f32::abs).fold(0., f32::max);
            assert!((0.02..0.2).contains(&peak));
        }
    }
}
