"""Guards of alignment and counting, on the real pool with outputs built from the files themselves."""

import time
from pathlib import Path

from build_pool import split_lines
from conftest import POOL, make_call, numbered, stub_ask
from colgrep_study import align, outcomes
from colgrep_study.trace_calls import calls

FIX = Path(__file__).parent / "fixtures" / "md_run"


def analyse(call_list, index, ask=stub_ask):
    notes = outcomes.label_notes(call_list, ask=ask)
    return outcomes.analyse(call_list, {n["call"]: n for n in notes}, index)


def bash(command, output, seq=1):
    return make_call("Bash", {"command": command}, output, seq=seq)


def test_a_cat_n_output_is_matched_after_its_prefixes_are_stripped(index, md_short):
    path, lines = md_short
    (shown,) = align.align_output(numbered(lines), index, [path])
    assert shown.path == path and len(shown.lines) == len(lines)
    assert align.extent(align.coverage(shown, index)) == "whole"


def test_extent_is_whole_from_95_percent_of_the_non_blank_lines(index, md_long):
    path, lines = md_long
    assert align.extent(0.94) == "partial" and align.extent(0.95) == "whole"
    nonblank = index.files[path]["nonblank"]
    ends, count = [], 0  # prefixes that end on a unique non-blank line, with their non-blank count
    for k, line in enumerate(lines, 1):
        count += bool(line.strip())
        if line.strip() and index.unique_line(path, k - 1):
            ends.append((k, count))
    k_lo = max(k for k, c in ends if c / nonblank < 0.95)
    k_hi = min(k for k, c in ends if c / nonblank >= 0.95)
    for k, expected in ((k_lo, {"bash.md.partial": 1}), (k_hi, {"bash.md.whole": 1})):
        a = analyse([bash(f"cat {path}", "\n".join(lines[:k]))], index)
        assert a.event_counts == expected, (k, nonblank)
    (shown,) = align.align_output("\n".join(lines[:k_lo]), index, [path])
    assert 0.9 < align.coverage(shown, index) < 0.95  # non-blank lines shown over the manifest's `nonblank`


def test_a_repeated_non_blank_line_next_to_an_anchor_is_not_claimed(index):
    for path in sorted(p for p, f in index.files.items() if f["kind"] == "md"):
        hashes = index.hashes(path)
        counts = {h: hashes.count(h) for h in set(hashes)}
        lines = split_lines((POOL / "files" / path).read_text())
        for i in range(len(lines) - 1):
            repeated = lines[i + 1].strip() and counts[align.line_hash(lines[i + 1])] > 1
            if repeated and index.unique_line(path, i) and len(lines[i].rstrip()) >= 20 and index.anchors({align.line_hash(lines[i])}):
                (shown,) = align.align_output(lines[i] + "\n" + lines[i + 1], index, [], min_anchors=1)
                assert shown.lines == {i + 1}  # the repeated line after the anchor is not claimed
                return
    raise LookupError("no repeated line next to an anchor in the pool")


def test_two_search_pipelines_are_both_counted_and_a_mixed_call_attributes_nothing_to_search(index, md_long, md_short):
    (pa, la), (pb, lb) = md_long, md_short
    few_a, few_b = _distinct_lines(index, la, 3), _distinct_lines(index, lb, 3)
    two = analyse([bash(f"grep x {pa}; grep y {pb}", "\n".join(few_a + few_b))], index)
    assert two.search_calls == {"bash.grep": 2} and two.shown_chars["search.md"] > 0 and not two.events
    mixed = analyse([bash(f"grep x {pa}; cat {pb}", "\n".join(few_a + lb))], index)
    assert mixed.search_calls == {"bash.grep": 1} and [e["path"] for e in mixed.events] == [pb]
    assert not [k for k in mixed.shown_chars if k.startswith("search.")]  # a mixed call's output cannot be split


