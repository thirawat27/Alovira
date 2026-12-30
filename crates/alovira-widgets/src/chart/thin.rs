//! Leaves out what a line has no room for.

/// Points of a line, at most two for each bucket. Of many values in one the lowest and the
/// highest are kept, so no peak gets lost.
pub(crate) fn thinned(
    values: &[f32],
    x: impl Fn(usize) -> f32,
    bucket: usize,
) -> Vec<Vec<(f32, f32)>> {
    let mut runs = vec![Vec::new()];
    for (n, part) in values.chunks(bucket).enumerate() {
        let start = n * bucket;
        let finite = || part.iter().enumerate().filter(|(_, v)| v.is_finite());
        let low = finite().min_by(|a, b| a.1.total_cmp(b.1));
        let high = finite().max_by(|a, b| a.1.total_cmp(b.1));
        let Some(((a, low), (b, high))) = low.zip(high) else {
            runs.push(Vec::new());
            continue;
        };
        let mut both = [(a, *low), (b, *high)];
        both.sort_by_key(|p| p.0);
        let run = runs.last_mut().expect("there is always one");
        run.push((x(start + both[0].0), both[0].1));
        if a != b {
            run.push((x(start + both[1].0), both[1].1));
        }
    }
    runs.retain(|r| !r.is_empty());
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peaks_survive_and_gaps_stay() {
        let mut many = vec![0.0; 100_000];
        many[54_321] = 9.0;
        let runs = thinned(&many, |i| i as f32, 500);
        assert_eq!(runs.len(), 1);
        assert!(runs[0].len() <= 400 && runs[0].contains(&(54_321.0, 9.0)));
        assert!(runs[0].windows(2).all(|p| p[0].0 < p[1].0));
        let runs = thinned(&[1.0, f32::NAN, 2.0, 3.0, f32::INFINITY], |i| i as f32, 1);
        assert_eq!(runs, [vec![(0.0, 1.0)], vec![(2.0, 2.0), (3.0, 3.0)]]);
    }
}
