"""Compare a gx binary with the prototype on real repositories.

    python3 compare.py <gx> outline <dir>...          every TypeScript, JavaScript and C# file
    python3 compare.py <gx> tags <n> <dir>...         n (file, word) pairs: the header of `gx search -w word file`
    python3 compare.py <gx> names <n> <dir>           n names: def, callers, impls restricted to <dir>
Run from the directory the paths are relative to."""
import sys, re, random, subprocess, pathlib, collections
sys.setrecursionlimit(20000)
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent)); import proto
GX = sys.argv[1]; mode = sys.argv[2]
def gx(args):
    r = subprocess.run([GX] + args, capture_output=True, timeout=600)
    return r.stdout.decode(errors='replace')
def files_of(dirs): return [p for d in dirs for p in proto.walk([d]) if pathlib.Path(p).suffix in proto.EXT and pathlib.Path(p).suffix != '.rs']
def show(kind, key, a, b, shown=[0]):
    if shown[0] >= 12: return
    shown[0] += 1; al = a.split('\n'); bl = b.split('\n')
    for i in range(max(len(al), len(bl))):
        x = al[i] if i < len(al) else '<end>'; y = bl[i] if i < len(bl) else '<end>'
        if x != y: print(f'  {kind} {key}\n      gx   : {x[:150]}\n      proto: {y[:150]}'); break
if mode == 'outline':
    fs = files_of(sys.argv[3:]); same = diff = 0; by = collections.Counter()
    for i in range(0, len(fs), 40):
        chunk = fs[i:i+40]; out = gx(['outline'] + chunk + ['--budget', '1000000000']); parts = {}; cur = None
        for l in out.split('\n'):
            m = re.match(r'^(\S.*)  \((\d+) lines\)$', l)
            if m and m.group(1) in chunk: cur = m.group(1); parts[cur] = ''
            if cur is not None: parts[cur] += l + '\n'
        for p in chunk:
            want = proto.cmd_outline([p]); got = parts.get(p, '').rstrip('\n') + '\n'
            if got == want: same += 1
            else: diff += 1; by[pathlib.Path(p).suffix] += 1; show('outline', p, got, want)
    print(f'outline: {same} files identical, {diff} differ', dict(by))
elif mode == 'tags':
    n = int(sys.argv[3]); fs = files_of(sys.argv[4:]); r = random.Random(7); same = diff = 0
    while same + diff < n:
        p = r.choice(fs); f = proto.File(p); words = sorted(set(re.findall(r'\b[A-Za-z_][A-Za-z0-9_]{3,}\b', f.text)))
        if not words: continue
        w = r.choice(words); got = gx(['search', '-w', w, p, '--brief']).split('\n')[0]; want = proto.cmd_search(['-w', w, p, '--brief']).split('\n')[0]
        if got == want: same += 1
        else: diff += 1; show('tags', f'{w} in {p}', got, want)
    print(f'tags: {same} headers identical, {diff} differ')
elif mode == 'names':
    n = int(sys.argv[3]); d = sys.argv[4]; files = proto.code_files([d]); r = random.Random(11)
    fns = sorted({s.name for f in files for s in f.syms if s.is_fn and re.fullmatch(r'\w+', s.name)}); types = sorted({s.name for f in files for s in f.syms if s.label.split(' ')[0] in ('interface', 'class')})
    res = collections.Counter()
    for kind, pool, cmd in (('def', fns + types, proto.cmd_def), ('callers', fns, proto.cmd_callers), ('impls', types, proto.cmd_impls)):
        for name in r.sample(pool, min(n, len(pool))):
            got = gx([kind, name, d, '--budget', '1000000000'] if kind != 'def' else [kind, name, d]); want = cmd([name, d])
            if got == want: res[(kind, 'same')] += 1
            else: res[(kind, 'differ')] += 1; show(kind, name, got, want)
    print('names:', dict(res))
