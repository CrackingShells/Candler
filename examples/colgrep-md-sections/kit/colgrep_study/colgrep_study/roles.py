"""The role of a tool call: which stage of a shell command produced the text it printed.

`ROLE_TABLE` maps a command name to a role. `parts` parses a command with tree-sitter-bash and
returns one part per pipeline (a list joined by `;`, `&&` or `||` has several): the producing stage of
each pipeline and its role. A pipeline is walked back from its last stage past the pure limiters
(`head`, `tail`, `nl`, `cut`, `sort`, `uniq`, `less`, `more`, `wc`, a `cat` with no file operand, a
`sed` or `awk` with no pattern), so a pipe counts once, by its producer. A stage that filters by pattern
(`grep`, `rg`, `awk '/re/'`, `sed -n '/re/p'`) is a producer with role search, alone or downstream. A
stage the table does not know is the residue: `labels` asks the classifier about the whole call.
"""

from __future__ import annotations

import os
import re
from dataclasses import dataclass

import tree_sitter_bash
from tree_sitter import Language, Node, Parser

_PRIORITY = {"read": 4, "search": 3, "list": 2, "write": 1, "other": 0}
TOOL_ROLES = {"Read": "read", "Grep": "search", "Glob": "list", "Write": "write", "Edit": "write", "NotebookEdit": "write"}
COLGREP_SUBCOMMANDS = frozenset(("search", "status", "clear", "set-model", "update", "init", "settings", "help"))
ROLE_TABLE = {
    **dict.fromkeys(("cat", "head", "tail", "nl", "less", "more", "bat", "tac", "sed", "awk", "xxd", "strings", "view", "sort", "uniq", "cut"), "read"),
    **dict.fromkeys(("grep", "egrep", "fgrep", "rg", "ag", "ack", "colgrep", "locate"), "search"),
    **dict.fromkeys(("ls", "find", "tree", "fd", "du", "stat", "file", "realpath"), "list"),
    **dict.fromkeys(("tee", "touch", "mkdir", "cp", "mv", "rm", "ln", "chmod", "install", "truncate"), "write"),
    **dict.fromkeys(
        ("cd", "pwd", "echo", "printf", "true", "false", "test", "[", "export", "set", "unset", "which", "type", "date", "sleep", "wc",
         "tr", "column", "fold", "diff", "cmp", "basename", "dirname", "env", "whoami", "id", "uname", "hostname", "read", "exit",
         "source", "alias"),
        "other",
    ),
}
# Downstream of another stage these only trim or reshape what an earlier stage printed.
PURE_LIMITERS = frozenset(("head", "tail", "nl", "cut", "sort", "uniq", "less", "more", "wc", "tr", "column", "fold", "tee"))
PATTERN_FILTERS = frozenset(("grep", "egrep", "fgrep", "rg", "ag", "ack"))
WRAPPERS = frozenset(("xargs", "time", "nice", "env", "command", "timeout", "stdbuf", "nohup", "sudo", "exec"))
_XARGS_VALUE_OPTS = frozenset(("-I", "-n", "-P", "-d", "-L", "-s", "-E", "-a"))
_NUMBER = re.compile(r"\d+(\.\d+)?[smhd]?")

_PARSER = Parser(Language(tree_sitter_bash.language()))


@dataclass(frozen=True)
class Stage:
    """One command of a pipeline, with a wrapper (`xargs`, `timeout`, `find -exec`) already unwrapped."""

    name: str
    argv: tuple[str, ...]
    role: str | None  # None: not in the table (the residue)
    limiter: bool = False  # downstream of another stage it only trims or reshapes its input
    notation: str = ""  # the `cat -A/-e/-t/-v/-E/-T` display flags the pipeline applies to the text (see `cat_notation`), as letters of `vET`


@dataclass(frozen=True)
class Part:
    """The producing stage of one pipeline of a call: its role, its label and its words (file operands among them)."""

    role: str
    stage: str
    argv: tuple[str, ...] = ()
    notation: str = ""


@dataclass(frozen=True)
class Label:
    """The labelled call. `src` is `table` or `residue` here; `outcomes.label_notes` turns a residue into `classifier` or `unparsed`."""

    role: str  # the highest-priority role among the parts: what `roles.labels` counts
    stage: str
    src: str
    parts: tuple[Part, ...] = ()


def _unquote(word: str) -> str:
    return word[1:-1] if len(word) >= 2 and word[0] == word[-1] and word[0] in "'\"" else word


