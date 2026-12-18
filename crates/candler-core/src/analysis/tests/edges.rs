//! Guards for the edges of the statistics steps, across the modules that share them.

use candler_core::analysis::ALPHA;
use candler_core::analysis::error::StatsError;
use candler_core::analysis::holm::{holm, rejected};
use candler_core::analysis::newcombe::newcombe_difference;
use candler_core::analysis::wilson::{Counts, wilson};

use crate::test_support::vectors::close;

fn counts_of(k: u64, n: u64) -> Counts {
    Counts::new(k, n).unwrap_or_else(|e| panic!("counts {k}/{n}: {e}"))
}

/// Guards: the edges. `k = 0`, `k = n` and `n = 1` give limits inside [0, 1] with the touched
/// limit at its bound; `n = 0` is a count that every method refuses; `k` above `n`, a count
/// above 2^53, and a `NaN`, infinite or out-of-range p-value are refused with their own errors;
/// an empty list adjusts to an empty list; `rejected` is strict (an adjusted value equal to
/// alpha does not reject).
/// Oracle: hand values from the definitions (Wilson's `k = 0` lower limit is 0; at n = 1 the
/// upper limit for k = 0 is z²/(1 + z²) = 0.7934507, and the lower limit for k = 1 is its
/// complement 0.2065493).
/// Bite: limits not clamped; `rejected` written with `<=`.
#[test]
fn t1_edges_hold() {
    // k = 0 and k = n.
    let low = wilson(counts_of(0, 5)).expect("0/5");
    assert!(low.lo() >= 0.0 && low.lo() < 1e-12, "lo = {:?}", low.lo());
    let high = wilson(counts_of(5, 5)).expect("5/5");
    assert!(
        high.hi() <= 1.0 && high.hi() > 1.0 - 1e-12,
        "hi = {:?}",
        high.hi()
    );
    // Rounding must not push a limit outside [0, 1] for any n up to 200.
    for n in 1..=200_u64 {
        for k in [0, n] {
            let interval = wilson(counts_of(k, n)).expect("an interval");
            assert!(
                (0.0..=1.0).contains(&interval.lo()) && (0.0..=1.0).contains(&interval.hi()),
                "{k}/{n}: [{:?}, {:?}]",
                interval.lo(),
                interval.hi()
            );
        }
    }
    // n = 1.
    let none = wilson(counts_of(0, 1)).expect("0/1");
    close("0/1 hi", none.hi(), 0.793_450_7, 1e-6);
    let one = wilson(counts_of(1, 1)).expect("1/1");
    close("1/1 lo", one.lo(), 0.206_549_3, 1e-6);
    // Newcombe's limits stay in [-1, 1].
    let extreme = newcombe_difference(counts_of(5, 5), counts_of(0, 5)).expect("5/5 minus 0/5");
    assert!(extreme.hi() <= 1.0 && extreme.lo() >= -1.0);
    close("5/5 minus 0/5 diff", extreme.diff(), 1.0, 1e-15);

    // n = 0 is a count; each method refuses it.
    let empty = counts_of(0, 0);
    assert_eq!(empty.n(), 0);
    assert_eq!(wilson(empty), Err(StatsError::NoRuns));
    assert_eq!(
        newcombe_difference(counts_of(1, 2), empty),
        Err(StatsError::NoRuns)
    );

    // Refused counts.
    assert_eq!(
        Counts::new(3, 2),
        Err(StatsError::CountAboveRuns { k: 3, n: 2 })
    );
    let limit = 1_u64 << 53;
    assert!(Counts::new(limit, limit).is_ok());
    assert_eq!(
        Counts::new(0, limit + 1),
        Err(StatsError::CountTooLarge { n: limit + 1 })
    );

    // Refused p-values, with the index of the first.
    for (list, index) in [
        (vec![0.5, f64::NAN], 1),
        (vec![-0.1], 0),
        (vec![0.2, 0.3, 1.000_000_1], 2),
        (vec![f64::INFINITY], 0),
        (vec![f64::NEG_INFINITY, 0.5], 0),
    ] {
        assert_eq!(
            holm(&list),
            Err(StatsError::NotAProbability { index }),
            "{list:?}"
        );
    }
    assert_eq!(holm(&[]), Ok(Vec::new()));

    // `rejected` is strict.
    assert_eq!(
        rejected(&[ALPHA, 0.049_999_9, 0.0, 1.0]),
        vec![false, true, true, false]
    );
}
