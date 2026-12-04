"""Guards of the `--variance dry` input of known_truth.py: it reads the dry run's spread and touches no literature number."""

import copy

import known_truth
import simulate


def test_the_dry_noise_set_holds_the_upper_limits_and_leaves_the_literature_set_alone():
    before = copy.deepcopy(simulate.NOISE["lighton"])
    upper, info = known_truth.dry_noise()
    point, _ = known_truth.dry_noise(point=True)
    assert simulate.NOISE["lighton"] == before  # no recorded known-truth number can move
    for family, d in info["families"].items():
        assert upper["sigma_run"][family] == d["sigma_run_upper"] > d["sigma_run"] > 0
        assert upper["tau"][family] == d["tau_upper"] >= d["tau"] == point["tau"][family]
        assert point["sigma_run"][family] == d["sigma_run"]
    assert upper["tau"]["roles"] == before["tau"]["roles"] and upper["sigma_run"]["roles"] == before["sigma_run"]["roles"]
    assert info["questions"] == 3 and info["runs"] == 24


def test_the_dry_noise_set_drives_the_simulator():
    noise, _ = known_truth.dry_noise()
    simulate.NOISE["dry"] = noise
    try:
        df = simulate.simulate("h0", 24, seed=1, noise="dry")
    finally:
        del simulate.NOISE["dry"]
    assert len(df) == 720 and df["answer_correct"].isin([0, 1]).all()