def test_a_read_is_the_lines_claude_code_returned_not_an_alignment():
    c = list(calls(FIX / "trace.jsonl", FIX / "stdout.jsonl.gz"))[1]
    assert (c.file["startLine"], c.file["numLines"]) == (900, 200)
    from conftest import POOL
    if not (POOL / "lines.sqlite").exists():
        return
    index = align.LineIndex(POOL / "lines.sqlite", POOL / "manifest.json")
    shown = align.read_tool_shown(dict(c.inputs), dict(c.file), index)
    assert shown.lines == set(range(900, 1100))  # Read offset=900 limit=200: exactly 200 contiguous lines
    a = analyse([c], index)
    assert a.events[0]["lines"] == 200 and a.event_counts == {"read_tool.md.partial": 1}


def test_a_read_past_the_end_shows_nothing(index, md_short):
    path, lines = md_short
    c = make_call("Read", {"file_path": f"/srv/corpus/{path}", "offset": 999}, "<system-reminder>Warning: shorter than the offset</system-reminder>",
                  file={"numLines": 0, "startLine": 999, "totalLines": len(lines)})
    assert not analyse([c], index).events


def test_a_head_of_a_file_is_partial_though_cat_names_the_whole_file(index, md_long):
    path, lines = md_long
    a = analyse([bash(f"cat {path} | head -n 20", "\n".join(lines[:20]))], index)
    assert a.event_counts == {"bash.md.partial": 1} and a.events[0]["asked"] == "1-20"


def test_sed_by_number_reads_and_sed_by_pattern_searches(index, md_long):
    path, lines = md_long
    a = analyse([bash(f"sed -n '10,40p' {path}", "\n".join(lines[9:40]))], index)
    assert a.event_counts == {"bash.md.partial": 1} and a.events[0]["lines"] == 31
    a = analyse([bash(f"sed -n '/a/p' {path}", "\n".join(lines[9:40]))], index)
    assert not a.events and a.search_calls == {"bash.sed": 1}


def test_a_pattern_filter_is_a_search_and_its_files_are_no_read_events(index, md_long):
    path, lines = md_long
    out = "\n".join(lines[:40])
    for command in (f"cat {path} | grep x | head", f"head -50 {path} | grep foo", f"awk '/re/' {path}"):
        a = analyse([bash(command, out)], index)
        assert not a.events and sum(a.search_calls.values()) == 1, command


def test_in_a_list_each_file_belongs_to_the_pipeline_that_names_it(index, md_long, md_short):
    (p1, l1), (p2, l2) = md_long, md_short
    a = analyse([bash(f"grep foo {p1}; cat {p2}", "\n".join(l1[:30] + l2))], index)
    assert [e["path"] for e in a.events] == [p2] and a.event_counts == {"bash.md.whole": 1}
    # the output cannot be split and names no file of the read pipeline: the search pipeline's file is no read event
    a = analyse([bash(f"cat {p2} && grep foo {p1}", "\n".join(l1[:30]))], index)
    assert not a.events


def test_wc_output_shows_no_lines_so_it_is_no_read(index, md_long):
    path, lines = md_long
    assert not analyse([bash(f"wc -l {path}", f"{len(lines)} {path}")], index).events
    assert not analyse([bash(f"cat {path} | wc -l", f"{len(lines)}")], index).events


def test_a_re_read_of_the_same_file_counts_again(index, md_short):
    path, lines = md_short
    c = [make_call("Read", {"file_path": f"/srv/corpus/{path}"}, numbered(lines), seq=n, file={"numLines": len(lines), "startLine": 1, "totalLines": len(lines) + 1}) for n in (1, 2)]
    a = analyse(c, index)
    assert a.event_counts == {"read_tool.md.whole": 2} and len(a.events) == 2


def test_a_glob_read_names_several_files_and_each_is_an_event(index, md_short, code_file):
    (p1, l1), (p2, l2) = md_short, code_file
    a = analyse([bash(f"cat {p1} {p2}", "\n".join(l1 + l2))], index)
    assert a.event_counts == {"bash.md.whole": 1, "bash.code.whole": 1}


def _distinct_lines(index, lines, n):
    found = index.anchors({align.line_hash(x) for x in lines if len(x.rstrip()) >= 20})
    return [x for x in lines if align.line_hash(x) in found and len(x.rstrip()) >= 20][:n]


