import re, sys, collections
sys.path.insert(0, '/tmp/fold')
from proto import *
def patterns(q):
    pats = []
    for l in (RES/'gx/logs'/f'{q}.tsv').read_text().splitlines():
        c = l.split('\t')
        if c[2] != '0': continue
        for p in re.split(r'\s\+\s', c[5][3:]):
            m = re.match(r'^search\s+"((?:[^"\\]|\\.)*)"', p)
            if m: pats.append(m.group(1).replace('\\"', '"'))
            m = re.match(r'^callers\s+(\S+)', p)
            if m: pats.append(r'\b' + re.escape(m.group(1).split('::')[-1]) + r'\b')
    out = []
    for p in pats:
        try: out.append(re.compile(p))
        except re.error: pass
    return out
STMT = {'let_declaration', 'expression_statement', 'macro_invocation', 'match_arm', 'field_declaration', 'enum_variant', 'const_item', 'static_item', 'use_declaration', 'attribute_item'}
HEAD = {'if_expression', 'match_expression', 'for_expression', 'while_expression', 'loop_expression', 'match_arm', 'else_clause', 'closure_expression', 'impl_item', 'trait_item', 'mod_item', 'function_item', 'struct_item', 'enum_item'}
def focus_hidden(f, a, b, pats, T, K, C):
    src, tree, lines = parsed(f)
    keep = set(); hide_scope = set()
    def walk(n):
        if n.type == 'function_item':
            s, e = n.start_point[0]+1, n.end_point[0]+1
            body = n.child_by_field_name('body')
            if body is not None and e - s + 1 > T:
                inner = set(range(body.start_point[0]+2, body.end_point[0]+1))
                hits = [ln for ln in inner if any(p.search(lines[ln-1]) for p in pats)]
                hide_scope.update(inner)
                for ln in hits:
                    for d in range(-C, C+1): keep.add(ln+d)
                    # ancestors: header line of each enclosing construct, and the full statement if short
                    col = len(lines[ln-1]) - len(lines[ln-1].lstrip())
                    node = tree.root_node.descendant_for_point_range((ln-1, col), (ln-1, col))
                    while node is not None and node.id != n.id:
                        if node.type in HEAD: keep.add(node.start_point[0]+1)
                        if node.type in STMT and node.end_point[0]-node.start_point[0] < K:
                            keep.update(range(node.start_point[0]+1, node.end_point[0]+2))
                        node = node.parent
            return
        for c in n.children: walk(c)
    walk(tree.root_node)
    hid = {ln for ln in hide_scope - keep if a <= ln <= b}
    # do not fold runs shorter than 3 lines
    out = set(); run = []
    for ln in range(a, b+2):
        if ln in hid: run.append(ln)
        else:
            if len(run) >= 3: out.update(run)
            run = []
    return out
for T, K, C in [(30, 8, 0), (30, 8, 1), (30, 8, 2), (20, 8, 1), (50, 8, 1), (30, 12, 3)]:
    full = kept = ev_in = ev_kept = 0; nofocus = 0
    for q in Q:
        ev = evidence(q); pats = patterns(q)
        for f, a, b in targets(q):
            b = min(b, len(parsed(f)[2])); rng = set(range(a, b+1))
            hid = focus_hidden(f, a, b, pats, T, K, C) if pats else set()
            full += bytes_of(f, rng); kept += bytes_of(f, rng - hid)
            e = {i for i in rng if (f, i) in ev}; ev_in += len(e); ev_kept += len(e - hid)
    print(f'T={T} K={K} C={C}: bytes kept {100*kept/full:5.1f} %   evidence lines kept {100*ev_kept/ev_in:5.1f} %')
