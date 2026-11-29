"""Which pattern syntax do agents write? The patterns given to grep in the grep condition and to
`gx search` in the gx condition, by the syntax features they use.

    python3 dialect.py"""
import re, shlex, collections
from logs import commands, first_commands

VALUE = {'-A', '-B', '-C', '-m', '--include', '--exclude', '--exclude-dir', '--budget', '--not', '--width', '-k', '-f'}
FEATURES = [('\\| ("or" in basic syntax)', r'\\\|'), ('| bare', r'(?<!\\)\|'), ('\\( (group in basic, a parenthesis in extended)', r'\\\('),
            ('( bare', r'(?<!\\)\('), ('{ bare', r'(?<!\\)\{'), ('+ or ? bare', r'(?<!\\)[+?]'), ('\\b \\w \\s \\d', r'\\[bwsdSWD]'),
            ('.*', r'(?<!\\)\.\*'), ('^ or $', r'(?<!\\)[\^$]'), ('[ ] class', r'(?<!\\)\[')]

def patterns(args):
    pats = [args[i + 1] for i, a in enumerate(args) if a == '-e' and i + 1 < len(args)]
    if pats: return pats
    i = 0
    while i < len(args):
        if args[i] in VALUE: i += 2
        elif args[i].startswith('-') and len(args[i]) > 1: i += 1
        else: return [args[i]]
    return []

for condition, tool in (('grep', 'grep'), ('gx', 'gx search')):
    n = 0; ext = 0; count = collections.Counter(); seen = set()
    for repo, status, line in commands(condition):
        for first in first_commands(line):
            for part in (first.split(' + ') if condition == 'gx' else [first]):
                part = re.sub(r'^gx ', '', part.strip()) if condition == 'gx' else part
                if not part.startswith('grep ' if condition == 'grep' else 'search ') or (repo, part) in seen: continue
                seen.add((repo, part))
                try: args = shlex.split(part)[1:]
                except ValueError: continue
                e = any(re.match(r'^-[a-zA-Z]*[EP]', a) for a in args)
                for p in patterns(args):
                    n += 1; ext += e
                    for name, rx in FEATURES:
                        if re.search(rx, p): count[(name, e)] += 1
    print(f'\n{tool}: {n} patterns, {ext} given with -E or -P')
    for name, _ in FEATURES:
        print(f'  {name:48} {count[(name, False)]:4} without -E  {count[(name, True)]:4} with -E')
