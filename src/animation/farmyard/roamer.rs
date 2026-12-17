use rand::prelude::*;
use std::ops::Range;

const FIRST_REST: Range<u16> = 0..120;

enum Activity {
    Resting(u16),
    Walking(f32),
}

/// Wanders back and forth along a stretch, resting between walks. Its spot
/// is a share of the stretch (0 at the left end, 1 at the right), so the
/// garden and the Potager place it on their own stretch.
pub struct Roamer {
    spot: f32,
    is_facing_left: bool,
    activity: Activity,
    frame: u32,
}

impl Roamer {
    pub fn new(rng: &mut impl Rng) -> Self {
        Self {
            spot: rng.random(),
            is_facing_left: rng.random(),
            activity: Activity::Resting(rng.random_range(FIRST_REST)),
            frame: 0,
        }
    }

    pub fn update(&mut self, step: f32, rests: Range<u16>, rng: &mut impl Rng) {
        self.frame = self.frame.wrapping_add(1);
        match self.activity {
            Activity::Resting(remaining) if remaining > 0 => {
                self.activity = Activity::Resting(remaining - 1);
            }
            Activity::Resting(_) => {
                let target: f32 = rng.random();
                self.is_facing_left = target < self.spot;
                self.activity = Activity::Walking(target);
            }
            Activity::Walking(target) => {
                if (target - self.spot).abs() <= step {
                    self.spot = target;
                    self.activity = Activity::Resting(rng.random_range(rests));
                } else {
                    self.spot += step.copysign(target - self.spot);
                }
            }
        }
    }

    pub fn spot(&self) -> f32 {
        self.spot
    }

    pub fn is_facing_left(&self) -> bool {
        self.is_facing_left
    }

    /// Resting, and on the beat of `period` frames that bends the head down.
    pub fn is_head_down(&self, period: u32) -> bool {
        matches!(self.activity, Activity::Resting(_)) && (self.frame / period) % 3 != 2
    }

    #[cfg(test)]
    pub fn is_resting(&self) -> bool {
        matches!(self.activity, Activity::Resting(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roamer_walks_then_rests_inside_its_stretch() {
        let mut rng = StdRng::seed_from_u64(10);
        let mut roamer = Roamer::new(&mut rng);
        let (mut has_walked, mut has_rested) = (false, false);
        for _ in 0..20_000 {
            roamer.update(0.01, 30..60, &mut rng);
            assert!((0.0..=1.0).contains(&roamer.spot()));
            if roamer.is_resting() {
                has_rested = true;
            } else {
                has_walked = true;
            }
        }
        assert!(has_walked && has_rested);
    }
}
