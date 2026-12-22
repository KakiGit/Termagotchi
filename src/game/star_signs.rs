//! The Star Signs collection: twelve small constellations that remember the
//! companions who have passed on.
//!
//! Figures are authored in a unit square. The UI fits that square into the sky
//! while preserving its shape. Each node list is also its illumination order:
//! the first star anchors a partial figure and later stars extend it.

use std::f32::consts::TAU;

pub const STAR_SIGN_COUNT: usize = 12;
pub const STAR_DESIGN_MIN: f32 = -0.08;
pub const STAR_DESIGN_MAX: f32 = 1.08;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StarSign {
    Aries,
    Taurus,
    Gemini,
    Cancer,
    Leo,
    Virgo,
    Libra,
    Scorpio,
    Sagittarius,
    Capricorn,
    Aquarius,
    Pisces,
}

#[derive(Debug, Clone, Copy)]
pub struct StarSignDef {
    pub label: &'static str,
    pub token: &'static str,
    /// Star positions in illumination order.
    pub nodes: &'static [(f32, f32)],
    /// Index pairs into `nodes`.
    pub edges: &'static [(u8, u8)],
}

impl StarSign {
    pub const ALL: [Self; STAR_SIGN_COUNT] = [
        Self::Aries,
        Self::Taurus,
        Self::Gemini,
        Self::Cancer,
        Self::Leo,
        Self::Virgo,
        Self::Libra,
        Self::Scorpio,
        Self::Sagittarius,
        Self::Capricorn,
        Self::Aquarius,
        Self::Pisces,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|sign| sign.def().token == token)
    }

    pub fn label(self) -> &'static str {
        self.def().label
    }

    pub fn principal_count(self) -> u32 {
        self.def().nodes.len() as u32
    }

    /// The visible companion-star positions, continuing around the figure.
    /// Placement is derived rather than stored so older saves keep working as
    /// the catalog grows.
    pub fn companion_points(self, count: usize) -> Vec<(f32, f32)> {
        let def = self.def();
        let mut accepted: Vec<(f32, f32)> = Vec::new();
        if count == 0 {
            return accepted;
        }
        // Rings with generous spacing give the constellation a halo of small
        // stars. Later companions fill the gaps and reach a little farther out.
        for ring in 0..40 {
            let radius = 0.55 + ring as f32 * 0.02;
            let slots = 72;
            for slot in 0..slots {
                let angle = self.index() as f32 * 0.41
                    + slot as f32 * TAU / slots as f32
                    + ring as f32 * 0.11;
                let x = 0.5 + angle.cos() * radius;
                let y = 0.5 + angle.sin() * radius * 0.94;
                if !(STAR_DESIGN_MIN + 0.015..=STAR_DESIGN_MAX - 0.015).contains(&x)
                    || !(STAR_DESIGN_MIN + 0.015..=STAR_DESIGN_MAX - 0.015).contains(&y)
                {
                    continue;
                }
                if def.nodes.iter().any(|node| distance((x, y), *node) < 0.16) {
                    continue;
                }
                if def.edges.iter().any(|&(a, b)| {
                    distance_to_segment((x, y), def.nodes[a as usize], def.nodes[b as usize])
                        < 0.085
                }) {
                    continue;
                }
                if accepted.iter().any(|&other| distance((x, y), other) < 0.14) {
                    continue;
                }
                accepted.push((x, y));
                if accepted.len() == count {
                    return accepted;
                }
            }
        }
        // Very large collections eventually exhaust well-spaced slots. Keep
        // placing stars in a deterministic scatter so every award still has
        // a visible home, even if the halo becomes dense.
        while accepted.len() < count {
            let seed = self.index() as u32 * 7919 + accepted.len() as u32 * 104_729 + 17;
            let x = STAR_DESIGN_MIN
                + 0.03
                + (seed % 997) as f32 / 996.0 * (STAR_DESIGN_MAX - STAR_DESIGN_MIN - 0.06);
            let y = STAR_DESIGN_MIN
                + 0.03
                + ((seed / 997) % 991) as f32 / 990.0 * (STAR_DESIGN_MAX - STAR_DESIGN_MIN - 0.06);
            accepted.push((x, y));
        }
        accepted
    }

    pub fn companion_point(self, index: u32) -> Option<(f32, f32)> {
        self.companion_points(index as usize + 1)
            .get(index as usize)
            .copied()
    }

    pub fn def(self) -> &'static StarSignDef {
        &DEFS[self.index()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StarPlacement {
    pub sign: StarSign,
    /// One-based total star number in this sign, including companion stars.
    pub ordinal: u32,
    /// False once the canonical figure is complete and companion stars begin.
    pub principal: bool,
    /// Canonical node index, or zero-based companion index.
    pub star_index: usize,
}

impl StarPlacement {
    pub fn keepsake_star(self) -> KeepsakeStar {
        KeepsakeStar {
            sign: self.sign,
            ordinal: self.ordinal,
            principal: self.principal,
        }
    }
}

/// Compact star reference stored on an album keepsake. The collection's own
/// progress is the source of truth; this only labels the remembered pet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeepsakeStar {
    pub sign: StarSign,
    pub ordinal: u32,
    pub principal: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StarSigns {
    lit: [u32; STAR_SIGN_COUNT],
    active: Option<StarSign>,
    last_generation: u32,
}

impl Default for StarSigns {
    fn default() -> Self {
        Self::new()
    }
}

impl StarSigns {
    pub fn new() -> Self {
        Self {
            lit: [0; STAR_SIGN_COUNT],
            active: None,
            last_generation: 0,
        }
    }

    pub fn from_saved(
        lit: [u32; STAR_SIGN_COUNT],
        active: Option<StarSign>,
        last_generation: u32,
    ) -> Self {
        let mut signs = Self {
            lit,
            active,
            last_generation,
        };
        signs.sanitize();
        signs
    }

    pub fn lit(&self) -> &[u32; STAR_SIGN_COUNT] {
        &self.lit
    }

    pub fn stars_for(&self, sign: StarSign) -> u32 {
        self.lit[sign.index()]
    }

    pub fn principal_lit(&self, sign: StarSign) -> u32 {
        self.stars_for(sign).min(sign.principal_count())
    }

    pub fn companion_count(&self, sign: StarSign) -> u32 {
        self.stars_for(sign).saturating_sub(sign.principal_count())
    }

    pub fn is_complete(&self, sign: StarSign) -> bool {
        self.stars_for(sign) >= sign.principal_count()
    }

    pub fn all_complete(&self) -> bool {
        StarSign::ALL.into_iter().all(|sign| self.is_complete(sign))
    }

    pub fn total_stars(&self) -> u32 {
        self.lit.iter().copied().fold(0, u32::saturating_add)
    }

    pub fn active(&self) -> Option<StarSign> {
        self.active
    }

    pub fn last_generation(&self) -> u32 {
        self.last_generation
    }

    pub fn pin(&mut self, sign: Option<StarSign>) {
        self.active = sign;
    }

    /// Toggle the sign shown in the meadow sky. Returns the new active sign.
    pub fn toggle_pin(&mut self, sign: StarSign) -> Option<StarSign> {
        self.active = if self.active == Some(sign) {
            None
        } else {
            Some(sign)
        };
        self.active
    }

    /// The sign that will receive the next star.
    pub fn next_sign(&self) -> Option<StarSign> {
        StarSign::ALL
            .into_iter()
            .find(|&sign| !self.is_complete(sign))
            .or_else(|| {
                let extras = StarSign::ALL
                    .into_iter()
                    .map(|sign| self.companion_count(sign) as usize)
                    .sum::<usize>();
                StarSign::from_index(extras % STAR_SIGN_COUNT)
            })
    }

    /// Light the next star for a generation that has just passed. One star is
    /// awarded per generation; repeated calls for the same generation are
    /// ignored so event replay and interrupted saves cannot duplicate a star.
    pub fn award(&mut self, generation: u32) -> Option<StarPlacement> {
        if generation <= self.last_generation {
            return None;
        }
        let placement = if let Some(sign) = StarSign::ALL
            .into_iter()
            .find(|&sign| !self.is_complete(sign))
        {
            let index = sign.index();
            let node = self.lit[index] as usize;
            self.lit[index] = self.lit[index].saturating_add(1);
            StarPlacement {
                sign,
                ordinal: self.lit[index],
                principal: true,
                star_index: node,
            }
        } else {
            let extras = StarSign::ALL
                .into_iter()
                .map(|sign| self.companion_count(sign) as usize)
                .sum::<usize>();
            let sign = StarSign::from_index(extras % STAR_SIGN_COUNT)
                .expect("a full collection still has a next sign");
            let index = sign.index();
            let companion_index = self.companion_count(sign) as usize;
            self.lit[index] = self.lit[index].saturating_add(1);
            StarPlacement {
                sign,
                ordinal: self.lit[index],
                principal: false,
                star_index: companion_index,
            }
        };
        self.last_generation = generation;
        Some(placement)
    }

    /// Clamp loaded data into a state the game could actually have produced.
    pub fn sanitize(&mut self) {
        const MAX_LIT: u32 = 10_000;
        for count in &mut self.lit {
            *count = (*count).min(MAX_LIT);
        }
        let frontier = StarSign::ALL
            .into_iter()
            .position(|sign| self.lit[sign.index()] < sign.principal_count());
        if let Some(frontier) = frontier {
            for (index, sign) in StarSign::ALL.into_iter().enumerate() {
                if index < frontier {
                    self.lit[index] = self.lit[index].min(sign.principal_count());
                } else if index > frontier {
                    self.lit[index] = 0;
                }
            }
        }
    }
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

fn distance_to_segment(point: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let length_sq = dx * dx + dy * dy;
    if length_sq <= f32::EPSILON {
        return distance(point, a);
    }
    let t = (((point.0 - a.0) * dx + (point.1 - a.1) * dy) / length_sq).clamp(0.0, 1.0);
    distance(point, (a.0 + dx * t, a.1 + dy * t))
}

static DEFS: [StarSignDef; STAR_SIGN_COUNT] = [
    StarSignDef {
        label: "Aries",
        token: "aries",
        nodes: &[
            (0.18, 0.3),
            (0.36, 0.46),
            (0.5, 0.68),
            (0.68, 0.48),
            (0.86, 0.34),
        ],
        edges: &[(0, 1), (1, 2), (2, 3), (3, 4)],
    },
    StarSignDef {
        label: "Taurus",
        token: "taurus",
        nodes: &[
            (0.44, 0.58),
            (0.62, 0.6),
            (0.32, 0.42),
            (0.12, 0.16),
            (0.75, 0.42),
            (0.9, 0.16),
            (0.34, 0.88),
            (0.68, 0.88),
        ],
        edges: &[(0, 1), (0, 2), (2, 3), (1, 4), (4, 5), (0, 6), (1, 7)],
    },
    StarSignDef {
        label: "Gemini",
        token: "gemini",
        nodes: &[
            (0.32, 0.16),
            (0.68, 0.12),
            (0.28, 0.42),
            (0.72, 0.38),
            (0.31, 0.68),
            (0.69, 0.64),
            (0.2, 0.92),
            (0.8, 0.9),
        ],
        edges: &[
            (0, 1),
            (0, 2),
            (1, 3),
            (2, 4),
            (3, 5),
            (2, 3),
            (4, 5),
            (4, 6),
            (5, 7),
        ],
    },
    StarSignDef {
        label: "Cancer",
        token: "cancer",
        nodes: &[
            (0.5, 0.46),
            (0.26, 0.14),
            (0.76, 0.18),
            (0.38, 0.68),
            (0.22, 0.92),
            (0.78, 0.88),
        ],
        edges: &[(0, 1), (0, 2), (0, 3), (3, 4), (0, 5)],
    },
    StarSignDef {
        label: "Leo",
        token: "leo",
        nodes: &[
            (0.2, 0.66),
            (0.25, 0.45),
            (0.4, 0.24),
            (0.62, 0.18),
            (0.77, 0.3),
            (0.55, 0.52),
            (0.5, 0.76),
            (0.86, 0.8),
        ],
        edges: &[(0, 1), (1, 2), (2, 3), (3, 4), (3, 5), (5, 6), (5, 7)],
    },
    StarSignDef {
        label: "Virgo",
        token: "virgo",
        nodes: &[
            (0.28, 0.78),
            (0.37, 0.57),
            (0.49, 0.38),
            (0.3, 0.2),
            (0.17, 0.43),
            (0.66, 0.25),
            (0.82, 0.4),
            (0.62, 0.62),
            (0.77, 0.86),
        ],
        edges: &[
            (0, 1),
            (1, 2),
            (2, 3),
            (2, 4),
            (2, 5),
            (5, 6),
            (1, 7),
            (7, 8),
        ],
    },
    StarSignDef {
        label: "Libra",
        token: "libra",
        nodes: &[
            (0.5, 0.3),
            (0.14, 0.26),
            (0.86, 0.26),
            (0.18, 0.64),
            (0.82, 0.64),
            (0.5, 0.56),
            (0.5, 0.88),
        ],
        edges: &[(0, 1), (0, 2), (1, 3), (2, 4), (0, 5), (5, 6)],
    },
    StarSignDef {
        label: "Scorpio",
        token: "scorpio",
        nodes: &[
            (0.5, 0.38),
            (0.68, 0.3),
            (0.84, 0.26),
            (0.9, 0.1),
            (0.88, 0.43),
            (0.68, 0.52),
            (0.66, 0.74),
            (0.5, 0.9),
            (0.3, 0.86),
            (0.2, 0.68),
        ],
        edges: &[
            (0, 1),
            (1, 2),
            (2, 3),
            (2, 4),
            (1, 5),
            (5, 6),
            (6, 7),
            (7, 8),
            (8, 9),
        ],
    },
    StarSignDef {
        label: "Sagittarius",
        token: "sagittarius",
        nodes: &[
            (0.46, 0.55),
            (0.42, 0.32),
            (0.58, 0.16),
            (0.2, 0.32),
            (0.24, 0.62),
            (0.72, 0.34),
            (0.9, 0.46),
            (0.78, 0.84),
            (0.4, 0.84),
        ],
        edges: &[
            (0, 1),
            (1, 2),
            (1, 3),
            (3, 4),
            (4, 0),
            (0, 5),
            (5, 6),
            (0, 7),
            (0, 8),
        ],
    },
    StarSignDef {
        label: "Capricorn",
        token: "capricorn",
        nodes: &[
            (0.16, 0.28),
            (0.42, 0.2),
            (0.86, 0.3),
            (0.78, 0.64),
            (0.52, 0.82),
            (0.24, 0.68),
            (0.44, 0.48),
        ],
        edges: &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0), (1, 6)],
    },
    StarSignDef {
        label: "Aquarius",
        token: "aquarius",
        nodes: &[
            (0.16, 0.46),
            (0.32, 0.4),
            (0.46, 0.52),
            (0.62, 0.4),
            (0.76, 0.54),
            (0.9, 0.44),
            (0.28, 0.7),
            (0.46, 0.84),
            (0.68, 0.78),
        ],
        edges: &[
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 4),
            (4, 5),
            (1, 6),
            (6, 7),
            (7, 8),
            (3, 8),
        ],
    },
    StarSignDef {
        label: "Pisces",
        token: "pisces",
        nodes: &[
            (0.5, 0.58),
            (0.36, 0.38),
            (0.3, 0.18),
            (0.12, 0.26),
            (0.22, 0.42),
            (0.64, 0.38),
            (0.72, 0.18),
            (0.9, 0.26),
            (0.8, 0.42),
        ],
        edges: &[
            (0, 1),
            (0, 5),
            (1, 2),
            (2, 3),
            (3, 4),
            (4, 1),
            (5, 6),
            (6, 7),
            (7, 8),
            (8, 5),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_twelve_valid_unique_signs() {
        let mut tokens = std::collections::HashSet::new();
        for sign in StarSign::ALL {
            let def = sign.def();
            assert!(tokens.insert(def.token));
            assert!(def.nodes.len() >= 5);
            for &(x, y) in def.nodes {
                assert!((0.0..=1.0).contains(&x));
                assert!((0.0..=1.0).contains(&y));
            }
            for &(a, b) in def.edges {
                assert!((a as usize) < def.nodes.len());
                assert!((b as usize) < def.nodes.len());
                assert_ne!(a, b);
            }
            assert_eq!(StarSign::from_token(def.token), Some(sign));
            assert_eq!(StarSign::from_index(sign.index()), Some(sign));
        }
        assert_eq!(tokens.len(), STAR_SIGN_COUNT);
    }

    #[test]
    fn companions_stay_inside_the_halo_and_clear_the_figure() {
        for sign in StarSign::ALL {
            let def = sign.def();
            let companions = sign.companion_points(24);
            assert_eq!(companions.len(), 24, "{}", sign.label());
            for (index, &point) in companions.iter().enumerate() {
                assert!(point.0 >= STAR_DESIGN_MIN && point.0 <= STAR_DESIGN_MAX);
                assert!(point.1 >= STAR_DESIGN_MIN && point.1 <= STAR_DESIGN_MAX);
                for &node in def.nodes {
                    assert!(
                        distance(point, node) >= 0.159,
                        "{} star overlaps node",
                        sign.label()
                    );
                }
                for &other in &companions[..index] {
                    assert!(distance(point, other) >= 0.139);
                }
            }
        }
    }

    #[test]
    fn one_sign_fills_before_the_next_begins() {
        let mut stars = StarSigns::new();
        let aries = StarSign::Aries.principal_count();
        for generation in 1..=aries {
            let placement = stars.award(generation).expect("new generation");
            assert_eq!(placement.sign, StarSign::Aries);
            assert!(placement.principal);
            assert_eq!(placement.star_index + 1, generation as usize);
        }
        assert!(stars.is_complete(StarSign::Aries));
        let next = stars.award(aries + 1).expect("next sign");
        assert_eq!(next.sign, StarSign::Taurus);
        assert_eq!(next.star_index, 0);
    }

    #[test]
    fn awards_are_idempotent_per_generation() {
        let mut stars = StarSigns::new();
        assert!(stars.award(4).is_some());
        assert!(stars.award(4).is_none());
        assert!(stars.award(3).is_none());
        assert_eq!(stars.total_stars(), 1);
        assert_eq!(stars.last_generation(), 4);
        assert!(stars.award(5).is_some());
    }

    #[test]
    fn completed_figures_gain_rotating_companions_without_a_cap() {
        let mut stars = StarSigns::new();
        let mut generation = 0;
        while !stars.all_complete() {
            generation += 1;
            let placement = stars.award(generation).expect("principal star");
            assert!(placement.principal);
        }
        let first = stars.award(generation + 1).expect("companion");
        assert!(!first.principal);
        assert_eq!(first.sign, StarSign::Aries);
        assert_eq!(first.star_index, 0);
        let second = stars.award(generation + 2).expect("companion");
        assert_eq!(second.sign, StarSign::Taurus);
        for extra in 0..10 {
            let many = stars
                .award(generation + 3 + extra)
                .expect("still earning stars");
            assert!(!many.principal);
        }
        assert!(stars.total_stars() > 100);
    }

    #[test]
    fn pinning_is_independent_from_progress() {
        let mut stars = StarSigns::new();
        assert_eq!(stars.active(), None);
        assert_eq!(stars.toggle_pin(StarSign::Leo), Some(StarSign::Leo));
        assert_eq!(stars.active(), Some(StarSign::Leo));
        assert_eq!(stars.toggle_pin(StarSign::Leo), None);
        assert_eq!(stars.total_stars(), 0);
    }

    #[test]
    fn sanitize_removes_impossible_gaps_and_extra_stars() {
        let signs = StarSigns::from_saved(
            [9, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            Some(StarSign::Pisces),
            7,
        );
        assert_eq!(signs.stars_for(StarSign::Aries), 5);
        assert_eq!(signs.stars_for(StarSign::Taurus), 1);
        assert_eq!(signs.active(), Some(StarSign::Pisces));

        let mut full = [0; STAR_SIGN_COUNT];
        for (index, sign) in StarSign::ALL.into_iter().enumerate() {
            full[index] = sign.principal_count() + index as u32;
        }
        let signs = StarSigns::from_saved(full, None, 0);
        assert!(signs.all_complete());
        assert_eq!(signs.companion_count(StarSign::Aries), 0);
        assert_eq!(signs.companion_count(StarSign::Pisces), 11);
    }

    #[test]
    fn every_companion_ordinal_has_a_position() {
        for sign in StarSign::ALL {
            let companions = sign.companion_points(300);
            assert_eq!(companions.len(), 300);
            for &(x, y) in &companions {
                assert!((STAR_DESIGN_MIN..=STAR_DESIGN_MAX).contains(&x));
                assert!((STAR_DESIGN_MIN..=STAR_DESIGN_MAX).contains(&y));
            }
            assert!(sign.companion_point(299).is_some());
        }
    }
}
