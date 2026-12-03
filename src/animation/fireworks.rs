use crate::render::TerminalRenderer;
use crossterm::style::Color;
use rand::prelude::*;
use std::io;

const MAX_ROCKETS: usize = 5;
const MAX_SHOTS: usize = PALETTE.len();
const ROCKET_SPEED: f32 = 0.45;
const MAX_FLIGHT_FRAMES: f32 = 24.0;
const GRAVITY: f32 = 0.007;
const DRAG: f32 = 0.97;
const SKY_TOP: f32 = 3.0;
const FADE_LIFE: f32 = 0.6;
const SPARK_GLYPHS: [char; 2] = ['*', '+'];
const PALETTE: [Color; 10] = [
    Color::Red,
    Color::Green,
    Color::Blue,
    Color::Yellow,
    Color::Rgb {
        r: 255,
        g: 140,
        b: 0,
    },
    Color::Rgb {
        r: 255,
        g: 105,
        b: 180,
    },
    Color::Cyan,
    Color::Rgb {
        r: 148,
        g: 87,
        b: 235,
    },
    Color::Magenta,
    Color::White,
];

struct Rocket {
    x: f32,
    y: f32,
    launch_y: f32,
    burst_y: f32,
    speed: f32,
    color: Color,
}

impl Rocket {
    fn cells(&self) -> impl Iterator<Item = (u16, u16, char, Color)> + '_ {
        [
            ('^', self.color),
            ('|', Color::Yellow),
            (':', Color::DarkYellow),
        ]
        .into_iter()
        .enumerate()
        .map(|(row, (ch, color))| (self.y + row as f32, ch, color))
        .filter(|(y, _, _)| *y < self.launch_y)
        .map(|(y, ch, color)| (self.x as u16, y as u16, ch, color))
    }
}

struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: u16,
    max_age: u16,
    bright_glyph: char,
}

impl Spark {
    fn glyph(&self) -> char {
        if (self.age as f32) < self.max_age as f32 * FADE_LIFE {
            self.bright_glyph
        } else {
            '.'
        }
    }
}

struct Burst {
    color: Color,
    sparks: Vec<Spark>,
}

impl Burst {
    fn new(x: f32, y: f32, color: Color, rng: &mut impl Rng) -> Self {
        let count = rng.random_range(18..28);
        let sparks = (0..count)
            .map(|i| {
                let angle =
                    i as f32 / count as f32 * std::f32::consts::TAU + rng.random::<f32>() * 0.2;
                let speed = rng.random_range(0.25..0.45);
                Spark {
                    x,
                    y,
                    vx: angle.cos() * speed * 2.0,
                    vy: angle.sin() * speed,
                    age: 0,
                    max_age: rng.random_range(26..40),
                    bright_glyph: SPARK_GLYPHS[rng.random_range(0..SPARK_GLYPHS.len())],
                }
            })
            .collect();
        Self { color, sparks }
    }

    fn update(&mut self, horizon_y: f32) {
        for spark in &mut self.sparks {
            spark.x += spark.vx;
            spark.y += spark.vy;
            spark.vx *= DRAG;
            spark.vy += GRAVITY;
            spark.age += 1;
        }
        self.sparks
            .retain(|s| s.age < s.max_age && (0.0..horizon_y).contains(&s.y));
    }

    fn cells(&self) -> impl Iterator<Item = (u16, u16, char, Color)> + '_ {
        self.sparks
            .iter()
            .filter(|spark| spark.x >= 0.0)
            .map(|spark| (spark.x as u16, spark.y as u16, spark.glyph(), self.color))
    }
}

pub struct Fireworks {
    rockets: Vec<Rocket>,
    bursts: Vec<Burst>,
    cooldown: u16,
}

impl Fireworks {
    pub fn new() -> Self {
        Self {
            rockets: Vec::with_capacity(MAX_ROCKETS),
            bursts: Vec::with_capacity(MAX_SHOTS),
            cooldown: 0,
        }
    }

    pub fn update(&mut self, terminal_width: u16, horizon_y: u16, rng: &mut impl Rng) {
        for rocket in &mut self.rockets {
            rocket.y -= rocket.speed;
        }

        let (exploded, flying): (Vec<_>, Vec<_>) =
            self.rockets.drain(..).partition(|r| r.y <= r.burst_y);
        self.rockets = flying;
        for rocket in exploded {
            self.bursts
                .push(Burst::new(rocket.x, rocket.y, rocket.color, rng));
        }

        for burst in &mut self.bursts {
            burst.update(horizon_y as f32);
        }
        self.bursts.retain(|burst| !burst.sparks.is_empty());

        if self.cooldown > 0 {
            self.cooldown -= 1;
        } else if self.rockets.len() < MAX_ROCKETS
            && self.rockets.len() + self.bursts.len() < MAX_SHOTS
            && terminal_width > 10
        {
            let lowest_burst = (horizon_y.saturating_sub(17) as f32).max(SKY_TOP + 2.0);
            let launch_y = horizon_y as f32;
            let burst_y = rng.random_range(SKY_TOP..lowest_burst);
            self.rockets.push(Rocket {
                x: rng.random_range(4.0..(terminal_width - 4) as f32),
                y: launch_y,
                launch_y,
                burst_y,
                speed: ((launch_y - burst_y) / MAX_FLIGHT_FRAMES).max(ROCKET_SPEED),
                color: self.free_color(rng),
            });
            self.cooldown = rng.random_range(2..8);
        }
    }

