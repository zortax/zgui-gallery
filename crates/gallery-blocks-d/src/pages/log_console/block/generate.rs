use super::data::{SEEDED, SOURCES, UPTIME_US};
use super::fill::{external, fill};
use super::line::{Level, Line};
use super::rng::Rng;
use super::templates::{BOOT, TEMPLATES};

/// How often each source speaks outside a burst, in the order of `SOURCES`.
const WEIGHTS: [u64; 9] = [5, 10, 12, 16, 18, 14, 9, 8, 6];
/// Which sources burst, and how often each one is the one that does.
const BURSTS: [(u8, u64); 5] = [(0, 3), (1, 2), (2, 2), (3, 4), (5, 3)];

/// Makes believable lines: one at a time, or a burst of one source in a few milliseconds.
pub struct Generator {
    rng: Rng,
    /// The outside address a burst of failed logins comes from.
    intruder: String,
}

impl Generator {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed),
            intruder: String::new(),
        }
    }

    /// The journal as it stands when the console opens: the boot, then six hours of a working
    /// day, spread so the newest line is the present.
    pub fn seed(&mut self) -> Vec<Line> {
        let mut lines = Vec::with_capacity(SEEDED + 4096);
        for (i, (source, level, text)) in BOOT.iter().enumerate() {
            let us = 1_100_000 + i as u64 * 130_000 + self.rng.below(90_000);
            let pid = SOURCES[usize::from(*source)].pid;
            lines.push(Line {
                us,
                source: *source,
                level: *level,
                pid,
                template: None,
                message: (*text).to_owned(),
            });
        }
        let start = lines.len();
        let mut raw = 0.0_f64;
        while lines.len() < SEEDED {
            raw += -(1.0 - self.rng.unit()).ln();
            lines.extend(self.event(0).into_iter().map(|(gap, mut line)| {
                raw += gap as f64 / 250_000.0;
                line.us = (raw * 1_000_000.0) as u64;
                line
            }));
        }
        lines.truncate(SEEDED);
        // Stretch the raw times over the hours between the end of the boot and now.
        let (from, to) = (7_000_000.0, UPTIME_US as f64);
        let last = lines[SEEDED - 1].us.max(1) as f64;
        for line in &mut lines[start..] {
            line.us = (from + line.us as f64 / last * (to - from)) as u64;
        }
        lines
    }

    /// What arrives in `span` microseconds from `from`: usually nothing or a line or two,
    /// sometimes a burst.
    pub fn tick(&mut self, from: u64, span: u64) -> Vec<Line> {
        let mut out = Vec::new();
        let count = u64::from(self.rng.chance(0.5)) + u64::from(self.rng.chance(0.3));
        for _ in 0..count {
            let at = from + self.rng.below(span);
            let source = self.rng.weighted(WEIGHTS.iter().copied()) as u8;
            out.push(self.one(at, source, false));
        }
        if self.rng.chance(0.025) {
            let at = from + self.rng.below(span / 2);
            out.extend(self.event_burst(at, 4_000));
        }
        out.sort_by_key(|line| line.us);
        out
    }

    /// One single line or one burst, as gaps in microseconds after the previous line.
    fn event(&mut self, at: u64) -> Vec<(u64, Line)> {
        if self.rng.chance(0.004) {
            let mut prev = at;
            return self
                .event_burst(at, 24_000)
                .into_iter()
                .map(|line| {
                    let gap = line.us - prev;
                    prev = line.us;
                    (gap, line)
                })
                .collect();
        }
        let source = self.rng.weighted(WEIGHTS.iter().copied()) as u8;
        vec![(0, self.one(at, source, false))]
    }

    /// A burst of one source, each line at most `gap` microseconds after the one before.
    fn event_burst(&mut self, at: u64, gap: u64) -> Vec<Line> {
        let source = BURSTS[self.rng.weighted(BURSTS.iter().map(|b| b.1))].0;
        self.intruder = external(&mut self.rng);
        let n = 6 + self.rng.below(20);
        let mut us = at;
        (0..n)
            .map(|_| {
                us += 300 + self.rng.below(gap);
                self.one(us, source, true)
            })
            .collect()
    }

    fn one(&mut self, us: u64, source: u8, burst: bool) -> Line {
        let choices: Vec<usize> = (0..TEMPLATES.len())
            .filter(|i| TEMPLATES[*i].source == source && (!burst || TEMPLATES[*i].burst))
            .collect();
        // Routine messages far outnumber trouble; a critical one is a rare event of its own.
        let weight = |i: &usize| {
            let t = &TEMPLATES[*i];
            u64::from(t.weight) * [6, 8, 6, 2, 1, 0][t.level.index()]
        };
        let critical = choices
            .iter()
            .copied()
            .find(|i| TEMPLATES[*i].level == Level::Critical);
        let index = match critical {
            Some(i) if !burst && self.rng.chance(0.002) => i,
            _ => choices[self.rng.weighted(choices.iter().map(weight))],
        };
        let template = &TEMPLATES[index];
        // A burst keeps one outside address; a single line gets one of its own.
        if !burst {
            self.intruder = external(&mut self.rng);
        }
        let pid = match source {
            0 => 40_000 + self.rng.below(20_000) as u32,
            _ => SOURCES[usize::from(source)].pid,
        };
        Line {
            us,
            source,
            level: template.level,
            pid,
            template: Some(index as u16),
            message: fill(&mut self.rng, &self.intruder, template.text, us),
        }
    }
}
