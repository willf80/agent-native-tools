import re, sys, collections
sys.path.insert(0, '/tmp/fold')
from proto import *
from focus import patterns
ITEM = {'function_item', 'struct_item', 'enum_item', 'impl_item', 'trait_item', 'const_item', 'static_item', 'macro_definition', 'type_item', 'mod_item', 'function_signature_item'}
def items(f):
    src, tree, lines = parsed(f); out = []
    def walk(n):
        for c in n.children:
            if c.type == 'function_item': out.append((c.start_point[0]+1, c.end_point[0]+1, c))
            elif c.type in ('impl_item', 'trait_item', 'mod_item', 'declaration_list'): walk(c)
            elif c.type in ITEM: out.append((c.start_point[0]+1, c.end_point[0]+1, c))
    walk(tree.root_node); return out
tot = collections.Counter()
for q in Q:
    ev = evidence(q); pats = patterns(q)
    for f, a, b in targets(q):
        lines = parsed(f)[2]; b = min(b, len(lines)); rng = set(range(a, b+1)); inside = set()
        for s, e, node in items(f):
            part = set(range(max(s, a), min(e, b)+1))
            if not part: continue
            inside |= part
            n_ev = sum(1 for i in part if (f, i) in ev)
            body = node.child_by_field_name('body')
            big = node.type == 'function_item' and body is not None and (e - s + 1) >= 8
            hit = any(p.search(lines[i-1]) for i in range(s, e+1) for p in pats)
            tot['lines'] += len(part); tot['ev'] += n_ev
            if n_ev == 0: tot['lines_in_items_without_evidence'] += len(part)
            if big and not hit:
                folded = part - set(range(s, (body.start_point[0]+1)+1))   # keep the signature
                tot['folded_by_pattern'] += len(folded); tot['ev_folded_by_pattern'] += sum(1 for i in folded if (f, i) in ev)
        rest = rng - inside
        tot['lines'] += len(rest); tot['outside_items'] += len(rest); tot['ev'] += sum(1 for i in rest if (f, i) in ev)
print(dict(tot))
L = tot['lines']
print(f"shown lines in items holding no cited line: {100*tot['lines_in_items_without_evidence']/L:.1f} % (ceiling of a perfect item-level selector)")
print(f"folding functions that match none of the subject's own patterns: {100*tot['folded_by_pattern']/L:.1f} % of lines folded, hiding {100*tot['ev_folded_by_pattern']/tot['ev']:.1f} % of cited lines")
