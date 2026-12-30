//! The fewest SWAPs, found by search, for small chips (ADR-069).
//!
//! Breadth first over where the gates' qubits are: each step is one SWAP, and every gate that
//! can then run is run at once (running early never costs a SWAP later). So the first time the
//! last gate runs, it ran with the fewest SWAPs that keep the source's gate order. Limits are
//! counts, never time, so the answer is the same everywhere.

use std::collections::HashMap;

use crate::native::hw::lower::Graph;

/// The most chip qubits (four bits each in the code of a layout).
const MOST_CHIP: usize = 16;
/// The most places the gates' qubits can start in.
const MOST_STARTS: usize = 400_000;
/// The most layouts kept.
const MOST_NODES: usize = 700_000;
/// The most gates.
const MOST_GATES: usize = 2000;
/// The most gate checks, which bounds the time on long circuits.
const MOST_CHECKS: usize = 6_000_000;

pub(crate) struct Answer {
    /// Chip qubit of each of `tracked` at the start.
    pub start: Vec<usize>,
    /// The SWAPs before each gate.
    pub script: Vec<Vec<(usize, usize)>>,
    pub swaps: usize,
}

struct Node {
    /// Chip qubit of tracked qubit `k` in bits `4k..4k+4`.
    code: u64,
    done: u32,
    parent: u32,
    swap: (u8, u8),
}

fn place_of(code: u64, k: usize) -> usize {
    ((code >> (4 * k)) & 15) as usize
}

/// Whether the chip qubits in `set` (a bit mask) form one connected piece.
fn joined(near: &[u16; MOST_CHIP], set: u16) -> bool {
    let mut reached = set & set.wrapping_neg();
    loop {
        let mut grown = reached;
        for p in 0..MOST_CHIP {
            if reached >> p & 1 == 1 {
                grown |= near[p] & set;
            }
        }
        if grown == reached {
            return reached == set;
        }
        reached = grown;
    }
}

/// `gates` hold indices into the `tracked` qubits. `fixed[k]` is the chip qubit tracked qubit
/// `k` must start on; `taken` are chip qubits held by other pinned qubits. `first` is a start
/// to prefer among equally good ones. `None` when the search is too big or cannot finish.
pub(crate) fn solve(
    g: &Graph,
    gates: &[Vec<usize>],
    fixed: &[Option<usize>],
    taken: &[usize],
    first: &[usize],
) -> Option<Answer> {
    let k = fixed.len();
    if g.n > MOST_CHIP || k > MOST_CHIP || gates.len() > MOST_GATES {
        return None;
    }
    let mut near = [0u16; MOST_CHIP];
    for (p, adj) in g.adj.iter().enumerate() {
        for &o in adj {
            near[p] |= 1 << o;
        }
    }
    let mut blocked: u16 = 0;
    for &p in taken.iter().chain(fixed.iter().flatten()) {
        blocked |= 1 << p;
    }
    let open = g.n - blocked.count_ones() as usize;
    let free: Vec<usize> = (0..k).filter(|&i| fixed[i].is_none()).collect();
    let mut many = 1usize;
    for i in 0..free.len() {
        many = many.checked_mul(open.checked_sub(i)?)?;
        if many > MOST_STARTS {
            return None;
        }
    }

    let mut nodes: Vec<Node> = Vec::new();
    let mut best: HashMap<u64, u32> = HashMap::new();
    let mut checks = 0usize;
    let advance = |code: u64, mut done: usize, checks: &mut usize| -> usize {
        while done < gates.len() {
            *checks += 1;
            let mut set = 0u16;
            for &q in &gates[done] {
                set |= 1 << place_of(code, q);
            }
            if !joined(&near, set) {
                break;
            }
            done += 1;
        }
        done
    };

    // every start, the preferred one first, then in number order
    let mut starts: Vec<u64> = Vec::new();
    let preferred = first
        .iter()
        .enumerate()
        .fold(0u64, |c, (i, &p)| c | (p as u64) << (4 * i));
    starts.push(preferred);
    let base = fixed
        .iter()
        .enumerate()
        .fold(0u64, |c, (i, p)| c | (p.unwrap_or(0) as u64) << (4 * i));
    fn each(free: &[usize], open: u16, n: usize, code: u64, out: &mut Vec<u64>) {
        let Some((&q, rest)) = free.split_first() else {
            out.push(code);
            return;
        };
        for p in 0..n {
            if open >> p & 1 == 1 {
                each(rest, open & !(1 << p), n, code | (p as u64) << (4 * q), out);
            }
        }
    }
    let all: u16 = (0..g.n).fold(0, |m, p| m | 1 << p);
    each(&free, all & !blocked, g.n, base, &mut starts);

    let finish = |nodes: &[Node], mut at: usize, total: usize| -> Answer {
        let mut script = vec![Vec::new(); total];
        let mut swaps = 0;
        while nodes[at].parent != u32::MAX {
            let parent = nodes[at].parent as usize;
            let (x, y) = nodes[at].swap;
            // made while the gate after the parent's last one was waiting
            script[nodes[parent].done as usize].push((usize::from(x), usize::from(y)));
            swaps += 1;
            at = parent;
        }
        for s in &mut script {
            s.reverse();
        }
        Answer {
            start: (0..k).map(|i| place_of(nodes[at].code, i)).collect(),
            script,
            swaps,
        }
    };

    for code in starts {
        if best.contains_key(&code) {
            continue;
        }
        let done = advance(code, 0, &mut checks);
        best.insert(code, done as u32);
        nodes.push(Node {
            code,
            done: done as u32,
            parent: u32::MAX,
            swap: (0, 0),
        });
        if done == gates.len() {
            return Some(finish(&nodes, nodes.len() - 1, gates.len()));
        }
        if checks > MOST_CHECKS {
            return None;
        }
    }
    let links: Vec<(usize, usize)> = (0..g.n)
        .flat_map(|a| {
            g.adj[a]
                .iter()
                .filter(move |&&b| b > a)
                .map(move |&b| (a, b))
        })
        .collect();
    let mut i = 0;
    while i < nodes.len() {
        let (code, done) = (nodes[i].code, nodes[i].done);
        // a better layout for this place has been found since
        if best.get(&code).is_some_and(|&d| d > done) {
            i += 1;
            continue;
        }
        for &(x, y) in &links {
            let mut next = code;
            let mut moved = false;
            for q in 0..k {
                let p = place_of(code, q);
                let to = if p == x {
                    y
                } else if p == y {
                    x
                } else {
                    continue;
                };
                next = next & !(15 << (4 * q)) | (to as u64) << (4 * q);
                moved = true;
            }
            if !moved {
                continue;
            }
            let after = advance(next, done as usize, &mut checks) as u32;
            if best.get(&next).is_some_and(|&d| d >= after) {
                continue;
            }
            best.insert(next, after);
            nodes.push(Node {
                code: next,
                done: after,
                parent: i as u32,
                swap: (x as u8, y as u8),
            });
            if after as usize == gates.len() {
                return Some(finish(&nodes, nodes.len() - 1, gates.len()));
            }
            if nodes.len() >= MOST_NODES || checks > MOST_CHECKS {
                return None;
            }
        }
        i += 1;
    }
    None
}
