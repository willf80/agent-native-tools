"""Read every TypeScript, JavaScript and C# file under the given directories with the prototype's tables:
how many files, symbols and test files, how long, and what failed.

    python3 scale.py <directory>..."""
import sys, time, pathlib, collections
sys.setrecursionlimit(20000)
import proto

t = time.time(); n = syms = tests = 0; err = collections.Counter(); kinds = collections.Counter()
for root in sys.argv[1:]:
    for p in proto.walk([root]):
        if pathlib.Path(p).suffix not in proto.EXT or pathlib.Path(p).suffix == '.rs': continue
        try: f = proto.File(p)
        except Exception as e: err[type(e).__name__ + ' ' + str(e)[:60]] += 1; continue
        n += 1; syms += len(f.syms); tests += f.file_test
        for s in f.syms: kinds[(f.lang, s.label.split(' ')[0])] += 1
print(n, 'files,', syms, 'symbols,', tests, 'test files,', f'{time.time() - t:.0f} s, failures:', dict(err))
for (lang, word), v in sorted(kinds.items(), key=lambda kv: -kv[1])[:24]: print(f'  {v:6}  {lang:11} {word}')
