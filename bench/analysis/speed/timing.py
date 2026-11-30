"""How long do gx's answers take on real repositories? Each command is run three times; the median is kept.

    python3 timing.py <gx> [<another gx> ...]     set GX_THREADS in the environment to compare thread counts
The repositories are expected under /home/claude/bench/src at the commits named in the results."""
import subprocess, sys, time, statistics, hashlib, pathlib
SRC = pathlib.Path('/home/claude/bench/src')
CASES = [
    ('zed', 'search copy_on_select'), ('zed', 'search TODO'), ('zed', 'search "fn new"'), ('zed', 'search "impl .* for"'),
    ('zed', 'search "fn new" --plain'), ('zed', 'def Workspace'), ('zed', 'def new'), ('zed', 'callers refresh'), ('zed', 'callers new'),
    ('zed', 'impls Render'), ('zed', 'show crates/editor/src/editor.rs:100-160'), ('zed', 'outline crates/editor/src/editor.rs'),
    ('nushell', 'search ShellError'), ('nushell', 'callers eval_block'), ('helix', 'search Selection'), ('helix', 'callers apply'),
    ('angular', 'search Injectable packages'), ('angular', 'callers inject packages'), ('angular', 'def Router packages'), ('angular', 'impls OnInit packages'),
    ('jellyfin', 'search ILogger'), ('jellyfin', 'callers GetItemById'), ('jellyfin', 'def BaseItem'), ('jellyfin', 'impls BaseItem'),
]
def run(gx, repo, cmd):
    ts = []; out = b''
    for _ in range(3):
        t = time.time(); r = subprocess.run(f'{gx} {cmd}', shell=True, cwd=SRC / repo, capture_output=True); ts.append(time.time() - t); out = r.stdout + r.stderr
    return statistics.median(ts), hashlib.sha256(out).hexdigest()[:10], len(out)
bins = sys.argv[1:]
print('| Repository | Command | ' + ' | '.join(f'build {i + 1}' for i in range(len(bins))) + ' | Same output |'); print('|---|---|' + '---|' * (len(bins) + 1))
tot = [0.0] * len(bins)
for repo, cmd in CASES:
    res = [run(b, repo, cmd) for b in bins]
    for i, r in enumerate(res): tot[i] += r[0]
    print(f'| {repo} | `gx {cmd}` | ' + ' | '.join(f'{r[0] * 1000:.0f} ms' for r in res) + f' | {"yes" if len({r[1] for r in res}) == 1 else "NO"} |')
print('| | total | ' + ' | '.join(f'{t:.1f} s' for t in tot) + ' | |')
