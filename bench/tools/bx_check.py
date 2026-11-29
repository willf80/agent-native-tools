"""Validate a shell command against the allow-list of a benchmark condition.

Usage: python3 -I bx_check.py '<command>'
Exit 0 if allowed; exit 1 and print the reason otherwise.
"""
import os
import re
import shlex
import sys

ALLOWED = {
    "grep", "egrep", "fgrep", "find", "cat", "sed", "head", "tail", "wc", "ls",
    "sort", "uniq", "cut", "awk", "tr", "nl", "xargs", "cd", "echo", "tac",
    "basename", "dirname", "column", "paste", "comm", "true", "printf",
}
# BX_ALLOWED (comma-separated) replaces the default list, e.g. BX_ALLOWED=gx
# for the condition where the agent only has gx.
if os.environ.get("BX_ALLOWED"):
    ALLOWED = {c.strip() for c in os.environ["BX_ALLOWED"].split(",") if c.strip()}
OPS = {"|", "||", "&&", ";", "&", "|&"}
PUNCT = set("();<>|&")


def fail(msg):
    print(msg)
    sys.exit(1)


def main():
    if len(sys.argv) != 2:
        fail("usage")
    cmd = sys.argv[1]
    # Discarding or merging standard error is harmless and common; it is not
    # treated as a redirection.
    cmd = re.sub(r"\s2>\s?/dev/null(?=\s|$|[|;&])|\s2>&1(?=\s|$|[|;&])", " ", cmd)
    if "`" in cmd or "$(" in cmd:
        fail("substitution de commande interdite")
    lex = shlex.shlex(cmd, posix=True, punctuation_chars=True)
    lex.whitespace_split = True
    try:
        tokens = list(lex)
    except ValueError as exc:
        fail(f"commande illisible: {exc}")

    segments, cur = [], []
    for tok in tokens:
        if tok in OPS:
            segments.append(cur)
            cur = []
        elif tok and set(tok) <= PUNCT:
            fail(f"redirection ou groupement interdit: {tok}")
        else:
            cur.append(tok)
    segments.append(cur)

    for seg in segments:
        while seg and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*=.*", seg[0]):
            seg = seg[1:]
        if not seg:
            continue
        head = seg[0]
        if head not in ALLOWED:
            fail(f"commande non autorisée: {head}")
        if head == "sed" and any(
            t == "--in-place" or re.fullmatch(r"-[a-zA-Z]*i.*", t) for t in seg[1:]
        ):
            fail("sed -i interdit")
        if head == "xargs":
            rest = [t for t in seg[1:] if not t.startswith("-")
                    and not t.isdigit() and t != "{}"]
            if rest and rest[0] not in ALLOWED:
                fail(f"commande non autorisée via xargs: {rest[0]}")
        if head == "find":
            for i, t in enumerate(seg):
                if t in ("-exec", "-execdir", "-ok", "-okdir"):
                    nxt = seg[i + 1] if i + 1 < len(seg) else ""
                    if nxt not in ALLOWED:
                        fail(f"commande non autorisée via find -exec: {nxt}")
                if t in ("-delete", "-fprint", "-fprintf", "-fls"):
                    fail(f"option find interdite: {t}")
    sys.exit(0)


main()
