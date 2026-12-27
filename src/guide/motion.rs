//! A playback clock for the illustration only. Hover paints reuse the last
//! sample, so a pointer update can never partially advance an animation.
use super::{Demo, Draft, Step};
use std::time::{Duration, Instant};

#[derive(Default, Copy, Clone)]
pub(super) struct Motion {
    started: Option<Instant>,
    elapsed: Duration,
}

impl Motion {
    pub fn play(&mut self, enabled: bool) {
        self.started = enabled.then(Instant::now);
        // A single-frame export should show the result of the search.
        self.elapsed = if enabled {
            Duration::ZERO
        } else {
            Duration::from_millis(1100)
        };
    }

    pub fn restart(&mut self) {
        self.play(self.started.is_some());
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Frame {
    Search {
        query: &'static str,
        file: bool,
        caret: bool,
        reveal: f32,
        press: f32,
    },
    Tiles {
        drag: f32,
        shift: f32,
        lift: f32,
    },
    Glass {
        transparency: f32,
        blur: f32,
        active: f32,
    },
    Keys {
        ctrl: f32,
        win: f32,
        ripple: f32,
    },
}

fn ease(t: f32, from: f32, to: f32) -> f32 {
    let x = ((t - from) / (to - from)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn hold(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    ease(t, a, b) - ease(t, c, d)
}

impl Draft {
    pub(super) fn advance(&mut self, now: Instant) -> bool {
        let Some(started) = self.motion.started else {
            return false;
        };
        let before = self.frame();
        self.motion.elapsed = now.saturating_duration_since(started);
        // Skip repeated frames during reading pauses, including the long
        // rests after a key release and between two drags.
        self.frame() != before
    }

    pub(super) fn frame(&self) -> Frame {
        let seconds = self.motion.elapsed.as_secs_f32();
        if self.step == Step::Launch {
            let t = seconds % 2.8;
            return Frame::Keys {
                ctrl: if self.replace {
                    0.
                } else {
                    hold(t, 0.25, 0.47, 1.42, 1.65)
                },
                win: hold(t, 0.58, 0.79, 1.17, 1.39),
                ripple: ease(t, 0.70, 1.85),
            };
        }
        match self.demo {
            Demo::Search => {
                let cycle = seconds % 5.6;
                let file = cycle >= 2.8;
                let t = cycle % 2.8;
                let words: &[&str] = if file {
                    &["", "报", "报告", "报告.", "报告.p", "报告.pd", "报告.pdf"]
                } else {
                    &["", "j", "js", "jsq"]
                };
                let typed = hold(t, 0., 0.94, 2.30, 2.78);
                let index = (typed * (words.len() - 1) as f32).round() as usize;
                Frame::Search {
                    query: words[index],
                    file,
                    caret: !(1.24..1.70).contains(&t) && !(2.08..2.30).contains(&t),
                    reveal: hold(t, 0.28, 0.58, 2.39, 2.64),
                    press: hold(t, 1.22, 1.47, 1.88, 2.12),
                }
            }
            Demo::Tiles => {
                // Move out and back. The neighboring tile waits until the
                // dragged tile approaches the next column before sliding.
                let t = seconds % 4.2;
                Frame::Tiles {
                    drag: hold(t, 0.48, 1.38, 2.58, 3.48),
                    shift: hold(t, 0.81, 1.32, 2.91, 3.42),
                    lift: hold(t % 2.1, 0.21, 0.52, 1.32, 1.62),
                }
            }
            Demo::Effects => {
                let t = seconds % 4.9;
                Frame::Glass {
                    transparency: 24. + 54. * hold(t, 0.22, 1.38, 3.74, 4.70),
                    blur: 16. + 66. * hold(t, 1.62, 2.72, 3.24, 4.22),
                    active: hold(t, 1.32, 1.64, 3.97, 4.32),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_restarts_at_zero_and_stale_ticks_are_ignored_after_exit() {
        let mut draft = Draft::default();
        draft.motion.play(true);
        let start = draft.motion.started.unwrap();
        assert!(draft.advance(start + Duration::from_millis(440)));
        draft.motion.restart();
        assert_eq!(draft.frame(), Draft::default().frame());
        draft.motion.play(false);
        assert!(!draft.advance(start + Duration::from_secs(30)));
        assert!(matches!(draft.frame(), Frame::Search { query: "jsq", .. }));
    }

    #[test]
    fn launch_illustration_follows_the_pending_choice() {
        let mut draft = Draft {
            step: Step::Launch,
            ..Draft::default()
        };
        draft.motion.elapsed = Duration::from_millis(920);
        assert!(matches!(
            draft.frame(),
            Frame::Keys {
                ctrl: 1.,
                win: 1.,
                ..
            }
        ));
        draft.replace = true;
        assert!(matches!(
            draft.frame(),
            Frame::Keys {
                ctrl: 0.,
                win: 1.,
                ..
            }
        ));
    }

    #[test]
    fn every_demo_loops_and_skips_unchanged_frames() {
        for (demo, ms) in [
            (Demo::Search, 5600),
            (Demo::Tiles, 4200),
            (Demo::Effects, 4900),
        ] {
            let mut draft = Draft {
                demo,
                ..Draft::default()
            };
            let idle = draft.frame();
            draft.motion.play(true);
            let start = draft.motion.started.unwrap();
            assert!(!draft.advance(start + Duration::from_millis(25)));
            assert!(draft.advance(start + Duration::from_millis(850)));
            assert_ne!(draft.frame(), idle);
            assert!(draft.advance(start + Duration::from_millis(ms)));
            assert_eq!(draft.frame(), idle);
        }
    }
}
