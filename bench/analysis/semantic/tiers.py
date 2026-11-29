"""How many call sites can be attributed to one definition, and by what means?
Tier 0: the callee's name is defined once in the repository.
Tier 1: several definitions share the name, but the call names its owner (Type::f, Self::f, self.f inside an impl) and that owner has one such function.
Tier 2: several definitions and nothing syntactic to choose between them (a method call on some receiver).
External: the name is not defined in the repository at all.
"""
import sys, pathlib, collections, re
import tree_sitter_rust
from tree_sitter import Language, Parser, Query, QueryCursor
L = Language(tree_sitter_rust.language()); P = Parser(L)
QD = Query(L, "[(function_item name: (identifier) @n) (function_signature_item name: (identifier) @n)]")
QC = Query(L, "(call_expression function: (_) @callee)")
def base(t):
    t = re.sub(r'<.*', '', t.strip()); t = t.split('::')[-1]; return t.lstrip('&').strip()
def owner_of(node, src):
    p = node.parent
    while p is not None:
        if p.type == 'impl_item':
            ty = p.child_by_field_name('type'); return base(src[ty.start_byte:ty.end_byte].decode(errors='replace')) if ty else None
        if p.type == 'trait_item':
            nm = p.child_by_field_name('name'); return src[nm.start_byte:nm.end_byte].decode(errors='replace') if nm else None
        p = p.parent
    return None
def trait_of(node, src):
    p = node.parent
    while p is not None:
        if p.type == 'impl_item':
            tr = p.child_by_field_name('trait'); return base(src[tr.start_byte:tr.end_byte].decode(errors='replace')) if tr else None
        p = p.parent
    return None
repo = pathlib.Path(sys.argv[1])
files = [f for f in repo.rglob('*.rs') if '/target/' not in str(f)]
defs = collections.Counter(); owned = collections.Counter(); trees = []
for f in files:
    src = f.read_bytes(); tree = P.parse(src); trees.append((src, tree))
    for n in QueryCursor(QD).captures(tree.root_node).get('n', []):
        name = src[n.start_byte:n.end_byte].decode(errors='replace'); defs[name] += 1
        o = owner_of(n.parent, src)
        owned[(o, name)] += 1
        t = trait_of(n.parent, src)
        if t: owned[(t, name)] += 1          # Trait::f(...) also names it
c = collections.Counter()
for src, tree in trees:
    for cal in QueryCursor(QC).captures(tree.root_node).get('callee', []):
        n = cal
        if n.type == 'generic_function': n = n.child_by_field_name('function')
        if n is None: continue
        if n.type == 'identifier': form, name, own = 'free', src[n.start_byte:n.end_byte].decode(errors='replace'), None
        elif n.type == 'scoped_identifier':
            nm = n.child_by_field_name('name'); pa = n.child_by_field_name('path')
            if nm is None: continue
            name = src[nm.start_byte:nm.end_byte].decode(errors='replace'); form = 'path'
            own = base(src[pa.start_byte:pa.end_byte].decode(errors='replace')) if pa else None
            if own == 'Self': own = owner_of(n, src)
        elif n.type == 'field_expression':
            nm = n.child_by_field_name('field'); va = n.child_by_field_name('value')
            if nm is None: continue
            name = src[nm.start_byte:nm.end_byte].decode(errors='replace'); form = 'method'
            own = owner_of(n, src) if va is not None and va.type == 'self' else None
        else: continue
        k = defs.get(name, 0)
        if k == 0: tier = 'external'
        elif k == 1: tier = 'tier0 unique name'
        elif own is not None and owned.get((own, name), 0) == 1: tier = 'tier1 owner named'
        else: tier = 'tier2 needs types'
        c[(form, tier)] += 1
tot = sum(c.values()); inrepo = sum(v for (f, t), v in c.items() if t != 'external')
print(repo.name, 'files', len(files), 'functions', sum(defs.values()), 'distinct names', len(defs), 'names defined once', sum(1 for v in defs.values() if v == 1))
print(' call sites', tot, '| callee name defined in the repository', inrepo, f'({100*inrepo/tot:.0f} %)')
for tier in ('tier0 unique name', 'tier1 owner named', 'tier2 needs types'):
    v = sum(x for (f, t), x in c.items() if t == tier)
    parts = ', '.join(f"{f} {c[(f, tier)]}" for f in ('free', 'path', 'method'))
    print(f'  {tier:18} {v:>7} {100*v/inrepo:5.1f} % of in-repo   ({parts})')
ext = {f: c[(f, 'external')] for f in ('free', 'path', 'method')}; print('  external', ext)
m0 = c[('method', 'tier0 unique name')]; print(f'  of tier 0, method calls (a std or dependency method of the same name would be a false match): {m0} = {100*m0/inrepo:.1f} % of in-repo')
