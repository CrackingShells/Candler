"""Guards of the role walk on commands with known truth (the analysis plan's pipeline rule)."""

import pytest

from colgrep_study import roles


def label(command: str) -> tuple[str, list[tuple[str, str]]]:
    lab = roles.label_call("Bash", {"command": command})
    return lab.role, [(p.role, p.stage) for p in lab.parts]


@pytest.mark.parametrize(
    "command,expected",
    [
        ("cat f.md | grep x | head", [("search", "grep")]),
        ("head -50 f.md | grep foo", [("search", "grep")]),
        ("sed -n '/re/p' f.md", [("search", "sed")]),
        ("awk '/re/' f.md", [("search", "awk")]),
        ("sed -n '10,40p' f.md", [("read", "sed")]),
        ("cat f.md | head -40", [("read", "cat")]),
        ("sort f.md", [("read", "sort")]),
        ("cat a.md | head -5 | tail -2", [("read", "cat")]),
        ("cat a.md | sort | uniq -c | wc -l", [("read", "cat")]),
        ("cat a.md | cat -n | less", [("read", "cat")]),
        ("grep -rn foo /srv/corpus | head", [("search", "grep")]),
        ("ls report | grep foo", [("search", "grep")]),
        ("cat a.md | sed s/a/b/", [("read", "cat")]),
    ],
)
def test_the_producer_of_a_pipeline_and_its_role(command, expected):
    assert label(command)[1] == expected


def test_each_pipeline_of_a_list_is_labelled_separately():
    role, parts = label("cd /srv/corpus && cat a.md | head -3; grep foo b.md || ls report")
    assert parts == [("other", "cd"), ("read", "cat"), ("search", "grep"), ("list", "ls")]
    assert role == "read"  # what roles.labels counts; the parts carry the rest


def test_a_wrapper_is_unwrapped_to_its_command():
    assert label("find . -name '*.md' | xargs cat")[1] == [("read", "cat")]
    assert label("find . -name '*.md' | xargs grep -l foo")[1] == [("search", "grep")]
    assert label("find . -name '*.md' | xargs -I{} head -3 {}")[1] == [("read", "head")]
    assert label(r"find . -name '*.md' -exec grep -l foo {} \;")[1] == [("search", "grep")]
    assert label("timeout 5 cat a.md")[1] == [("read", "cat")]


def test_a_redirect_to_a_file_is_a_write_and_a_dup_is_not():
    assert label("cat a.md > b.md")[1] == [("write", "cat")]
    assert label("cat <<EOF > f.txt\nhi\nEOF")[1] == [("write", "cat")]
    assert label("cat a.md 2>&1")[1] == [("read", "cat")]
    assert label("cat a.md > /dev/null")[1] == [("read", "cat")]  # the bit bucket changes nothing about what a stage is
    assert label("sed -i s/a/b/ f.md")[1] == [("write", "sed")]


def test_a_glob_loop_reads_through_its_body():
    assert label("for f in /srv/corpus/*.md; do cat $f; done")[1] == [("read", "cat")]


def test_wc_is_not_a_read_but_a_producer_before_it_is():
    assert label("wc -l f.md")[0] == "other"
    assert label("cat f.md | wc -l")[0] == "read"  # the producer reads; the count shows no lines (align)


def test_python_c_is_the_residue_and_a_table_command_is_not():
    lab = roles.label_call("Bash", {"command": "python3 -c \"print(open('a.md').read())\""})
    assert (lab.src, lab.parts) == ("residue", ())
    assert roles.label_call("Bash", {"command": "cat a.md"}).src == "table"
    assert roles.label_call("Bash", {"command": "cat a.md && python3 x.py"}).src == "table"


def test_colgrep_is_counted_by_its_subcommand():
    assert label("colgrep 'where is x' /srv/corpus")[1] == [("search", "colgrep.query")]
    assert label("colgrep init")[1] == [("search", "colgrep.init")]
    assert label("colgrep -e foo 'bar' | head")[1] == [("search", "colgrep.query")]


@pytest.mark.parametrize("tool,role", [("Read", "read"), ("Grep", "search"), ("Glob", "list"), ("Write", "write"), ("TodoWrite", "other")])
def test_builtin_tools_have_their_roles(tool, role):
    assert roles.label_call(tool, {}).role == role


@pytest.mark.parametrize(
    "command,expected",
    [
        ("grep -rn foo /srv/corpus 2>/dev/null | head", [("search", "grep")]),
        ("cat a.md 2>&1 | head -20", [("read", "cat")]),
        ("find /srv/corpus -name '*.md' 2>err.txt | head", [("list", "find")]),
        ("ls /srv/corpus 2>/dev/null | head", [("list", "ls")]),
        ("grep foo a.md >/dev/null 2>&1", [("search", "grep")]),
        ("cat a.md 2>/dev/null | head -3 | tail -1", [("read", "cat")]),
        ("cat < a.md | head", [("read", "cat")]),
        ('cd /srv/corpus && grep -rn "foo" report/ 2>/dev/null | head -5', [("other", "cd"), ("search", "grep")]),
        ("cd /srv/corpus && cat a.md 2>/dev/null | head", [("other", "cd"), ("read", "cat")]),
        ("cd /srv && mkdir -p o && ls x 2>&1 | head", [("other", "cd"), ("write", "mkdir"), ("list", "ls")]),
    ],
)
def test_a_redirect_of_stderr_or_the_bit_bucket_never_hides_a_stage_from_the_table(command, expected):
    lab = roles.label_call("Bash", {"command": command})
    assert lab.src == "table" and [(p.role, p.stage) for p in lab.parts] == expected


def test_a_stdout_redirect_to_a_real_file_stays_a_write_inside_a_pipeline_too():
    assert label("cat a.md > b.md 2>/dev/null")[1] == [("write", "cat")]
    assert label("grep foo a.md > hits.txt | head")[1][-1] == ("write", "grep")


@pytest.mark.parametrize("command", ["sed -n '1,5p' f.md | cat -A | head -25", "cat -A f.md", "cat -vET f.md | head", "cat -e f.md", "cat -t f.md"])
def test_the_cat_display_family_is_a_limiter_or_a_reader_and_carries_its_flags(command):
    lab = roles.label_call("Bash", {"command": command})
    assert lab.role == "read" and [p.stage for p in lab.parts] == [command.split()[0] if command.startswith("cat") else "sed"]
    assert lab.parts[0].notation  # the decoder is told what the text went through


def test_the_cat_flags_are_read_per_flag_not_as_a_set_of_commands():
    assert roles.cat_notation(["cat", "-A", "f"]) == "ETv"
    assert roles.cat_notation(["cat", "-e", "f"]) == "Ev" and roles.cat_notation(["cat", "-t"]) == "Tv"
    assert roles.cat_notation(["cat", "-vE"]) == "Ev" and roles.cat_notation(["cat", "--show-tabs"]) == "T"
    assert roles.cat_notation(["cat", "-n", "f"]) == "" and roles.cat_notation(["head", "-A"]) == ""
