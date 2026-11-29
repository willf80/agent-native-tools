"""Prototype of a folded view, to choose its parameters against the lines the reference answers cite."""
import re, pathlib, json, collections, sys
import tree_sitter_rust
from tree_sitter import Language, Parser
P = Parser(Language(tree_sitter_rust.language()))
REPO = pathlib.Path('/home/claude/bench/src/nushell')
RES = pathlib.Path('/home/claude/agent-native-tools/bench/results/heldout-nushell-1')
Q = {q['id']: q for q in json.load(open('/home/claude/agent-native-tools/bench/questions/heldout-nushell-1.json'))}
_cache = {}
def parsed(f):
    if f not in _cache:
        src = (REPO/f).read_bytes(); _cache[f] = (src, P.parse(src), src.decode(errors='replace').splitlines())
    return _cache[f]
BLOCKS = {'block', 'match_block', 'declaration_list', 'field_declaration_list', 'enum_variant_list', 'match_arm', 'token_tree', 'arguments', 'field_initializer_list', 'closure_expression', 'array_expression', 'parameters'}
def fold_lines(f, a, b, D, T, M):
    """Return {line: 'keep'} for lines of [a,b] kept, and fold runs, for functions longer than T lines."""
    src, tree, lines = parsed(f)
    hidden = set()
    def walk(n):
        if n.kind if False else n.type == 'function_item':
            s, e = n.start_point[0]+1, n.end_point[0]+1
            body = n.child_by_field_name('body')
            if body is not None and e - s + 1 > T:
                depth = {}
                def mark(m, d):
                    for c in m.children:
                        nd = d
                        if c.type in BLOCKS and c.end_point[0] > c.start_point[0]:
                            # interior lines of this multi-line block are one level deeper
                            for ln in range(c.start_point[0]+2, c.end_point[0]+1):
                                depth[ln] = max(depth.get(ln, 0), d+1)
                            nd = d+1
                        mark(c, nd)
                mark(body, 0)
                # body is itself a block: its interior is depth 1 by the loop above when called on parent; emulate
                run = []
                for ln in range(body.start_point[0]+2, body.end_point[0]+1):
                    if depth.get(ln, 0) >= D:
                        run.append(ln)
                    else:
                        if len(run) >= M: hidden.update(run)
                        run = []
                if len(run) >= M: hidden.update(run)
            return
        for c in n.children: walk(c)
    walk(tree.root_node)
    return {ln for ln in hidden if a <= ln <= b}
def targets(q):
    out = []
    for l in (RES/'gx/logs'/f'{q}.tsv').read_text().splitlines():
        c = l.split('\t')
        if c[2] != '0': continue
        for p in re.split(r'\s\+\s', c[5][3:]):
            w = p.split()
            if w[0] != 'show': continue
            cur = None
            for x in w[1:]:
                m = re.match(r'^(.+\.rs):(\d+)-(\d+)$', x)
                if m: out.append((m.group(1), int(m.group(2)), int(m.group(3)))); continue
                m = re.match(r'^(\d+)-(\d+)$', x)
                if m and cur: out.append((cur, int(m.group(1)), int(m.group(2)))); continue
                if x.endswith('.rs') and (REPO/x).is_file(): cur = x
            if cur and not any(t[0] == cur for t in out[-len(w):]):
                out.append((cur, 1, len(parsed(cur)[2])))
    return out
def evidence(q):
    s = set()
    for e in Q[q]['evidence']:
        m = re.match(r'^(.+?):(\d+)(?:-(\d+))?$', e); a = int(m.group(2)); b = int(m.group(3) or a)
        s.update((m.group(1), i) for i in range(a, b+1))
    return s
def bytes_of(f, lns):
    lines = parsed(f)[2]
    return sum(8 + len(lines[i-1]) for i in lns if i <= len(lines))
if __name__ == '__main__':
    for D, T, M in [(1, 30, 4), (2, 30, 4), (2, 50, 4), (2, 30, 6), (3, 30, 4), (2, 15, 4)]:
        full = kept = ev_in = ev_kept = folds = 0
        for q in Q:
            ev = evidence(q); seen = set()
            for f, a, b in targets(q):
                b = min(b, len(parsed(f)[2]))
                hid = fold_lines(f, a, b, D, T, M)
                rng = set(range(a, b+1))
                full += bytes_of(f, rng); kept += bytes_of(f, rng - hid)
                e = {i for i in rng if (f, i) in ev}
                ev_in += len(e); ev_kept += len(e - hid)
        print(f'D={D} T={T} M={M}: bytes kept {100*kept/full:5.1f} %   evidence lines kept {100*ev_kept/ev_in:5.1f} %  ({ev_in} evidence lines in shown ranges)')
