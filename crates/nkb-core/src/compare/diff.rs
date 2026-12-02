//! The shortest edit between two sequences: Myers' algorithm (1986, "An O(ND)
//! Difference Algorithm and Its Variations"), section 3.
//!
//! The common start and end are taken off before the search, so it only walks
//! the part that differs. The search keeps, for every round, the furthest
//! point each diagonal reached, and walks back from the end through those to
//! find the path - memory that grows with the square of the number of edits,
//! which is why the caller bounds the edits and this module bounds the steps.

use std::ops::Range;

/// One move along the path from the start of both sequences to their end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// The item is in both.
    Same,
    /// The item of the first sequence is taken out.
    Out,
    /// The item of the second sequence is put in.
    In,
}

/// The places where `first` and `second` differ, as pairs of ranges: the items
/// taken out of the first, and the items of the second put in their place.
/// Either range of a pair may be empty, never both.
///
/// `None` when the shortest edit takes out and puts in more than `most` items
/// together, or when finding it would take more than `steps` comparisons.
pub(super) fn changes<T: PartialEq>(
    first: &[T],
    second: &[T],
    most: usize,
    steps: usize,
) -> Option<Vec<(Range<usize>, Range<usize>)>> {
    let start = first.iter().zip(second).take_while(|(a, b)| a == b).count();
    let (first_rest, second_rest) = (first.get(start..)?, second.get(start..)?);
    let end = first_rest
        .iter()
        .rev()
        .zip(second_rest.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let a = first_rest.get(..first_rest.len() - end)?;
    let b = second_rest.get(..second_rest.len() - end)?;
    let path = path(a, b, most, steps)?;
    Some(grouped(&path, start))
}

/// The shortest path through the edit graph of `a` and `b`.
fn path<T: PartialEq>(a: &[T], b: &[T], most: usize, steps: usize) -> Option<Vec<Step>> {
    let (n, m) = (signed(a.len())?, signed(b.len())?);
    let limit = signed(most)?.min(n + m);
    // The furthest x reached on each diagonal k, at index k + center. Rounds
    // read one diagonal beyond the ones they write, so the frontier is wider
    // by one on each side.
    let center = limit + 1;
    let mut frontier = vec![0isize; usize::try_from(2 * limit + 3).ok()?];
    // The frontier as it stood before each round, diagonals -(d+1) to d+1.
    let mut rounds: Vec<Vec<isize>> = Vec::new();
    let mut spent = 0usize;
    for d in 0..=limit {
        rounds.push(
            frontier
                .get(index(center - d - 1)?..=index(center + d + 1)?)?
                .to_vec(),
        );
        for k in (-d..=d).step_by(2) {
            let below = *frontier.get(index(center + k - 1)?)?;
            let above = *frontier.get(index(center + k + 1)?)?;
            let mut x = if k == -d || (k != d && below < above) {
                above
            } else {
                below + 1
            };
            let mut y = x - k;
            while x < n && y < m && a.get(index(x)?) == b.get(index(y)?) {
                x += 1;
                y += 1;
                spent += 1;
            }
            spent += 1;
            if spent > steps {
                return None;
            }
            *frontier.get_mut(index(center + k)?)? = x;
            if x >= n && y >= m {
                return walk_back(&rounds, n, m);
            }
        }
    }
    None
}

/// The steps of the path that ended at `(n, m)` in the last round of `rounds`,
/// from the start.
fn walk_back(rounds: &[Vec<isize>], n: isize, m: isize) -> Option<Vec<Step>> {
    let mut steps = Vec::new();
    let (mut x, mut y) = (n, m);
    for (d, before) in rounds.iter().enumerate().rev() {
        let d = signed(d)?;
        let at = |k: isize| index(k + d + 1).and_then(|i| before.get(i).copied());
        let k = x - y;
        let down = k == -d || (k != d && at(k - 1)? < at(k + 1)?);
        let previous_k = if down { k + 1 } else { k - 1 };
        let previous_x = at(previous_k)?;
        let previous_y = previous_x - previous_k;
        while x > previous_x && y > previous_y {
            steps.push(Step::Same);
            x -= 1;
            y -= 1;
        }
        if d > 0 {
            steps.push(if down { Step::In } else { Step::Out });
        }
        x = previous_x;
        y = previous_y;
    }
    steps.reverse();
    Some(steps)
}

/// The steps as pairs of ranges, both counted from the start of the whole
/// sequences, which begin `start` items before the steps do.
fn grouped(path: &[Step], start: usize) -> Vec<(Range<usize>, Range<usize>)> {
    let mut changes: Vec<(Range<usize>, Range<usize>)> = Vec::new();
    let mut open: Option<(Range<usize>, Range<usize>)> = None;
    let (mut x, mut y) = (start, start);
    for step in path {
        match step {
            Step::Same => {
                changes.extend(open.take());
                x += 1;
                y += 1;
            }
            Step::Out => {
                open.get_or_insert((x..x, y..y)).0.end = x + 1;
                x += 1;
            }
            Step::In => {
                open.get_or_insert((x..x, y..y)).1.end = y + 1;
                y += 1;
            }
        }
    }
    changes.extend(open);
    changes
}

fn signed(value: usize) -> Option<isize> {
    isize::try_from(value).ok()
}

fn index(value: isize) -> Option<usize> {
    usize::try_from(value).ok()
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    reason = "a failed expectation in a test is a failed test"
)]
mod tests {
    use super::*;

