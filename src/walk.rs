//! Meandering meadow strolls for the pet.
//!
//! The pet picks a direction and a distance, walks there at a steady pace,
//! rests for a random interval, and repeats. Some strolls also drift toward
//! the foreground or background; the renderer turns that depth into a small
//! size and ground-line change. Horizontal positions are normalized so
//! resizing the terminal never teleports the pet.

use crate::rng::Rng;

const INITIAL_PAUSE_SECS: f64 = 0.8;
const PAUSE_MIN_SECS: f64 = 1.0;
const PAUSE_MAX_SECS: f64 = 3.2;

/// Seconds needed to cross the whole usable meadow at the usual stroll pace.
const CROSSING_SECS: f64 = 6.4;
const SHORT_MOVE_MIN: f64 = 0.16;
const SHORT_MOVE_MAX: f64 = 0.46;
const LONG_MOVE_CHANCE: f64 = 0.22;
const LONG_MOVE_MIN: f64 = 0.58;
const LONG_MOVE_MAX: f64 = 0.88;
/// Below this much open ground left in a direction, turn around instead.
const MIN_MOVE_FRACTION: f64 = 0.10;

const DEPTH_CHANCE: f64 = 0.68;
const DEPTH_MIN: f64 = 0.10;
const DEPTH_MAX: f64 = 0.32;
/// Depth travel relative to horizontal travel keeps the diagonal shallow.
const DEPTH_PER_X: f64 = 1.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Facing {
    Front,
    Left,
    Right,
}

/// A single rendered moment of the pet's position and stride.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WalkFrame {
    /// Fraction of the usable horizontal span, 0 at the left edge, 1 at right.
    pub(crate) x: f64,
    /// Fraction of the ground band, 0 farthest back, 1 nearest the viewer.
    pub(crate) depth: f64,
    pub(crate) facing: Facing,
    pub(crate) walking: bool,
    /// Seconds spent in the current rest, used for the little arrival hop.
    pub(crate) pause_t: f64,
}

