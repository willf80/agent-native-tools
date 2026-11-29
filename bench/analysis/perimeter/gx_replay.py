"""What did the subjects ask of gx that gx refuses or misreads? Every command of the gx condition is run
again with a given binary, and three things are listed: the parts that end in an error, the searches whose
pattern was taken for a path, and the parts of a batch that repeat the word gx.

    python3 gx_replay.py <directory that holds the gx binary>"""
import os, re, shlex, sys, collections
from logs import commands, run, SRC

env = dict(os.environ, PATH=sys.argv[1] + ':' + os.environ['PATH'])
VALUE = {'-e', '-A', '-B', '-C', '--include', '--exclude', '--budget', '--not', '-k', '--width', '--depth'}
n = parts = searches = 0; errors = collections.Counter(); ex = collections.defaultdict(list); stray = []; repeated = 0; batches = 0
for repo, status, line in commands('gx'):
    if status == 'REFUSED' or not line.startswith('gx '): continue
    n += 1
    out, err, rc = run(['bash', '-c', line], repo, env)
    for m in re.findall(r'(?m)^gx: .*$', out + '\n' + err):
        k = re.sub(r'(option|read|for) \S+', r'\1 …', m)[:60]; errors[k] += 1
        if len(ex[k]) < 2: ex[k].append(line[:140])
    segs = re.split(r' \+ ', line[3:].split(' | ')[0]); batches += len(segs) > 1
    for s in segs:
        parts += 1; s = s.strip()
        if s.startswith('gx '): repeated += 1; s = s[3:]
        if not s.startswith('search '): continue
        searches += 1
        try: a = shlex.split(s)[1:]
        except ValueError: continue
        if '-e' not in a: continue
        i = 0; pos = []
        while i < len(a):
            if a[i] in VALUE: i += 2
            elif a[i].startswith('-') and len(a[i]) > 1: i += 1
            else: pos.append((i, a[i])); i += 1
        for i, p in pos:
            if not (SRC / repo / p).exists(): stray.append((i < a.index('-e'), p[:80]))
print(n, 'distinct gx commands,', parts, 'parts,', searches, 'searches,', batches, 'batches')
print(sum(errors.values()), 'error messages:')
for k, v in errors.most_common(): print(f'  {v:3}  {k}   e.g. {ex[k][0]}')
print(len(stray), 'arguments of a search with -e that are not a path (', sum(b for b, _ in stray), 'typed before the first -e ):')
for b, p in stray: print('      ', p)
print(repeated, 'parts of a batch begin with the word gx')