    const ENOUGH: usize = 1_000_000;

    fn of(first: &str, second: &str) -> Option<Vec<(Range<usize>, Range<usize>)>> {
        let (a, b): (Vec<char>, Vec<char>) = (first.chars().collect(), second.chars().collect());
        changes(&a, &b, 100, ENOUGH)
    }

    #[test]
    fn the_same_sequences_have_no_changes() {
        assert_eq!(of("", ""), Some(vec![]));
        assert_eq!(of("abc", "abc"), Some(vec![]));
    }

    #[test]
    fn a_change_is_what_is_taken_out_and_what_is_put_in() {
        assert_eq!(of("abc", "axc"), Some(vec![(1..2, 1..2)]));
        assert_eq!(of("abc", "ac"), Some(vec![(1..2, 1..1)]));
        assert_eq!(of("ac", "abc"), Some(vec![(1..1, 1..2)]));
        assert_eq!(of("", "ab"), Some(vec![(0..0, 0..2)]));
        assert_eq!(of("ab", ""), Some(vec![(0..2, 0..0)]));
        assert_eq!(of("xay", "zaw"), Some(vec![(0..1, 0..1), (2..3, 2..3)]));
    }

    #[test]
    fn too_many_edits_or_too_many_steps_is_no_answer() {
        let (a, b): (Vec<char>, Vec<char>) =
            ("abcdef".chars().collect(), "uvwxyz".chars().collect());
        assert!(
            changes(&a, &b, 11, ENOUGH).is_none(),
            "twelve edits, eleven allowed"
        );
        assert!(changes(&a, &b, 12, ENOUGH).is_some());
        assert!(
            changes(&a, &b, 12, 3).is_none(),
            "three steps are not enough"
        );
    }

    /// The fewest items taken out and put in, by the textbook table of the
    /// longest common subsequence - slow and obviously right.
    fn fewest_edits(a: &[u8], b: &[u8]) -> usize {
        let mut table = vec![vec![0usize; b.len() + 1]; a.len() + 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                table[i + 1][j + 1] = if x == y {
                    table[i][j] + 1
                } else {
                    table[i][j + 1].max(table[i + 1][j])
                };
            }
        }
        a.len() + b.len() - 2 * table[a.len()][b.len()]
    }

    /// The second sequence made from the first by its changes.
    fn applied(a: &[u8], b: &[u8], changes: &[(Range<usize>, Range<usize>)]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut at = 0;
        for (taken, put) in changes {
            out.extend_from_slice(&a[at..taken.start]);
            out.extend_from_slice(&b[put.clone()]);
            at = taken.end;
        }
        out.extend_from_slice(&a[at..]);
        out
    }

    #[test]
    fn every_answer_turns_the_first_into_the_second_in_the_fewest_edits() {
        // Thousands of pairs over a three-letter alphabet, where common runs
        // and ties are frequent, against the table above. A fixed generator,
        // so a failure names the same pair every time.
        let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
        let mut next = |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        for _ in 0..4000 {
            let a: Vec<u8> = (0..next(12)).map(|_| b'a' + next(3) as u8).collect();
            let b: Vec<u8> = (0..next(12)).map(|_| b'a' + next(3) as u8).collect();
            let found = changes(&a, &b, 100, ENOUGH).expect("an answer within the bounds");
            assert_eq!(applied(&a, &b, &found), b, "{a:?} to {b:?}: {found:?}");
            let edits: usize = found.iter().map(|(x, y)| x.len() + y.len()).sum();
            assert_eq!(edits, fewest_edits(&a, &b), "{a:?} to {b:?}: {found:?}");
            assert!(found.iter().all(|(x, y)| !x.is_empty() || !y.is_empty()));
        }
    }
}
