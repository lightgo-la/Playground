use crate::app::Stage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chime {
    NextStep,
    Done,
}

impl Chime {
    pub fn between(before: Stage, after: Stage) -> Option<Self> {
        match (before, after) {
            (Stage::Pour(a), Stage::Pour(b)) if a != b => Some(Chime::NextStep),
            (Stage::Pour(_), Stage::Done) => Some(Chime::Done),
            _ => None,
        }
    }

    #[cfg(windows)]
    pub fn play(self) {
        use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

        let wav: &'static [u8] = match self {
            Chime::NextStep => include_bytes!("../assets/step.wav"),
            Chime::Done => include_bytes!("../assets/done.wav"),
        };
        // SND_ASYNC keeps reading this memory until playback ends, so it has to be 'static
        unsafe {
            PlaySoundW(
                wav.as_ptr().cast(),
                std::ptr::null_mut(),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            );
        }
    }

    #[cfg(not(windows))]
    pub fn play(self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chimes_only_when_a_step_ends() {
        use Stage::{Done, Pour, Ready};
        assert_eq!(Chime::between(Pour(0), Pour(1)), Some(Chime::NextStep));
        assert_eq!(Chime::between(Pour(2), Done), Some(Chime::Done));
        for (before, after) in [
            (Ready, Pour(0)),
            (Pour(1), Pour(1)),
            (Pour(1), Ready),
            (Done, Ready),
        ] {
            assert_eq!(Chime::between(before, after), None);
        }
    }
}