def _words(node: Node, src: bytes) -> list[str]:
    out: list[str] = []
    for child in node.children:
        if child.type in ("variable_assignment", "file_redirect", "heredoc_redirect", "herestring_redirect"):
            continue
        out.append(_unquote(src[child.start_byte:child.end_byte].decode("utf-8", "replace")))
    return out


def _unwrap(argv: list[str]) -> list[str]:
    """Strip `xargs`, `timeout 5`, `env A=b` and the like; `find ... -exec cmd {} ;` becomes `cmd {}`."""
    while argv and os.path.basename(argv[0]) in WRAPPERS:
        wrapper, rest = os.path.basename(argv[0]), argv[1:]
        i = 0
        while i < len(rest):
            word = rest[i]
            if wrapper == "env" and "=" in word and not word.startswith("-"):
                i += 1
            elif wrapper == "timeout" and (_NUMBER.fullmatch(word) or word.startswith("-")):
                i += 1
            elif word.startswith("-") and wrapper in ("xargs", "nice", "env", "command", "stdbuf", "sudo", "nohup", "time"):
                i += 2 if wrapper == "xargs" and word in _XARGS_VALUE_OPTS else 1
            else:
                break
        argv = rest[i:]
    if argv and os.path.basename(argv[0]) == "find":
        for flag in ("-exec", "-execdir"):
            if flag in argv:
                tail = argv[argv.index(flag) + 1:]
                return tail[: tail.index(";")] if ";" in tail else tail
    return argv


def _program(argv: list[str]) -> str:
    """The script of a `sed` or `awk` command: its first word that is not an option."""
    for word in argv[1:]:
        if not word.startswith("-"):
            return word
    return ""


def _filters_by_pattern(name: str, argv: list[str]) -> bool:
    """`awk '/re/'` and `sed -n '/re/p'` select lines by content; a numeric address or a substitution does not."""
    program = _program(argv)
    if name == "awk":
        return program.lstrip().startswith("/") or "~" in program
    if name == "sed":
        return "/" in program and not program.lstrip().startswith("s") or bool(re.match(r"\s*\d*,?\$?/", program))
    return False


_CAT_SHORT = {"A": "vET", "e": "vE", "t": "vT", "v": "v", "E": "E", "T": "T"}
_CAT_LONG = {"--show-all": "vET", "--show-ends": "E", "--show-tabs": "T", "--show-nonprinting": "v"}


def cat_notation(argv: list[str] | tuple[str, ...]) -> str:
    """The display flags of a `cat` command as letters of `vET` (`$` line ends, `^I` tabs, `^X` and `M-` notation); "" for any other command.

    `cat` with these flags (`-A -e -t -v -E -T` and their long forms) only reshapes text, so for the role it is a limiter like any `cat`
    with no file operand; `align` decodes the notation exactly before it matches the text."""
    if not argv or os.path.basename(argv[0]) != "cat":
        return ""
    letters = set()
    for word in argv[1:]:
        if word in _CAT_LONG:
            letters.update(_CAT_LONG[word])
        elif word.startswith("-") and not word.startswith("--"):
            for ch in word[1:]:
                letters.update(_CAT_SHORT.get(ch, ""))
    return "".join(sorted(letters))


def _stage(node: Node, src: bytes) -> Stage:
    raw = _words(node, src)
    argv = _unwrap(raw)
    if not argv:
        return Stage("", (), "other")
    name = os.path.basename(argv[0])
    role = ROLE_TABLE.get(name)
    if name == "sed" and any(a == "--in-place" or (a.startswith("-i") and not a.startswith("-in")) for a in argv[1:]):
        role = "write"
    elif _filters_by_pattern(name, argv):
        role = "search"
    wrapped = bool(raw) and os.path.basename(raw[0]) != name
    operands = [a for a in argv[1:] if not a.startswith("-")]
    if wrapped or role in ("write", "list"):
        limiter = False
    elif name in PATTERN_FILTERS or role == "search":
        limiter = False  # a pattern filter is a producer, alone or downstream
    elif name == "cat":
        limiter = not operands  # `cat` with no file operand copies its input
    elif name in ("sed", "awk"):
        limiter = not _filters_by_pattern(name, argv)
    else:
        limiter = name in PURE_LIMITERS
    return Stage(name, tuple(argv), role, limiter)