def test_without_an_operand_a_read_needs_three_distinctive_lines(index, md_short):
    path, lines = md_short
    few = _distinct_lines(index, lines, 3)
    assert len(few) == 3
    cmd = "find . -name '*.md' | xargs cat"
    assert not analyse([bash(cmd, "\n".join(few[:2]))], index).events  # two lines of at least 20 characters, unique in the pool: refused
    assert analyse([bash(cmd, "\n".join(few))], index).event_counts == {"bash.md.partial": 1}


def test_a_run_is_not_extended_over_blank_or_repeated_lines(index, md_long):
    path, lines = md_long
    hashes = index.hashes(path)
    n0 = next(i for i in range(len(lines) - 1) if len(lines[i].rstrip()) >= 20 and index.anchors({hashes[i]}) and lines[i + 1].strip() == "")
    (shown,) = align.align_output(lines[n0] + "\n" + lines[n0 + 1], index, [path])
    assert shown.lines == {n0 + 1}  # the blank line after the anchor is not claimed


def test_grep_output_with_line_numbers_is_aligned_and_counts_as_search(index, md_long):
    path, lines = md_long
    picked = [i for i, ln in enumerate(lines) if len(ln) > 30][:3]
    out = "\n".join(f"{path}:{i + 1}:{lines[i]}" for i in picked)
    shown = align.align_output(out, index, [], min_anchors=1)
    assert [s.path for s in shown] == [path] and shown[0].lines >= {i + 1 for i in picked}
    a = analyse([bash(f"grep -rn foo {path}", out)], index)
    assert a.search_calls == {"bash.grep": 1} and a.shown_chars["search.md"] > 0 and not a.events


def test_a_classified_residue_is_counted_from_its_output_and_is_never_bash_dot(index, md_plain):
    path, lines = md_plain
    a = analyse([bash("python3 -c \"print(open('x').read())\"", "\n".join(lines))], index)
    assert a.event_counts == {"bash.md.whole": 1} and a.events[0]["stage"] == "unknown"
    a = analyse([bash("python3 -c 1", "x")], index, ask=lambda c, o: ("search", "m"))
    assert a.search_calls == {"bash.unknown": 1}


def test_alignment_stays_inside_the_budget_on_the_largest_file(index):
    path = max(index.files, key=lambda p: index.files[p]["lines"])
    lines = split_lines((align.KIT / "pool" / "files" / path).read_text())
    out = numbered(lines)
    align.align_output(out, index, [path])  # warm the per-file hash list
    start = time.perf_counter()
    for _ in range(5):
        align.align_output(out, index, [path])
    per_call_ms = (time.perf_counter() - start) / 5 * 1000
    assert per_call_ms < 50, f"{per_call_ms:.1f} ms per call for {len(lines)} lines"


def cat_a(text: str) -> str:
    """`cat -A` as GNU cat prints it, written from the manual (the reference the decoder is held to)."""
    out = []
    for line in text.split("\n"):
        enc = []
        for b in line.encode("utf-8"):
            high, b = b >= 128, b & 0x7F
            if b == 9:
                enc.append("M-^I" if high else "^I")
            elif b == 127:
                enc.append("M-^?" if high else "^?")
            elif b < 32:
                enc.append(("M-" if high else "") + "^" + chr(b + 64))
            else:
                enc.append(("M-" if high else "") + chr(b))
        out.append("".join(enc) + "$")
    return "\n".join(out)


def test_cat_display_notation_is_decoded_exactly():
    # exact except for text that itself spells the notation (`^` and a capital, `M-` and a character), which cat -v leaves unescaped too
    text = "tab\there \u00a0nbsp caf\u00e9 \x01ctl \x7fdel ^caret $ end"
    assert align.decode_notation(cat_a(text).split("\n"), "ETv") == [text]
    assert align.decode_notation(["a$", "b"], "E") == ["a", "b"]  # only a trailing $ and only with E
    assert align.decode_notation(["a$"], "v") == ["a$"] and align.decode_notation(["a^Ib"], "T") == ["a\tb"]


