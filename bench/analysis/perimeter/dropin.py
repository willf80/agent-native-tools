"""Drop-in measure. Every grep invocation the subjects of the grep condition typed on files is run again,
once with grep and once with `gx search <the same arguments> --plain`. Do both return the same lines?

    python3 dropin.py <gx binary> [--proto]

--proto applies, from outside the tool, the reading rules proposed in spec 0005: a pattern that is not
a valid extended regex, or that finds nothing, is read again as grep's basic syntax (when invalid, or when
it has \\|), then as a fixed string. It was used to predict what the rules would give before they were built."""
import re, shlex, collections, sys
from logs import commands, first_commands, run

GX = sys.argv[1]; PROTO = '--proto' in sys.argv
VALUE = {'-A', '-B', '-C', '-m', '--include', '--exclude', '--exclude-dir', '-f'}

def hits(out, files_only):
    s = set()
    for l in out.splitlines():
        if files_only: s.add(re.sub(r'^\./', '', l.split('  (')[0].strip())); continue
        m = re.match(r'^(?:\./)?(.+?):(\d+):', l)
        if m: s.add((m.group(1), int(m.group(2))))
    return s

def basic_to_extended(p):
    """grep's basic syntax written as an extended regex."""
    o = ''; i = 0; start = True
    while i < len(p):
        c = p[i]
        if c == '[':
            j = i + 1
            if j < len(p) and p[j] == '^': j += 1
            if j < len(p) and p[j] == ']': j += 1
            while j < len(p) and p[j] != ']':
                if p.startswith('[:', j) and p.find(':]', j) > 0: j = p.find(':]', j) + 1
                j += 1
            o += p[i:j+1]; i = j + 1; start = False; continue
        if c == '\\' and i + 1 < len(p):
            n = p[i+1]
            o += n if n in '|(){}+?' else c + n
            start = n in '|('; i += 2; continue
        if c in '|(){}+?' or (c == '*' and start): o += '\\' + c
        else: o += c
        start = False; i += 1
    return o

def pattern_positions(args):
    idx = [i + 1 for i, a in enumerate(args) if a == '-e' and i + 1 < len(args)]
    if idx: return idx
    i = 0
    while i < len(args):
        if args[i] in VALUE: i += 2
        elif args[i].startswith('-') and len(args[i]) > 1: i += 1
        else: return [i]
    return []

def gx(args, repo, files_only):
    out, err, rc = run([GX, 'search'] + args + ([] if files_only else ['--plain']), repo)
    if files_only: out = '\n'.join(l for l in out.splitlines() if re.search(r'  \(\d+\)$', l))
    return hits(out, files_only), err, rc

res = collections.Counter(); read_as = collections.Counter(); why = collections.Counter(); examples = collections.defaultdict(list); seen = set()
for repo, status, line in commands('grep'):
    if status != '0': continue
    for first in first_commands(line):
        if not first.startswith('grep ') or (repo, first) in seen: continue
        seen.add((repo, first))
        try: args = shlex.split(first)[1:]
        except ValueError: res['unparsable'] += 1; continue
        files_only = any(re.match(r'^-[a-zA-Z]*l', a) for a in args)
        given = any(re.match(r'^-[a-zA-Z]*[EPF]', a) for a in args)
        g = hits(run(['grep', '-H'] + args, repo)[0], files_only)
        x, err, rc = gx(args, repo, files_only); mode = 'extended'
        idx = pattern_positions(args)
        if PROTO and (rc != 0 or not x) and idx and not given:
            if rc != 0 or any('\\|' in args[i] for i in idx):
                a2 = list(args)
                for i in idx: a2[i] = basic_to_extended(a2[i])
                x2, _, rc2 = gx(a2, repo, files_only)
                if rc2 == 0 and (x2 or rc != 0): x, rc, mode = x2, 0, 'basic'
            if rc != 0 or not x:
                x2, _, rc2 = gx(['-F'] + args, repo, files_only)
                if rc2 == 0 and (x2 or rc != 0): x, rc, mode = x2, 0, 'fixed string'
        if rc != 0:
            kind = 'gx refuses'; why[err.strip().split('\n')[0][:60]] += 1
        elif g == x: kind = 'same lines'; read_as[mode] += 1
        else: kind = 'gx finds fewer' if x < g else 'gx finds more' if g < x else 'different lines'
        res[kind] += 1
        if kind != 'same lines' and len(examples[kind]) < 4: examples[kind].append((first[:120], len(g), len(x)))
tot = sum(res.values()); print(tot, 'distinct grep invocations on files')
for k, v in res.most_common(): print(f'  {100*v/tot:5.1f} %  {v:4}  {k}')
if PROTO: print('same lines, pattern read as:', dict(read_as))
print('refusals:', why.most_common(6))
for k, v in examples.items():
    print(k)
    for e in v: print('   ', e)
