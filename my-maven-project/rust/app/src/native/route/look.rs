//! The look-ahead SWAP chooser (after SABRE, Li, Ding, Xie 2019, and LightSABRE), ADR-069.
//!
//! Gates keep the order of the source. For the gate that cannot run yet, every SWAP on a link
//! next to one of its two qubits is scored by how close it brings that gate and the next few,
//! and the best one is made. Everything is deterministic: ties are broken by a small seeded
//! generator, and nothing depends on time, threads or the order of a hash map.

use crate::native::hw::lower::Graph;

/// What the router should keep small.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Minimize {
    /// The number of SWAPs (then the depth).
    #[default]
    Swaps,
    /// The depth, one layer per gate or SWAP (then the number of SWAPs).
    Depth,
}

impl Minimize {
    pub fn parse(text: &str) -> Result<Minimize, String> {
        match text.to_ascii_lowercase().as_str() {
            "swaps" => Ok(Minimize::Swaps),
            "depth" => Ok(Minimize::Depth),
            _ => Err(format!("minimize is swaps or depth, not '{text}'")),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Minimize::Swaps => "swaps",
            Minimize::Depth => "depth",
        }
    }

    /// The smaller, the better.
    pub(crate) fn cost(self, swaps: usize, depth: usize) -> (usize, usize) {
        match self {
            Minimize::Swaps => (swaps, depth),
            Minimize::Depth => (depth, swaps),
        }
    }
}

/// Numbers that differ between the trials.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Params {
    /// How many later gates are looked at.
    pub window: usize,
    /// Their weight against the gate at hand.
    pub weight: f64,
    /// The weight of how busy the two chip qubits of a SWAP already are.
    pub depth: f64,
    pub seed: u64,
}

impl Params {
    pub(crate) const BASE: Params = Params {
        window: 20,
        weight: 0.5,
        depth: 0.0,
        seed: 1,
    };
}

/// xorshift64*: the same numbers on every machine.
#[derive(Clone, Copy)]
pub(crate) struct Random(u64);

impl Random {
    pub(crate) fn new(seed: u64) -> Random {
        Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub(crate) fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        ((self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as usize) % n.max(1)
    }
}

/// The distance between every two chip qubits (`FAR` when there is no way).
pub(crate) struct Distances {
    n: usize,
    d: Vec<u16>,
}

const FAR: u16 = u16::MAX;

impl Distances {
    pub(crate) fn new(g: &Graph) -> Distances {
        let n = g.n;
        let mut d = vec![FAR; n * n];
        let mut queue = Vec::with_capacity(n);
        for from in 0..n {
            let row = &mut d[from * n..(from + 1) * n];
            row[from] = 0;
            queue.clear();
            queue.push(from);
            let mut i = 0;
            while i < queue.len() {
                let x = queue[i];
                i += 1;
                for &y in &g.adj[x] {
                    if row[y] == FAR {
                        row[y] = row[x] + 1;
                        queue.push(y);
                    }
                }
            }
        }
        Distances { n, d }
    }

    pub(crate) fn reaches(&self, a: usize, b: usize) -> bool {
        self.d[a * self.n + b] != FAR
    }

    pub(crate) fn get(&self, a: usize, b: usize) -> usize {
        usize::from(self.d[a * self.n + b])
    }

    pub(crate) fn connected(&self) -> bool {
        self.d.iter().all(|&d| d != FAR)
    }
}

/// Where the circuit's qubits are while SWAPs are chosen.
#[derive(Clone)]
pub(crate) struct Layout {
    /// Chip qubit of each circuit qubit.
    pub at: Vec<usize>,
    /// Circuit qubit on each chip qubit.
    pub who: Vec<Option<usize>>,
}

impl Layout {
    pub(crate) fn new(at: &[usize], chip: usize) -> Layout {
        let mut who = vec![None; chip];
        for (q, &p) in at.iter().enumerate() {
            who[p] = Some(q);
        }
        Layout {
            at: at.to_vec(),
            who,
        }
    }