def test_a_cat_a_read_aligns_and_counts_like_the_plain_read(index, md_long):
    path, lines = md_long
    window = lines[100:140]
    plain = analyse([bash(f"sed -n '101,140p' {path}", "\n".join(window))], index)
    shown = analyse([bash(f"sed -n '101,140p' {path} | cat -A | head -60", cat_a("\n".join(window)))], index)
    assert shown.event_counts == plain.event_counts == {"bash.md.partial": 1}
    assert shown.events[0]["coverage"] == plain.events[0]["coverage"]


def test_a_cat_a_text_with_nbsp_only_aligns_when_decoded(index):
    for path in sorted(p for p, f in index.files.items() if f["kind"] == "md"):
        lines = split_lines((POOL / "files" / path).read_text())
        window = lines[:60]
        if any("\u00a0" in ln for ln in window) and sum(1 for ln in window if ln.strip()) > 20:
            call = bash(f"cat -A {path} | head -60", cat_a("\n".join(window)))
            assert analyse([call], index).event_counts == {"bash.md.partial": 1}
            raw_only = align.align_output(cat_a("\n".join(window)), index, [path])
            assert not raw_only or len(raw_only[0].lines) < 5  # undecoded, almost nothing matches
            return
    raise LookupError("no md file with a non-breaking space in its first lines")


def test_a_read_behind_a_stderr_redirect_is_the_same_partial_read_event(index, md_long):
    path, lines = md_long
    a = analyse([bash(f"cat {path} 2>/dev/null | head -40", "\n".join(lines[:40]))], index)
    assert a.event_counts == {"bash.md.partial": 1} and a.events[0]["asked"] == "1-40"
    assert analyse([bash(f"cat {path} | head -40", "\n".join(lines[:40]))], index).events[0]["coverage"] == a.events[0]["coverage"]


def test_a_formatter_that_adds_a_space_after_the_line_number_is_aligned(index, md_long):
    path, lines = md_long
    out = "\n".join(f"{n}: {ln}" for n, ln in enumerate(lines[300:312], 301))  # printf "%d: %s\n"
    (shown,) = align.align_output(out, index, [path])
    assert shown.lines == set(range(301, 313)) or {n for n in range(301, 313) if lines[n - 1].strip()} <= shown.lines


def test_indented_lines_still_align_after_grep_n_and_cat_n(index, code_file):
    for path in sorted(p for p, f in index.files.items() if f["kind"] == "code"):
        lines = split_lines((POOL / "files" / path).read_text())
        k = next((i for i in range(len(lines) - 12) if sum(ln.startswith("    ") for ln in lines[i:i + 12]) >= 8 and sum(bool(ln.strip()) for ln in lines[i:i + 12]) >= 10
                  and any(ln.startswith(" ") and ln.strip() and index.unique_line(path, i + j) for j, ln in enumerate(lines[i:i + 12]))), None)
        if k is not None:
            break
    else:
        raise LookupError("no indented code window in the pool")
    window = lines[k:k + 12]
    indented_unique = {k + 1 + j for j, ln in enumerate(window) if ln.startswith(" ") and ln.strip() and index.unique_line(path, k + j)}
    assert indented_unique, "the window needs indented lines that are unique in the file"
    for out in ("\n".join(f"{k + 1 + j}:{ln}" for j, ln in enumerate(window)), numbered(window, k + 1)):  # grep -n, cat -n
        (shown,) = align.align_output(out, index, [path])
        assert indented_unique <= shown.lines
    spaced = "\n".join(f"{k + 1 + j}: {ln}" for j, ln in enumerate(window))  # a formatter space on top of the indentation
    (shown,) = align.align_output(spaced, index, [path])
    assert indented_unique <= shown.lines


def test_a_read_after_cd_and_behind_a_stderr_redirect_is_still_a_read_event(index, md_long):
    path, lines = md_long
    a = analyse([bash(f"cd /srv/corpus && cat {path} 2>/dev/null | head -40", "\n".join(lines[:40]))], index)
    assert a.event_counts == {"bash.md.partial": 1}
