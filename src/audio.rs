// SPDX-License-Identifier: GPL-3.0-only

use rune::{AudioClip, AudioClipPlayer};

use crate::synth;

#[derive(Default)]
pub struct Speaker {
    player: Option<AudioClipPlayer>,
}

impl Speaker {
    pub fn play(&mut self, pcm: Vec<f32>) -> Result<(), String> {
        self.stop();
        let clip =
            AudioClip::from_pcm_f32(synth::SAMPLE_RATE, 1, pcm).map_err(|e| e.to_string())?;
        let player = AudioClipPlayer::open(clip).map_err(|e| e.to_string())?;
        player.play();
        self.player = Some(player);
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(player) = self.player.take() {
            player.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs a running audio server"]
    fn opens_the_output_device_with_silence() {
        let mut speaker = Speaker::default();
        speaker.play(vec![0.0; 4800]).unwrap();
        speaker.stop();
    }
}
