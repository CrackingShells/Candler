//! Guards of the slot pools' sizes and places.

use super::default_evaluator_slots;

/// Guards: E2 (the default pool size) -- an evaluator is short and CPU-bound, so the default pool
/// is half the CPUs rounded down and never fewer than one. Oracle: the table written by hand,
/// 0, 1, 2, 3, 4 and 16 CPUs giving 1, 1, 1, 1, 2 and 8.
/// Bite: use the CPU count whole (16 gives 16).
#[test]
fn e2_default_evaluator_slots_follow_the_cpu_count() {
    for (cpus, slots) in [(0, 1), (1, 1), (2, 1), (3, 1), (4, 2), (16, 8)] {
        assert_eq!(default_evaluator_slots(cpus), slots, "{cpus} CPUs");
    }
}

mod guard_job_store;
