//! Amplitude windows that walk around a ring of still drivers.
//!
//! Each driver uses a Blackman fade across a window that spans `overlap_drivers`
//! of the `n` ring slots. For the eight-driver array that span is four slots
//! (half the ring), so up to four drivers sound at once. Gains are never negative.

/// Default overlap: four drivers of an eight-driver ring (half the ring).
pub const DEFAULT_OVERLAP_DRIVERS: usize = 4;

/// Blackman window on `[0, 1]`. Zero at both ends, one in the middle.
pub fn blackman(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    let two_pi = 2.0 * std::f64::consts::PI;
    0.42 - 0.5 * (two_pi * x).cos() + 0.08 * (2.0 * two_pi * x).cos()
}

/// Gain for `speaker` at turn phase `phase` in turns (`0` is the start of a turn).
///
/// Speaker `0` is centred at phase 0, speaker `1` at `1/n`, and so on. The
/// window spans `overlap_drivers` slots. Outside that window the gain is 0.
pub fn ring_gain(phase: f64, speaker: usize, n: usize, overlap_drivers: usize) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let overlap = overlap_drivers.clamp(1, n);
    let n_f = n as f64;
    let half = (overlap as f64 / n_f) / 2.0;
    if half <= 0.0 {
        return 0.0;
    }
    let center = speaker as f64 / n_f;
    let mut delta = (phase - center).rem_euclid(1.0);
    if delta > 0.5 {
        delta -= 1.0;
    }
    if delta.abs() >= half {
        return 0.0;
    }
    let x = (delta + half) / (2.0 * half);
    blackman(x).max(0.0)
}

/// Gains for every speaker at one phase.
pub fn ring_gains(phase: f64, n: usize, overlap_drivers: usize) -> Vec<f64> {
    (0..n)
        .map(|speaker| ring_gain(phase, speaker, n, overlap_drivers))
        .collect()
}

/// How many drivers have a gain above `floor` at this phase.
pub fn sounding_count(phase: f64, n: usize, overlap_drivers: usize, floor: f64) -> usize {
    ring_gains(phase, n, overlap_drivers)
        .into_iter()
        .filter(|gain| *gain > floor)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_walk_in_order_and_stay_non_negative() {
        let n = 8;
        let overlap = 4;
        for step in 0..n {
            let phase = step as f64 / n as f64;
            let gains = ring_gains(phase, n, overlap);
            assert!(gains.iter().all(|gain| *gain >= 0.0), "{gains:?}");
            let peak = gains
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
                .unwrap()
                .0;
            assert_eq!(peak, step, "phase {phase}: {gains:?}");
        }
    }

    #[test]
    fn overlap_is_four_of_eight_and_a_full_turn_returns() {
        let n = 8;
        let overlap = 4;
        // Half the ring: at a driver centre, neighbours inside two slots still sound.
        let at_zero = ring_gains(0.0, n, overlap);
        assert!(at_zero[0] > 0.99, "{at_zero:?}");
        assert!(at_zero[1] > 0.0 && at_zero[7] > 0.0, "{at_zero:?}");
        assert_eq!(at_zero[2], 0.0);
        assert_eq!(at_zero[6], 0.0);
        // Between two drivers, four windows overlap.
        assert_eq!(sounding_count(0.5 / n as f64, n, overlap, 1e-9), 4);
        let start = ring_gains(0.0, n, overlap);
        let after = ring_gains(1.0, n, overlap);
        for (a, b) in start.iter().zip(after.iter()) {
            assert!((a - b).abs() < 1e-12, "{start:?} vs {after:?}");
        }
    }
}