    pub(crate) fn exchange(&mut self, x: usize, y: usize) {
        self.who.swap(x, y);
        for p in [x, y] {
            if let Some(q) = self.who[p] {
                self.at[q] = p;
            }
        }
    }
}

/// The SWAPs that bring the circuit qubits `a` and `b` next to each other, made on `layout`
/// and counted into `level` (layers used per chip qubit). `ahead` are the pairs of the later
/// gates, nearest first. `None` when no path joins them.
#[allow(clippy::too_many_arguments)]
pub(crate) fn swaps_for(
    g: &Graph,
    dist: &Distances,
    layout: &mut Layout,
    level: &mut [usize],
    (a, b): (usize, usize),
    ahead: &[(usize, usize)],
    params: Params,
    random: &mut Random,
) -> Option<Vec<(usize, usize)>> {
    let mut made: Vec<(usize, usize)> = Vec::new();
    let first = dist.get(layout.at[a], layout.at[b]);
    if first == usize::from(FAR) {
        return None;
    }
    let ahead = &ahead[..ahead.len().min(params.window)];
    // chip qubits that were just swapped count as worse, so that the search does not turn round
    let mut used: Vec<(usize, u32)> = Vec::new();
    while !g.linked(layout.at[a], layout.at[b]) {
        if made.len() > 2 * first + 4 {
            // no luck: walk the rest of the way
            let path = g.path(layout.at[a], layout.at[b])?;
            for w in path[..path.len() - 1].windows(2) {
                layout.exchange(w[0], w[1]);
                bump(level, w[0], w[1]);
                made.push((w[0], w[1]));
            }
            break;
        }
        let mut candidates: Vec<(usize, usize)> = Vec::new();
        for p in [layout.at[a], layout.at[b]] {
            for &o in &g.adj[p] {
                let c = (p.min(o), p.max(o));
                if !candidates.contains(&c) && made.last() != Some(&c) {
                    candidates.push(c);
                }
            }
        }
        let lowest = candidates
            .iter()
            .map(|&(x, y)| level[x].max(level[y]))
            .min()
            .unwrap_or(0);
        let mut best: Vec<(usize, usize)> = Vec::new();
        let mut least = f64::INFINITY;
        for &(x, y) in &candidates {
            let after = |q: usize| {
                let p = layout.at[q];
                if p == x {
                    y
                } else if p == y {
                    x
                } else {
                    p
                }
            };
            let mut score = dist.get(after(a), after(b)) as f64;
            if !ahead.is_empty() {
                let later: usize = ahead
                    .iter()
                    .map(|&(c, d)| dist.get(after(c), after(d)))
                    .sum();
                score += params.weight * later as f64 / ahead.len() as f64;
            }
            let again = |p: usize| used.iter().find(|u| u.0 == p).map_or(0, |u| u.1);
            score *= 1.0 + 0.001 * f64::from(again(x).max(again(y)));
            score += params.depth * (level[x].max(level[y]) - lowest) as f64;
            if score < least - 1e-9 {
                least = score;
                best.clear();
            }
            if score <= least + 1e-9 {
                best.push((x, y));
            }
        }
        // only the step just made is left out; with no other way, walk
        let Some(&(x, y)) = best.get(random.below(best.len())) else {
            let path = g.path(layout.at[a], layout.at[b])?;
            layout.exchange(path[0], path[1]);
            bump(level, path[0], path[1]);
            made.push((path[0], path[1]));
            continue;
        };
        for p in [x, y] {
            match used.iter_mut().find(|u| u.0 == p) {
                Some(u) => u.1 += 1,
                None => used.push((p, 1)),
            }
        }
        layout.exchange(x, y);
        bump(level, x, y);
        made.push((x, y));
    }
    Some(made)
}

/// One more layer on chip qubits `x` and `y`.
pub(crate) fn bump(level: &mut [usize], x: usize, y: usize) {
    let next = level[x].max(level[y]) + 1;
    level[x] = next;
    level[y] = next;
}

/// A run over a plain list of two-qubit gates: the SWAPs before each, and the depth. Used to
/// look for a start layout, and for the hardware circuits.
pub(crate) struct Flat {
    pub script: Vec<Vec<(usize, usize)>>,
    pub swaps: usize,
    pub depth: usize,
    pub end: Layout,
}

pub(crate) fn flat(
    g: &Graph,
    dist: &Distances,
    start: &[usize],
    pairs: &[(usize, usize)],
    params: Params,
    most: usize,
) -> Option<Flat> {
    let mut layout = Layout::new(start, g.n);
    let mut level = vec![0; g.n];
    let mut random = Random::new(params.seed);
    let mut script = Vec::with_capacity(pairs.len());
    let mut swaps = 0;
    for (k, &pair) in pairs.iter().enumerate() {
        let made = swaps_for(
            g,
            dist,
            &mut layout,
            &mut level,
            pair,
            &pairs[k + 1..],
            params,
            &mut random,
        )?;
        swaps += made.len();
        if swaps > most {
            return None;
        }
        script.push(made);
        bump(&mut level, layout.at[pair.0], layout.at[pair.1]);
    }
    Some(Flat {
        script,
        swaps,
        depth: level.into_iter().max().unwrap_or(0),
        end: layout,
    })
}

/// The most gates a start layout is refined on: the first ones decide it.
const REFINE_GATES: usize = 2000;
/// Gate passes spent on start layouts, shared between the starts.
const REFINE_WORK: usize = 60_000;
/// SWAPs spent on start layouts, all starts together: far apart on a long chip, each gate
/// costs hundreds.
const REFINE_SWAPS: usize = 200_000;
/// The most seeded starts.
const MOST_STARTS: usize = 8;

/// Start layouts to try besides `base`: routed forwards and backwards from `base` and from
/// seeded random places, keeping where the qubits end (Li, Ding, Xie). Only the qubits not in
/// `pins` move. Empty when there is nothing to choose.
pub(crate) fn starts(
    g: &Graph,
    dist: &Distances,
    base: &[usize],
    pins: &[(usize, usize)],
    pairs: &[(usize, usize)],
) -> Vec<Vec<usize>> {
    let free: Vec<usize> = (0..base.len())
        .filter(|q| !pins.iter().any(|p| p.0 == *q) && pairs.iter().any(|g| g.0 == *q || g.1 == *q))
        .collect();
    if free.is_empty() || pairs.is_empty() || !dist.connected() {
        return Vec::new();
    }
    let forward = &pairs[..pairs.len().min(REFINE_GATES)];
    let backward: Vec<(usize, usize)> = forward.iter().rev().copied().collect();
    let count = (REFINE_WORK / (6 * forward.len())).clamp(1, MOST_STARTS);
    let mut random = Random::new(7);
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut left = REFINE_SWAPS;
    for i in 0..=count {
        if left == 0 {
            break;
        }
        let mut at = base.to_vec();
        if i > 0 {
            scatter(g, &mut at, &free, pins, &mut random);
        }
        for pass in 0..6 {
            let list = if pass % 2 == 0 { forward } else { &backward };
            // the pinned qubits start where they were told, whatever the last pass did
            if pass > 0 {
                restore(&mut at, pins);
            }
            let params = Params {
                seed: (i + 1) as u64,
                ..Params::BASE
            };
            match flat(g, dist, &at, list, params, left) {
                Some(run) => {
                    left -= run.swaps;
                    at = run.end.at;
                }
                None => {
                    left = 0;
                    break;
                }
            }
        }
        restore(&mut at, pins);
        tidy_idle(g.n, &mut at, pins, pairs);
        if at != base && !out.contains(&at) {
            out.push(at);
        }
    }
    out
}

/// Puts the pinned qubits back on their chip qubits, giving what was there their places.
fn restore(at: &mut [usize], pins: &[(usize, usize)]) {
    for &(q, p) in pins {
        if at[q] != p {
            if let Some(other) = at.iter().position(|&x| x == p) {
                at[other] = at[q];
            }
            at[q] = p;
        }
    }
}

/// Qubits with no two-qubit gate and no pin take the lowest free chip qubits, which reads best.
pub(crate) fn tidy_idle(
    chip: usize,
    at: &mut [usize],
    pins: &[(usize, usize)],
    pairs: &[(usize, usize)],
) {
    let idle: Vec<usize> = (0..at.len())
        .filter(|q| {
            !pins.iter().any(|p| p.0 == *q) && !pairs.iter().any(|g| g.0 == *q || g.1 == *q)
        })
        .collect();
    let mut taken = vec![false; chip];
    for (q, &p) in at.iter().enumerate() {
        if !idle.contains(&q) {
            taken[p] = true;
        }
    }
    let mut free = (0..chip).filter(|&p| !taken[p]);
    for &q in &idle {
        if let Some(p) = free.next() {
            at[q] = p;
        }
    }
}

/// Moves the free qubits to a random compact patch of the chip.
fn scatter(
    g: &Graph,
    at: &mut [usize],
    free: &[usize],
    pins: &[(usize, usize)],
    random: &mut Random,
) {
    let mut taken = vec![false; g.n];
    for &(_, p) in pins {
        taken[p] = true;
    }
    let mut seen = vec![false; g.n];
    let start = random.below(g.n);
    seen[start] = true;
    let mut patch = vec![start];
    let mut places = Vec::new();
    let mut i = 0;
    while i < patch.len() && places.len() < free.len() {
        let x = patch[i];
        i += 1;
        if !taken[x] {
            places.push(x);
        }
        for &y in &g.adj[x] {
            if !seen[y] {
                seen[y] = true;
                patch.push(y);
            }
        }
    }
    if places.len() < free.len() {
        return;
    }
    for k in (1..places.len()).rev() {
        places.swap(k, random.below(k + 1));
    }
    for (&q, &p) in free.iter().zip(&places) {
        if let Some(other) = at.iter().position(|&x| x == p) {
            at[other] = at[q];
        }
        at[q] = p;
    }
}

/// The settings tried, in this order (the first wins a tie): the ones for few SWAPs, then,
/// for a small depth, the ones that avoid busy chip qubits.
fn rounds(minimize: Minimize) -> Vec<Vec<Params>> {
    let base = [
        (20, 0.5),
        (20, 1.0),
        (8, 0.5),
        (40, 0.7),
        (0, 0.0),
        (4, 0.3),
    ];
    let with = |window, weight, depth, seed| Params {
        window,
        weight,
        depth,
        seed,
    };
    let mut out = vec![
        (1..=2)
            .flat_map(|seed| base.map(|(n, w)| with(n, w, 0.0, seed)))
            .collect::<Vec<_>>(),
    ];
    if minimize == Minimize::Depth {
        out.push(
            [0.1, 0.3, 1.0]
                .iter()
                .flat_map(|&d| base[..4].iter().map(move |&(n, w)| with(n, w, d, 1)))
                .collect(),
        );
    }
    out
}

/// The work (gates and SWAPs) the trials of one round may do together.
const TRIAL_WORK: usize = 300_000;
const MOST_TRIALS: usize = 120;

/// Runs `cost` for every start and setting that the work limit allows, and keeps the best:
/// `(start, settings)`. The first start with the first setting always runs. `Depth` runs all
/// that `Swaps` runs and then more, so it never ends up deeper.
pub(crate) fn best<T: Ord>(
    starts: &[Vec<usize>],
    minimize: Minimize,
    size: usize,
    mut cost: impl FnMut(&[usize], Params) -> Option<(T, usize)>,
) -> Option<(usize, Params)> {
    let mut best: Option<(T, usize, Params)> = None;
    for settings in rounds(minimize) {
        let mut spent = 0;
        let mut tried = 0;
        // settings first, so that a short budget still sees several starts
        'round: for params in &settings {
            for (i, start) in starts.iter().enumerate() {
                if tried >= MOST_TRIALS || (tried > 0 && spent >= TRIAL_WORK) {
                    break 'round;
                }
                tried += 1;
                match cost(start, *params) {
                    Some((c, swaps)) => {
                        spent += size + swaps;
                        if best.as_ref().is_none_or(|b| c < b.0) {
                            best = Some((c, i, *params));
                        }
                    }
                    None => spent += TRIAL_WORK / 3,
                }
            }
        }
    }
    best.map(|b| (b.1, b.2))
}