    fn colors_in_use(&self) -> impl Iterator<Item = Color> + '_ {
        self.rockets
            .iter()
            .map(|rocket| rocket.color)
            .chain(self.bursts.iter().map(|burst| burst.color))
    }

    fn free_color(&self, rng: &mut impl Rng) -> Color {
        let free: Vec<Color> = PALETTE
            .into_iter()
            .filter(|color| !self.colors_in_use().any(|used| used == *color))
            .collect();
        free.choose(rng).copied().unwrap_or(PALETTE[0])
    }

    fn cells(&self) -> impl Iterator<Item = (u16, u16, char, Color)> + '_ {
        self.rockets
            .iter()
            .flat_map(Rocket::cells)
            .chain(self.bursts.iter().flat_map(Burst::cells))
    }

    pub fn render(&self, renderer: &mut TerminalRenderer) -> io::Result<()> {
        for (x, y, ch, color) in self.cells() {
            renderer.render_char(x, y, ch, color)?;
        }
        Ok(())
    }
}

impl Default for Fireworks {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use std::collections::HashSet;

    const FRAMES: usize = 3000;

    fn run(width: u16, horizon_y: u16, mut check: impl FnMut(&Fireworks)) {
        let mut rng = StdRng::seed_from_u64(218);
        let mut fireworks = Fireworks::new();
        for _ in 0..FRAMES {
            fireworks.update(width, horizon_y, &mut rng);
            check(&fireworks);
        }
    }

    #[test]
    fn test_at_least_five_bursts_light_the_sky_together() {
        for (width, horizon_y) in [(70, 13), (120, 30), (220, 50)] {
            let mut most_bursts = 0;
            run(width, horizon_y, |fireworks| {
                most_bursts = most_bursts.max(fireworks.bursts.len());
            });
            assert!(most_bursts >= 5, "{width}x{horizon_y}: {most_bursts}");
        }
    }

    #[test]
    fn test_each_burst_draws_every_spark_in_its_own_color() {
        run(80, 20, |fireworks| {
            for burst in &fireworks.bursts {
                assert!(burst.cells().all(|(_, _, _, color)| color == burst.color));
            }
        });
    }

    #[test]
    fn test_shots_in_the_sky_never_share_a_color() {
        run(80, 20, |fireworks| {
            let colors: Vec<Color> = fireworks.colors_in_use().collect();
            let distinct: HashSet<Color> = colors.iter().copied().collect();
            assert_eq!(distinct.len(), colors.len());
        });
    }

    #[test]
    fn test_rocket_rises_with_its_trail_before_bursting() {
        let mut rng = StdRng::seed_from_u64(218);
        let mut fireworks = Fireworks::new();
        let mut trail_seen = false;
        while fireworks.bursts.is_empty() {
            fireworks.update(80, 20, &mut rng);
            let glyphs: Vec<char> = fireworks.cells().map(|(_, _, ch, _)| ch).collect();
            trail_seen |= ['^', '|', ':'].iter().all(|ch| glyphs.contains(ch));
        }
        assert!(trail_seen);
    }

    #[test]
    fn test_rocket_trail_stays_above_the_horizon() {
        run(80, 20, |fireworks| {
            assert!(
                fireworks
                    .rockets
                    .iter()
                    .flat_map(Rocket::cells)
                    .all(|(_, y, _, _)| y < 20)
            );
        });
    }

    #[test]
    fn test_sparks_stay_in_the_sky() {
        run(80, 20, |fireworks| {
            assert!(
                fireworks
                    .bursts
                    .iter()
                    .flat_map(Burst::cells)
                    .all(|(_, y, _, _)| y < 20)
            );
        });
    }

    #[test]
    fn test_sparks_mix_glyphs_and_fade_to_dots() {
        let mut glyphs = HashSet::new();
        run(80, 20, |fireworks| {
            glyphs.extend(
                fireworks
                    .bursts
                    .iter()
                    .flat_map(Burst::cells)
                    .map(|(_, _, ch, _)| ch),
            );
        });
        assert_eq!(glyphs, HashSet::from(['*', '+', '.']));
    }
}
