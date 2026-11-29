"""Shared by the scripts of this directory: where the logs and the repositories are, and how a logged
command line is cut into commands."""
import pathlib, subprocess

RESULTS = pathlib.Path(__file__).resolve().parents[2] / 'results'
SRC = pathlib.Path('/home/claude/bench/src')   # helix, nushell and zed at the commits named in the results
RUNS = [('heldout-helix-1', 'helix'), ('heldout-nushell-1', 'nushell'), ('heldout-zed-1', 'zed'),
        ('heldout-zed-1-haiku', 'zed')]

def log_dirs(condition):
    """(log directory, repository) for a condition, 'grep' or 'gx', second passes included."""
    out = []
    for run, repo in RUNS:
        for d in sorted((RESULTS / run).glob(condition + '*')):
            if (d / 'logs').is_dir(): out.append((d / 'logs', repo))
    return out

def commands(condition):
    """(repository, exit field, command line) of every logged command, each distinct line once."""
    seen = set()
    for d, repo in log_dirs(condition):
        for f in sorted(d.glob('[LITA]*.tsv')):
            for l in f.read_text().splitlines():
                c = l.split('\t')
                if len(c) < 6 or (repo, c[5]) in seen: continue
                seen.add((repo, c[5])); yield repo, c[2], c[5]

def first_commands(cmd):
    """Cut on ; && || and | outside quotes; return the first command of each pipeline."""
    out = []; cur = ''; q = None; i = 0; keep = True
    while i < len(cmd):
        ch = cmd[i]
        if q:
            cur += ch
            if ch == '\\' and q == '"' and i + 1 < len(cmd): cur += cmd[i+1]; i += 1
            elif ch == q: q = None
        elif ch in '"\'': q = ch; cur += ch
        elif ch == ';' or cmd.startswith('&&', i) or cmd.startswith('||', i):
            if keep and cur.strip(): out.append(cur.strip())
            cur = ''; keep = True; i += 1 if ch != ';' else 0
        elif ch == '|':
            if keep and cur.strip(): out.append(cur.strip())
            cur = ''; keep = False
        else: cur += ch
        i += 1
    if keep and cur.strip(): out.append(cur.strip())
    return out

def run(argv, repo, env=None):
    r = subprocess.run(argv, cwd=SRC / repo, capture_output=True, timeout=180, env=env)
    return r.stdout.decode(errors='replace'), r.stderr.decode(errors='replace'), r.returncode