def _redirect(node: Node, src: bytes) -> str | None:
    """`write` when stdout goes to a real file, else None: a redirection of fd 2 (`2>/dev/null`, `2>&1`, `2>file`), a dup, or
    `>/dev/null` does not change what a stage is, and `< file` is an input the command still reads."""
    redirects = [c for n in node.children for c in (n.children if n.type == "heredoc_redirect" else [n])]
    for child in redirects:
        if child.type != "file_redirect":
            continue
        text = src[child.start_byte:child.end_byte].decode()
        op = re.match(r"^\s*(\d*)\s*(&?>>?)", text)
        if not op or op.group(1) == "2":
            continue
        dest = text[op.end():].strip()
        if dest.startswith("&") or re.fullmatch(r"&?\d+", dest) or dest.strip("'\"") == "/dev/null":
            continue  # a dup such as 2>&1, or the bit bucket
        return "write"
    return None


def _stage_of(node: Node, src: bytes) -> tuple[Stage, list]:
    """A stage of a pipeline and the pipelines that come before it inside it.

    A redirected stage is its inner command; a stdout redirect to a file makes it a write. tree-sitter binds `cd d && cmd 2>/dev/null | head`
    as one redirected stage holding the list `cd d && cmd`: only the last command of a list feeds the pipe, so the stage is that command and
    the earlier ones are pipelines of their own."""
    redirect = None
    if node.type == "redirected_statement":
        redirect = _redirect(node, src)
        body = [c for c in node.children if c.type not in ("file_redirect", "heredoc_redirect", "herestring_redirect")]
        node = body[0] if body else None
    before: list = []
    while node is not None and node.type == "list":
        items = [c for c in node.children if c.is_named]
        for item in items[:-1]:
            before.extend(_pipelines(item, src))
        node = items[-1] if items else None
    if node is None:
        return Stage("", (), "other"), before
    if node.type == "redirected_statement":
        stage, more = _stage_of(node, src)
        before.extend(more)
    else:
        stage = _stage(node, src)
    return (Stage(stage.name, stage.argv, redirect, False) if redirect else stage), before


def _pipelines(node: Node, src: bytes, redirected: str | None = None):
    """Yield (stages, redirect) for every pipeline or lone command below `node`."""
    t = node.type
    if t == "pipeline":
        stages = []
        for c in node.children:
            if c.type in ("command", "redirected_statement", "subshell", "negated_command"):
                stage, before = _stage_of(c, src)
                yield from before
                stages.append(stage)
        yield stages, redirected
        return
    if t == "redirected_statement":
        inner = _redirect(node, src) or redirected
        body = [c for c in node.children if c.type not in ("file_redirect", "heredoc_redirect", "herestring_redirect")]
        for c in body:
            yield from _pipelines(c, src, inner)
        return
    if t == "command":
        yield [_stage(node, src)], redirected
        return
    for c in node.children:
        if c.is_named and c.type not in ("comment", "heredoc_body", "string", "raw_string", "word", "command_name"):
            yield from _pipelines(c, src, redirected)


def parsed_ok(command: str) -> bool:
    return not _PARSER.parse(command.encode()).root_node.has_error


def producing_stages(command: str) -> list[Stage]:
    """The stage that produced each pipeline's output, past its limiters; a redirect to a file makes it a write."""
    src = command.encode()
    out: list[Stage] = []
    for stages, redirect in _pipelines(_PARSER.parse(src).root_node, src):
        i = len(stages) - 1
        while i > 0 and stages[i].limiter:
            i -= 1
        if i < 0:
            continue
        stage = stages[i]
        notation = "".join(sorted({ch for st in stages for ch in cat_notation(st.argv)}))
        if redirect is not None or notation:
            stage = Stage(stage.name, stage.argv, redirect or stage.role, stage.limiter, notation)
        out.append(stage)
    return out


def stage_label(stage: Stage) -> str:
    """The name a stage is counted under; colgrep is `colgrep.<subcommand>`, or `colgrep.query` for a plain search."""
    if stage.name == "colgrep":
        first = next((a for a in stage.argv[1:] if not a.startswith("-")), "")
        return f"colgrep.{first}" if first in COLGREP_SUBCOMMANDS else "colgrep.query"
    return stage.name


def label_call(tool: str, inputs: dict) -> Label:
    """The table label of a call; a Bash command with an unknown producing stage and no known reader is a residue."""
    if tool != "Bash":
        role = TOOL_ROLES.get(tool, "other")
        return Label(role, tool.lower(), "table", (Part(role, tool.lower()),))
    command = str(inputs.get("command", ""))
    stages = producing_stages(command) if parsed_ok(command) else []
    known = [s for s in stages if s.role]
    if not stages or (any(s.role is None for s in stages) and not [s for s in known if s.role in ("read", "search", "list")]):
        return Label("other", "", "residue")
    parts = tuple(Part(s.role, stage_label(s), s.argv, s.notation) for s in known)
    best = max(parts, key=lambda p: _PRIORITY[p.role])
    return Label(best.role, best.stage, "table", parts)
