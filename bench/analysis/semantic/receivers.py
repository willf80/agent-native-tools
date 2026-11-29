"""Of the method calls that names alone cannot attribute, how many have a receiver whose type is written nearby?
(a) self            -> the enclosing impl's type
(b) a parameter     -> its declared type
(c) a local         -> `let x: T`, `let x = T::f(..)`, `let x = T { .. }`
(d) self.field      -> the field's declared type in the struct of the enclosing impl
A call counts as resolved only if that type has a function of that name in the repository.
"""
import sys, pathlib, collections, re
import tree_sitter_rust
from tree_sitter import Language, Parser, Query, QueryCursor
L = Language(tree_sitter_rust.language()); P = Parser(L)
QD = Query(L, "[(function_item name: (identifier) @n) (function_signature_item name: (identifier) @n)]")
QC = Query(L, "(call_expression function: (field_expression) @callee)")
QS = Query(L, "(struct_item name: (type_identifier) @s)")
WRAP = {'Box', 'Arc', 'Rc', 'Entity', 'WeakEntity', 'Model', 'View', 'Option', 'RefCell', 'Mutex', 'RwLock', 'Cow', 'Pin'}
def tybase(t):
    t = t.strip()
    for _ in range(4):
        t = re.sub(r"^(&\s*('\w+\s+)?(mut\s+)?|mut\s+|dyn\s+|impl\s+)", '', t).strip()
        m = re.match(r'^(?:[\w]+::)*(\w+)\s*<(.*)>$', t, re.S)
        if m and m.group(1) in WRAP: t = m.group(2).split(',')[0].strip(); continue
        break
    t = re.sub(r'<.*', '', t, flags=re.S).strip()
    return t.split('::')[-1]
def text(n, src): return src[n.start_byte:n.end_byte].decode(errors='replace')
def impl_type(node, src):
    p = node.parent
    while p is not None:
        if p.type == 'impl_item':
            ty = p.child_by_field_name('type'); return tybase(text(ty, src)) if ty else None
        if p.type == 'trait_item':
            nm = p.child_by_field_name('name'); return text(nm, src) if nm else None
        p = p.parent
    return None
def enclosing_fn(node):
    p = node.parent
    while p is not None and p.type != 'function_item': p = p.parent
    return p
repo = pathlib.Path(sys.argv[1]); files = [f for f in repo.rglob('*.rs') if '/target/' not in str(f)]
defs = collections.Counter(); owned = collections.Counter(); fields = {}; trees = []
for f in files:
    src = f.read_bytes(); tree = P.parse(src); trees.append((src, tree))
    for n in QueryCursor(QD).captures(tree.root_node).get('n', []):
        name = text(n, src); defs[name] += 1; owned[(impl_type(n.parent, src), name)] += 1
    for s in QueryCursor(QS).captures(tree.root_node).get('s', []):
        body = s.parent.child_by_field_name('body')
        if body is None: continue
        for fd in body.children:
            if fd.type == 'field_declaration':
                nm = fd.child_by_field_name('name'); ty = fd.child_by_field_name('type')
                if nm and ty: fields[(text(s, src), text(nm, src))] = tybase(text(ty, src))
fn_env = {}
def env_of(fn, src):
    if fn.id in fn_env: return fn_env[fn.id]
    env = {}
    ps = fn.child_by_field_name('parameters')
    if ps is not None:
        for p in ps.children:
            if p.type == 'parameter':
                pat = p.child_by_field_name('pattern'); ty = p.child_by_field_name('type')
                if pat is not None and ty is not None:
                    nm = text(pat, src).replace('mut ', '').strip()
                    if re.match(r'^\w+$', nm): env[nm] = tybase(text(ty, src))
    stack = [fn]
    while stack:
        n = stack.pop()
        if n.type == 'let_declaration':
            pat = n.child_by_field_name('pattern'); ty = n.child_by_field_name('type'); val = n.child_by_field_name('value')
            if pat is not None:
                nm = text(pat, src).replace('mut ', '').strip()
                if re.match(r'^\w+$', nm):
                    if ty is not None: env[nm] = tybase(text(ty, src))
                    elif val is not None:
                        v = val
                        if v.type == 'call_expression':
                            f = v.child_by_field_name('function')
                            if f is not None and f.type == 'scoped_identifier':
                                pa = f.child_by_field_name('path')
                                if pa is not None and re.match(r'^[A-Z]', text(pa, src).split('::')[-1]): env.setdefault(nm, tybase(text(pa, src)))
                        elif v.type == 'struct_expression':
                            nmn = v.child_by_field_name('name')
                            if nmn is not None: env.setdefault(nm, tybase(text(nmn, src)))
        if n.type in ('function_item', 'closure_expression') and n.id != fn.id: continue
        stack.extend(n.children)
    fn_env[fn.id] = env; return env
c = collections.Counter()
for src, tree in trees:
    fn_env.clear()
    for cal in QueryCursor(QC).captures(tree.root_node).get('callee', []):
        nm = cal.child_by_field_name('field'); va = cal.child_by_field_name('value')
        if nm is None or va is None: continue
        name = text(nm, src)
        if defs.get(name, 0) < 2: continue          # only the calls names cannot attribute
        c['all'] += 1; how = None; ty = None
        if va.type == 'self': how, ty = 'self', impl_type(cal, src)
        elif va.type == 'identifier':
            fn = enclosing_fn(cal)
            if fn is not None:
                ty = env_of(fn, src).get(text(va, src))
                if ty: how = 'parameter or local'
        elif va.type == 'field_expression' and va.child_by_field_name('value') is not None and va.child_by_field_name('value').type == 'self':
            it = impl_type(cal, src); fld = va.child_by_field_name('field')
            if it and fld is not None:
                ty = fields.get((it, text(fld, src)))
                if ty: how = 'self.field'
        if how and owned.get((ty, name), 0) >= 1: c['resolved: ' + how] += 1
        elif how: c['type found, no such method on it in the repository (std, dependency, trait, deref)'] += 1
        else: c['receiver is an expression: ' + va.type] += 1
print(repo.name, 'method calls with a shared name:', c['all'])
for k, v in c.most_common():
    if k != 'all' and v > c['all'] * 0.01: print(f'  {100*v/c["all"]:5.1f} %  {k}')
res = sum(v for k, v in c.items() if k.startswith('resolved')); print(f'  => resolved by a type written nearby: {100*res/c["all"]:.1f} %')