impl WalkFrame {
    pub(crate) const fn still() -> Self {
        Self {
            x: 0.5,
            depth: 0.5,
            facing: Facing::Front,
            walking: false,
            pause_t: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Motion {
    Pausing {
        elapsed: f64,
        duration: f64,
    },
    Moving {
        elapsed: f64,
        duration: f64,
        direction: i8,
        from_x: f64,
        from_depth: f64,
        to_x: f64,
        to_depth: f64,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct PetWalk {
    x: f64,
    depth: f64,
    motion: Motion,
    rng: Rng,
    /// True once a stroll has ended, so the arrival hop does not play at startup.
    arrived: bool,
}

impl PetWalk {
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            x: 0.5,
            depth: 0.5,
            motion: Motion::Pausing {
                elapsed: 0.0,
                duration: INITIAL_PAUSE_SECS,
            },
            rng: Rng::from_seed(seed ^ 0x5741_4C4B_5F53_4545),
            arrived: false,
        }
    }

    pub(crate) fn frame(&self) -> WalkFrame {
        match self.motion {
            Motion::Pausing { elapsed, .. } => WalkFrame {
                x: self.x,
                depth: self.depth,
                facing: Facing::Front,
                walking: false,
                pause_t: if self.arrived { elapsed } else { 0.0 },
            },
            Motion::Moving {
                elapsed,
                duration,
                direction,
                from_x,
                from_depth,
                to_x,
                to_depth,
            } => {
                let progress = (elapsed / duration).clamp(0.0, 1.0);
                WalkFrame {
                    x: from_x + (to_x - from_x) * progress,
                    depth: from_depth + (to_depth - from_depth) * progress,
                    facing: if direction < 0 {
                        Facing::Left
                    } else {
                        Facing::Right
                    },
                    walking: true,
                    pause_t: 0.0,
                }
            }
        }
    }

    pub(crate) fn advance(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let mut remaining = dt;
        // A huge step (clock jump, test) should still finish, but keep a
        // pathological input from spinning here indefinitely.
        for _ in 0..4096 {
            if remaining <= 1e-9 {
                return;
            }
            match self.motion {
                Motion::Pausing { elapsed, duration } => {
                    let left = (duration - elapsed).max(0.0);
                    if remaining < left {
                        self.motion = Motion::Pausing {
                            elapsed: elapsed + remaining,
                            duration,
                        };
                        return;
                    }
                    remaining -= left;
                    self.start_stroll();
                }
                Motion::Moving {
                    elapsed,
                    duration,
                    direction,
                    from_x,
                    from_depth,
                    to_x,
                    to_depth,
                } => {
                    let left = (duration - elapsed).max(0.0);
                    if remaining < left {
                        self.motion = Motion::Moving {
                            elapsed: elapsed + remaining,
                            duration,
                            direction,
                            from_x,
                            from_depth,
                            to_x,
                            to_depth,
                        };
                        return;
                    }
                    remaining -= left;
                    self.x = to_x;
                    self.depth = to_depth;
                    self.arrived = true;
                    self.motion = Motion::Pausing {
                        elapsed: 0.0,
                        duration: self.random_pause(),
                    };
                }
            }
        }
    }

    fn unit(&mut self) -> f64 {
        // 53 bits give an exactly representable value in [0, 1).
        (self.rng.next_u64() >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    fn random_pause(&mut self) -> f64 {
        self.between(PAUSE_MIN_SECS, PAUSE_MAX_SECS)
    }

    fn start_stroll(&mut self) {
        let mut direction = if self.unit() < 0.5 { -1.0 } else { 1.0 };
        if self.x <= 1e-6 {
            direction = 1.0;
        } else if self.x >= 1.0 - 1e-6 {
            direction = -1.0;
        }
        // Do not start a tiny step that immediately bumps the border; turn
        // inward instead, just as the old edge pause did.
        let open = if direction > 0.0 {
            1.0 - self.x
        } else {
            self.x
        };
        if open < MIN_MOVE_FRACTION {
            direction = -direction;
        }

        let long = self.unit() < LONG_MOVE_CHANCE;
        let fraction = if long {
            self.between(LONG_MOVE_MIN, LONG_MOVE_MAX)
        } else {
            self.between(SHORT_MOVE_MIN, SHORT_MOVE_MAX)
        };
        let to_x = (self.x + direction * fraction).clamp(0.0, 1.0);
        let distance = (to_x - self.x).abs();

        let mut to_depth = self.depth;
        let max_depth = (distance * DEPTH_PER_X).min(DEPTH_MAX);
        if self.unit() < DEPTH_CHANCE {
            let mut depth_direction = if self.unit() < 0.5 { -1.0 } else { 1.0 };
            if self.depth <= 0.02 {
                depth_direction = 1.0;
            } else if self.depth >= 0.98 {
                depth_direction = -1.0;
            }
            let min_depth = DEPTH_MIN.min(max_depth * 0.5);
            let shift = self.between(min_depth, max_depth);
            let mut candidate = self.depth + depth_direction * shift;
            if !(0.0..=1.0).contains(&candidate) {
                candidate = self.depth - depth_direction * shift;
            }
            to_depth = candidate.clamp(0.0, 1.0);
        }

        let duration = (distance * CROSSING_SECS).max(0.2);
        self.arrived = false;
        self.motion = Motion::Moving {
            elapsed: 0.0,
            duration,
            direction: if direction < 0.0 { -1 } else { 1 },
            from_x: self.x,
            from_depth: self.depth,
            to_x,
            to_depth,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_resting(walk: &PetWalk) -> bool {
        matches!(walk.motion, Motion::Pausing { .. })
    }

    #[test]
    fn starts_centered_then_strolls_and_rests() {
        let mut walk = PetWalk::new(7);
        let start = walk.frame();
        assert_eq!(start.x, 0.5);
        assert_eq!(start.depth, 0.5);
        assert_eq!(start.facing, Facing::Front);
        assert!(!start.walking);

        walk.advance(INITIAL_PAUSE_SECS + 0.05);
        let moving = walk.frame();
        assert!(moving.walking);
        assert!(matches!(moving.facing, Facing::Left | Facing::Right));
        assert_eq!(moving.pause_t, 0.0);

        let mut paused_after_walking = false;
        for _ in 0..400 {
            walk.advance(0.05);
            let resting = walk.frame();
            if !resting.walking {
                assert_eq!(resting.facing, Facing::Front);
                paused_after_walking = true;
                break;
            }
        }
        assert!(paused_after_walking, "stroll should end in a front pause");
    }

    #[test]
    fn stays_in_the_meadow_and_keeps_moving_in_both_directions() {
        let mut walk = PetWalk::new(19);
        let mut saw_left = false;
        let mut saw_right = false;
        let mut walking_frames = 0;
        for _ in 0..4000 {
            walk.advance(0.11);
            let frame = walk.frame();
            assert!((0.0..=1.0).contains(&frame.x));
            assert!((0.0..=1.0).contains(&frame.depth));
            if frame.walking {
                walking_frames += 1;
                match frame.facing {
                    Facing::Left => saw_left = true,
                    Facing::Right => saw_right = true,
                    Facing::Front => panic!("walking must face sideways"),
                }
            }
        }
        assert!(walking_frames > 200);
        assert!(saw_left && saw_right);
    }

    #[test]
    fn stroll_lengths_and_rests_vary() {
        let mut walk = PetWalk::new(23);
        let mut distances: Vec<f64> = Vec::new();
        let mut pauses: Vec<f64> = Vec::new();
        let mut depth_trips = 0;
        let mut up = false;
        let mut down = false;
        for _ in 0..8000 {
            let before = walk.motion;
            walk.advance(0.05);
            match (before, walk.motion) {
                (Motion::Moving { .. }, Motion::Pausing { duration, .. }) => {
                    pauses.push(duration);
                }
                (
                    Motion::Pausing { .. },
                    Motion::Moving {
                        from_x,
                        to_x,
                        from_depth,
                        to_depth,
                        ..
                    },
                ) => {
                    distances.push((to_x - from_x).abs());
                    if (to_depth - from_depth).abs() > 0.05 {
                        depth_trips += 1;
                        if to_depth > from_depth {
                            up = true;
                        } else {
                            down = true;
                        }
                    }
                }
                _ => {}
            }
        }
        assert!(distances.len() > 30);
        assert!(pauses.len() > 30);
        let shortest = distances.iter().copied().fold(f64::INFINITY, f64::min);
        let longest = distances.iter().copied().fold(0.0, f64::max);
        assert!(shortest >= MIN_MOVE_FRACTION - 1e-9);
        assert!(shortest < 0.25, "shortest stroll was {shortest}");
        assert!(longest > 0.5, "longest stroll was {longest}");
        assert!(
            pauses
                .iter()
                .all(|p| (PAUSE_MIN_SECS..=PAUSE_MAX_SECS).contains(p))
        );
        let pause_spread = pauses.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - pauses.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(pause_spread > 1.0, "rests barely varied: {pause_spread}");
        assert!(depth_trips > 10);
        assert!(up && down);
    }

    #[test]
    fn turns_inward_after_reaching_each_border() {
        let mut walk = PetWalk {
            x: 1.0,
            depth: 0.5,
            motion: Motion::Pausing {
                elapsed: 0.0,
                duration: 0.1,
            },
            rng: Rng::from_seed(31),
            arrived: true,
        };
        walk.advance(0.11);
        let leaving_right = walk.frame();
        assert!(leaving_right.walking);
        assert_eq!(leaving_right.facing, Facing::Left);

        let mut reached_left = false;
        for _ in 0..40_000 {
            walk.advance(0.05);
            if walk.x <= 1e-9 {
                reached_left = true;
                assert!(is_resting(&walk), "the pet should pause on arrival");
                break;
            }
        }
        assert!(reached_left, "pet never reached the left border");
        let mut leaving_left = walk.frame();
        for _ in 0..100 {
            walk.advance(0.05);
            leaving_left = walk.frame();
            if leaving_left.walking {
                break;
            }
        }
        assert!(leaving_left.walking);
        assert_eq!(leaving_left.facing, Facing::Right);
    }

    #[test]
    fn same_seed_replays_the_same_strolls() {
        let mut first = PetWalk::new(12345);
        let mut second = PetWalk::new(12345);
        for step in 0..1000 {
            let dt = 0.03 + (step % 7) as f64 * 0.011;
            first.advance(dt);
            second.advance(dt);
            assert_eq!(first.frame(), second.frame());
        }
        let mut different = PetWalk::new(54321);
        first = PetWalk::new(12345);
        let mut diverged = false;
        for _ in 0..200 {
            first.advance(0.1);
            different.advance(0.1);
            if first.frame() != different.frame() {
                diverged = true;
                break;
            }
        }
        assert!(diverged);
    }

    #[test]
    fn a_large_time_step_still_lands_on_valid_state() {
        let mut walk = PetWalk::new(41);
        walk.advance(3600.0);
        let frame = walk.frame();
        assert!((0.0..=1.0).contains(&frame.x));
        assert!((0.0..=1.0).contains(&frame.depth));
        assert!(frame.x.is_finite() && frame.depth.is_finite());
        assert!(is_resting(&walk) || frame.walking);
    }
}
