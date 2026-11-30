"""Reference prototype of gx's structure commands driven by a language table, for TypeScript, JavaScript and C#.

It ports, in Python, what `gx` does for Rust (symbols, tags, conditions and guards, and the output of
`outline`, `def`, `show <name>`, `search`, `callers` and `impls`) and reads the per-language part from a table.
A small Rust table is included to check the port against the real tool on the Rust fixtures. The spec's
examples for the other languages are this program's output.

    python3 proto.py <command> [args...]      run from the directory the paths are relative to
"""
import os, re, sys, pathlib
import tree_sitter, tree_sitter_rust, tree_sitter_typescript, tree_sitter_c_sharp

G = {'rust': tree_sitter.Language(tree_sitter_rust.language()), 'ts': tree_sitter.Language(tree_sitter_typescript.language_typescript()),
     'tsx': tree_sitter.Language(tree_sitter_typescript.language_tsx()), 'cs': tree_sitter.Language(tree_sitter_c_sharp.language())}
EXT = {'.rs': ('rust', 'Rust'), '.ts': ('ts', 'TypeScript'), '.mts': ('ts', 'TypeScript'), '.cts': ('ts', 'TypeScript'), '.tsx': ('tsx', 'TypeScript'),
       '.js': ('ts', 'JavaScript'), '.mjs': ('ts', 'JavaScript'), '.cjs': ('ts', 'JavaScript'), '.jsx': ('tsx', 'JavaScript'), '.cs': ('cs', 'C#')}
ORDER = ['def', 'impl', 'call', 'ref', 'use', 'comment', 'string', 'text']

def T(n, src): return src[n.start_byte:n.end_byte].decode(errors='replace')
def field(n, f): return n.child_by_field_name(f)
def name_of(n, src):
    x = field(n, 'name'); return T(x, src) if x is not None else None
def one_line(s): return ' '.join(s.split())
def clip(s, n): return s if len(s) <= n else s[:n-1] + '…'
def cut(s, width=240): return s if len(s) <= width else f'{s[:width]} …(+{len(s) - width} chars)'

# ---------------------------------------------------------------- language tables
TS_FUNC_VALUE = {'arrow_function', 'function_expression', 'generator_function'}
TS_WRAP = {'export_statement', 'lexical_declaration', 'variable_declaration', 'ambient_declaration'}

def ts_top_level(n):
    p = n.parent
    while p is not None and p.type in TS_WRAP: p = p.parent
    if p is None: return False
    if p.type == 'program': return True
    return p.type == 'statement_block' and p.parent is not None and p.parent.type in ('internal_module', 'module')

def ts_sym(n, src):
    """(label, name, is_fn) or None."""
    k = n.type; nm = name_of(n, src)
    if k in ('class_declaration', 'abstract_class_declaration') and nm: return f'class {nm}', nm, False
    if k == 'interface_declaration' and nm: return f'interface {nm}', nm, False
    if k == 'enum_declaration' and nm: return f'enum {nm}', nm, False
    if k == 'type_alias_declaration' and nm: return f'type {nm}', nm, False
    if k in ('internal_module', 'module') and nm: return f'namespace {nm}', nm, False
    if k in ('function_declaration', 'generator_function_declaration', 'function_signature') and nm: return f'function {nm}', nm, True
    if k in ('method_definition', 'method_signature', 'abstract_method_signature') and nm:
        if nm == 'constructor':
            owner = n.parent.parent if n.parent is not None else None
            return 'constructor', (name_of(owner, src) if owner is not None and name_of(owner, src) else 'constructor'), True
        acc = [c.type for c in n.children if c.type in ('get', 'set')]
        return (f'{acc[0]} {nm}' if acc else f'method {nm}'), nm, True
    if k == 'public_field_definition' and nm:
        v = field(n, 'value')
        if v is not None and v.type in TS_FUNC_VALUE: return f'method {nm}', nm, True
        return None
    if k == 'variable_declarator':
        x = field(n, 'name')
        if x is None or x.type != 'identifier' or not ts_top_level(n): return None
        v = field(n, 'value'); nm = T(x, src)
        if v is not None and v.type in TS_FUNC_VALUE: return f'function {nm}', nm, True
        kw = n.parent.children[0].type if n.parent is not None and n.parent.children else 'const'
        return f'{kw} {nm}', nm, False
    return None

def ts_span(n):
    """The node whose first and last lines are the symbol's: widened to its declaration statement and its export."""
    s = n
    if s.type == 'variable_declarator':
        p = s.parent
        if p is None or len([c for c in p.named_children if c.type == 'variable_declarator']) != 1: return s
        s = p
    while s.parent is not None and s.parent.type in ('export_statement', 'ambient_declaration'): s = s.parent
    return s

def ts_body(n):
    b = field(n, 'body')
    if b is None and n.type in ('variable_declarator', 'public_field_definition'):
        v = field(n, 'value'); b = field(v, 'body') if v is not None and v.type in TS_FUNC_VALUE else None
    return b

CS_KINDS = {'class_declaration': 'class', 'struct_declaration': 'struct', 'record_declaration': 'record', 'interface_declaration': 'interface',
            'enum_declaration': 'enum', 'delegate_declaration': 'delegate', 'method_declaration': 'method', 'local_function_statement': 'function',
            'property_declaration': 'property', 'event_declaration': 'event'}
CS_FN = {'method_declaration', 'local_function_statement', 'constructor_declaration', 'destructor_declaration', 'operator_declaration', 'conversion_operator_declaration'}
def cs_sym(n, src):
    k = n.type; nm = name_of(n, src)
    if k in CS_KINDS and nm: return f'{CS_KINDS[k]} {nm}', nm, k in CS_FN
    if k == 'constructor_declaration' and nm: return 'constructor', nm, True
    if k == 'destructor_declaration' and nm: return 'destructor', nm, True
    if k == 'operator_declaration':
        op = field(n, 'operator'); o = T(op, src) if op is not None else '?'
        return f'operator {o}', f'operator {o}', True
    if k == 'conversion_operator_declaration':
        t = field(n, 'type'); o = T(t, src) if t is not None else '?'
        return f'operator {o}', f'operator {o}', True
    if k == 'indexer_declaration': return 'indexer', 'this', False
    return None
CS_TEST_ATTR = {'Fact', 'Theory', 'Test', 'TestMethod', 'TestCase', 'TestClass', 'TestFixture'}
def cs_test_attr(n, src):
    for c in n.children:
        if c.type == 'attribute_list':
            for a in c.named_children:
                if a.type == 'attribute' and (name_of(a, src) or '').split('.')[-1].removesuffix('Attribute') in CS_TEST_ATTR: return True
    return False

RS_KINDS = ['function_item', 'function_signature_item', 'impl_item', 'struct_item', 'enum_item', 'union_item', 'trait_item', 'mod_item', 'macro_definition', 'const_item', 'static_item', 'type_item']
def rs_sym(n, src):
    k = n.type
    if k not in RS_KINDS: return None
    if k == 'impl_item':
        ty = field(n, 'type'); tr = field(n, 'trait'); tp = field(n, 'type_parameters')
        if ty is None: return None
        tps = T(tp, src) if tp is not None else ''
        tyname = re.sub(r'<.*', '', T(ty, src)).split('::')[-1]
        return (f'impl{tps} {T(tr, src)} for {T(ty, src)}' if tr is not None else f'impl{tps} {T(ty, src)}'), tyname, False
    nm = name_of(n, src)
    if nm is None: return None
    word = {'function_item': 'fn', 'function_signature_item': 'fn', 'struct_item': 'struct', 'enum_item': 'enum', 'union_item': 'union', 'trait_item': 'trait',
            'mod_item': 'mod', 'macro_definition': 'macro', 'const_item': 'const', 'static_item': 'static', 'type_item': 'type'}[k]
    return f'{word} {nm}', nm, k in ('function_item', 'function_signature_item')
def rs_test_attr(n, src):
    p = n.prev_sibling
    while p is not None and p.type in ('attribute_item', 'line_comment', 'block_comment'):
        if p.type == 'attribute_item' and re.search(r'\btest\b', T(p, src)): return True
        p = p.prev_sibling
    return False

# what stops the walk towards the enclosing function, conditions, loops, exits
FLOW = {
 'rust': dict(fn={'function_item', 'closure_expression'}, loops={'for_expression', 'while_expression', 'loop_expression'}, switch=set(),
              exits={'return_expression': 'returns', 'break_expression': 'breaks', 'continue_expression': 'continues'}, block={'block'}),
 'ts': dict(fn={'function_declaration', 'generator_function_declaration', 'method_definition', 'arrow_function', 'function_expression', 'generator_function'},
            loops={'for_statement', 'for_in_statement', 'while_statement', 'do_statement'}, switch={'switch_statement'},
            exits={'return_statement': 'returns', 'throw_statement': 'throws', 'break_statement': 'breaks', 'continue_statement': 'continues'}, block={'statement_block'}),
 'cs': dict(fn={'method_declaration', 'constructor_declaration', 'destructor_declaration', 'operator_declaration', 'conversion_operator_declaration', 'local_function_statement',
                'lambda_expression', 'anonymous_method_expression', 'accessor_declaration'},
            loops={'for_statement', 'foreach_statement', 'while_statement', 'do_statement'}, switch={'switch_statement'},
            exits={'return_statement': 'returns', 'throw_statement': 'throws', 'break_statement': 'breaks', 'continue_statement': 'continues'}, block={'block'}),
}
FLOW['tsx'] = FLOW['ts']

class Sym:
    pass

class File:
    def __init__(self, path, test_dir=None):
        self.path = path; self.src = pathlib.Path(path).read_bytes(); self.text = self.src.decode(errors='replace')
        self.lines = self.text.split('\n')
        if self.lines and self.lines[-1] == '': self.lines.pop()
        ext = pathlib.Path(path).suffix
        self.gram, self.lang = EXT.get(ext, (None, None))
        self.file_test = is_test_file(path, self.lang)
        self.tree = tree_sitter.Parser(G[self.gram]).parse(self.src) if self.gram else None
        self.syms = []
        if self.tree is not None: self.collect(self.tree.root_node, '', 0, self.file_test, None)
    def collect(self, node, path, depth, test, parent):
        for ch in node.children:
            r = (rs_sym if self.gram == 'rust' else cs_sym if self.gram == 'cs' else ts_sym)(ch, self.src)
            if r:
                label, name, is_fn = r
                s = Sym(); s.node = ch; s.kind = ch.type; s.label = label; s.name = name; s.is_fn = is_fn; s.depth = depth; s.parent = parent
                s.path = label if not path else f'{path} > {label}'
                span = ts_span(ch) if self.gram in ('ts', 'tsx') else ch
                first = span
                if self.gram in ('ts', 'tsx'):
                    while first.prev_sibling is not None and first.prev_sibling.type == 'decorator': first = first.prev_sibling
                s.start_byte, s.end_byte = first.start_byte, span.end_byte
                s.start_line, s.end_line = first.start_point[0] + 1, span.end_point[0] + 1
                s.test = test or (cs_test_attr(ch, self.src) if self.gram == 'cs' else rs_test_attr(ch, self.src) if self.gram == 'rust' else False)
                b = ts_body(ch) if self.gram in ('ts', 'tsx') else field(ch, 'body')
                s.body_start = b.start_byte if b is not None and self.src[b.start_byte:b.start_byte+1] == b'{' else None
                s.sig_start = self.sig_start(span, ch)
                self.syms.append(s); me = len(self.syms) - 1
                self.collect(ch, s.path, depth + 1, s.test, me)
            else:
                self.collect(ch, path, depth, test, parent)
    def sig_start(self, span, decl):
        """The first child of the span that is not a decorator, an attribute list or a comment; when that child
        is the declaration itself, its first child that is not one of those."""
        skip = {'decorator', 'attribute_list', 'comment'}
        def first(n):
            for c in n.children:
                if c.type not in skip: return c
            return None
        c = first(span)
        while c is not None and c.start_byte <= decl.start_byte and c.end_byte >= decl.end_byte and c.children and any(x.type in skip for x in c.children):
            c = first(c)
        return c.start_byte if c is not None else span.start_byte
    def innermost(self, byte):
        best = None
        for i, s in enumerate(self.syms):
            if s.start_byte <= byte < s.end_byte and (best is None or self.syms[best].depth <= s.depth): best = i
        return best
    def signature(self, s):
        end = s.body_start if s.body_start is not None else s.end_byte
        sig = one_line(self.src[s.sig_start:end].decode(errors='replace'))
        if s.body_start is None and sig.endswith(';'): sig = sig[:-1].rstrip()
        return sig if len(sig) <= 200 else sig[:199] + '…'
    def line_of(self, byte): return self.src.count(b'\n', 0, byte) + 1
    def trimmed_line(self, line): return cut(self.lines[line - 1].strip()) if line <= len(self.lines) else ''

def is_test_file(path, lang):
    rel = pathlib.PurePath(path).parts[:-1]; name = pathlib.PurePath(path).name
    if any(d in ('tests', 'benches', 'examples') for d in rel): return True
    if lang in ('TypeScript', 'JavaScript'):
        return bool(re.search(r'\.(spec|test)\.[^.]+$', name)) or any(d in ('test', '__tests__', 'e2e') for d in rel)
    if lang == 'C#':
        return any(d.lower() == 'test' or d.endswith('Tests') or d.endswith('.Test') for d in rel)
    return False

def word_at(text, s, e):
    if s >= e or not re.fullmatch(r'[A-Za-z0-9_]+', text[s:e]): return None
    a = s
    while a > 0 and re.match(r'[A-Za-z0-9_]', text[a-1]): a -= 1
    z = e
    while z < len(text) and re.match(r'[A-Za-z0-9_]', text[z]): z += 1
    return text[a:z]
def similar_words(w, texts):
    counts = {}
    for t in texts:
        if w not in t: continue
        for line in t.split('\n'):
            if w not in line: continue
            for word in {x for x in re.findall(r'[A-Za-z0-9_]+', line) if x != w and (x.startswith(w) or x.endswith(w))}: counts[word] = counts.get(word, 0) + 1
    return counts
def words_line(label, counts):
    if not counts: return ''
    v = sorted(counts.items(), key=lambda kv: (-kv[1], kv[0])); parts = [f'{w} {n}' for w, n in v[:5]]
    if len(v) > 5: parts.append(f'+{len(v) - 5} more')
    return f'{label}: ' + ' · '.join(parts) + '\n'
def identifiers_line(matched, texts):
    if not matched: return ''
    if len(matched) == 1: return words_line('similar identifiers not matched', similar_words(next(iter(matched)), texts))
    return words_line('matched identifiers', matched)

# ---------------------------------------------------------------- tags
def classify(f, s, e):
    if f.tree is None: return 'text'
    node = f.tree.root_node.descendant_for_byte_range(s, e)
    if node is None: return 'ref'
    g = f.gram
    n = node
    while n is not None:
        k = n.type
        if g == 'rust':
            if k in ('line_comment', 'block_comment', 'doc_comment'): return 'comment'
            if k in ('string_literal', 'raw_string_literal', 'char_literal', 'string_content'): return 'string'
            if k in ('use_declaration', 'extern_crate_declaration'): return 'use'
        elif g == 'cs':
            if k == 'comment': return 'comment'
            if k == 'interpolation': break
            if k in ('string_literal', 'verbatim_string_literal', 'raw_string_literal', 'character_literal', 'interpolated_string_expression'): return 'string'
        else:
            if k == 'comment': return 'comment'
            if k == 'template_substitution': break
            if k in ('string', 'template_string', 'regex'): return 'string'
        n = n.parent
    n = node
    while n is not None:
        if g == 'cs' and n.type in ('using_directive', 'extern_alias_directive'): return 'use'
        if g in ('ts', 'tsx') and (n.type == 'import_statement' or (n.type == 'export_statement' and field(n, 'source') is not None)): return 'use'
        n = n.parent
    p = node.parent
    if p is not None:
        if g == 'rust':
            if p.type in ('function_item', 'function_signature_item', 'struct_item', 'enum_item', 'union_item', 'trait_item', 'mod_item', 'macro_definition', 'const_item',
                          'static_item', 'type_item', 'enum_variant', 'field_declaration') and field(p, 'name') == node: return 'def'
        elif g == 'cs':
            if field(p, 'name') == node and (p.type in CS_KINDS or p.type in ('constructor_declaration', 'destructor_declaration', 'enum_member_declaration')): return 'def'
            if p.type == 'variable_declarator' and field(p, 'name') == node and p.parent is not None and p.parent.parent is not None and p.parent.parent.type in ('field_declaration', 'event_field_declaration'): return 'def'
        else:
            if field(p, 'name') == node and p.type in ('class_declaration', 'abstract_class_declaration', 'interface_declaration', 'enum_declaration', 'type_alias_declaration',
                'internal_module', 'module', 'function_declaration', 'generator_function_declaration', 'function_signature', 'method_definition', 'method_signature',
                'abstract_method_signature', 'public_field_definition', 'property_signature', 'enum_assignment'): return 'def'
            if p.type == 'enum_body': return 'def'
            if p.type == 'variable_declarator' and field(p, 'name') == node and ts_top_level(p): return 'def'
    c = node; p = c.parent
    while p is not None:
        via = lambda fl: field(p, fl) == c
        k = p.type
        if g == 'rust':
            if k == 'call_expression': 
                if via('function'): return 'call'
                break
            if k == 'macro_invocation':
                if via('macro'): return 'call'
                break
            if (k == 'field_expression' and via('field')) or (k == 'scoped_identifier' and via('name')) or (k == 'generic_function' and via('function')): c = p; p = p.parent; continue
            break
        if g == 'cs':
            if k == 'invocation_expression':
                if via('function'): return 'call'
                break
            if k == 'object_creation_expression':
                if via('type'): return 'call'
                break
            if (k in ('member_access_expression', 'member_binding_expression', 'qualified_name') and via('name')) or (k == 'generic_name' and p.children and p.children[0] == c) \
               or (k == 'conditional_access_expression' and p.children and p.children[-1] == c): c = p; p = p.parent; continue
            break
        if k == 'call_expression':
            if via('function'): return 'call'
            break
        if k == 'new_expression':
            if via('constructor'): return 'call'
            break
        if (k == 'member_expression' and via('property')) or k == 'non_null_expression': c = p; p = p.parent; continue
        break
    n = node
    while n is not None:
        if g == 'rust' and n.type == 'impl_item':
            b = field(n, 'body')
            if b is not None and e <= b.start_byte: return 'impl'
            break
        if g == 'cs' and n.type == 'base_list': return 'impl'
        if g in ('ts', 'tsx') and n.type in ('class_heritage', 'extends_type_clause'): return 'impl'
        if n.type in FLOW[g]['block'] or n.type in ('class_body', 'declaration_list', 'interface_body', 'object_type'): break
        n = n.parent
    return 'ref'

# ---------------------------------------------------------------- conditions and guards
def keyword_line(n, kw):
    for c in n.children:
        if c.type == kw: return c.start_point[0] + 1
    return n.start_point[0] + 1
def first_exit(n, fl, in_loop, in_switch):
    k = n.type
    if k in fl['fn']: return None
    if k in fl['exits']:
        w = fl['exits'][k]
        if w in ('returns', 'throws'): return w
        if w == 'breaks' and not in_loop and not in_switch: return w
        if w == 'continues' and not in_loop: return w
    in_loop = in_loop or k in fl['loops']; in_switch = in_switch or k in fl['switch']
    for c in n.children:
        x = first_exit(c, fl, in_loop, in_switch)
        if x: return x
    return None
def context(f, s, e):
    fl = FLOW[f.gram]; g = f.gram
    hit = f.tree.root_node.descendant_for_byte_range(s, e)
    path = [hit]; cur = hit
    while cur.type not in fl['fn']:
        if cur.parent is None: return []
        cur = cur.parent; path.append(cur)
    if g == 'rust' and cur.type == 'closure_expression':
        p = cur.parent
        while p is not None and p.type != 'function_item': p = p.parent
        if p is None: return []
    out = []
    def cond(line): out.append((line, 'cond', f.trimmed_line(line)))
    for child, n in zip(path, path[1:]):
        via = lambda fld: field(n, fld) == child
        k = n.type
        if g == 'rust':
            if k == 'if_expression' and (via('consequence') or via('alternative')): cond(keyword_line(n, 'if'))
            elif k == 'else_clause' and child.is_named: cond(keyword_line(n, 'else'))
            elif k == 'match_arm':
                m = n.parent.parent if n.parent is not None else None
                if m is not None and m.type == 'match_expression': cond(keyword_line(m, 'match')); cond(n.start_point[0] + 1)
            elif k in fl['loops'] and via('body'): cond(n.start_point[0] + 1)
        elif g == 'cs':
            if k == 'if_statement' and via('consequence'): cond(keyword_line(n, 'if'))
            elif k == 'if_statement' and via('alternative'): cond(keyword_line(n, 'if')); cond(keyword_line(n, 'else'))
            elif k == 'switch_section' and n.parent is not None and n.parent.parent is not None and n.parent.parent.type == 'switch_statement':
                cond(keyword_line(n.parent.parent, 'switch')); cond(n.start_point[0] + 1)
            elif k == 'switch_expression_arm' and n.parent is not None and n.parent.type == 'switch_expression':
                cond(n.parent.start_point[0] + 1); cond(n.start_point[0] + 1)
            elif k in fl['loops'] and via('body'): cond(n.start_point[0] + 1)
            elif k == 'catch_clause' and via('body'): cond(n.start_point[0] + 1)
        else:
            if k == 'if_statement' and via('consequence'): cond(keyword_line(n, 'if'))
            elif k == 'else_clause' and child.is_named: cond(keyword_line(n.parent, 'if')) if n.parent is not None else None; cond(keyword_line(n, 'else'))
            elif k in ('switch_case', 'switch_default') and n.parent is not None and n.parent.parent is not None and n.parent.parent.type == 'switch_statement':
                cond(keyword_line(n.parent.parent, 'switch')); cond(n.start_point[0] + 1)
            elif k in fl['loops'] and via('body'): cond(n.start_point[0] + 1)
            elif k == 'catch_clause' and via('body'): cond(n.start_point[0] + 1)
        if k in fl['block']:
            for stmt in n.named_children:
                if stmt == child: break
                tag = first_exit(stmt, fl, False, False)
                if tag:
                    line = stmt.start_point[0] + 1
                    out.append((line, 'guard', f'{f.trimmed_line(line)}  ({tag})'))
    return out

# ---------------------------------------------------------------- files
SKIP_DIRS = {'.git', 'node_modules', 'target', 'bin', 'obj'}
def walk(paths):
    out = []
    for p in paths:
        p = pathlib.Path(p)
        if p.is_file(): out.append(str(p)); continue
        for r, ds, fs in os.walk(p):
            ds[:] = sorted(d for d in ds if d not in SKIP_DIRS and not d.startswith('.'))
            for x in sorted(fs): out.append(os.path.normpath(os.path.join(r, x)))
    return sorted(set(out))
CACHE = {}
def code_files(paths):
    key = tuple(paths or ['.'])
    if key not in CACHE: CACHE.clear(); CACHE[key] = [File(p) for p in walk(paths or ['.']) if pathlib.Path(p).suffix in EXT]
    return CACHE[key]
def lang_word(files):
    ls = {f.lang for f in files}
    return next(iter(ls)) if len(ls) == 1 else 'code' if ls else 'Rust'

# ---------------------------------------------------------------- commands
def row(nums, tag, text): return f'    {nums:>5}  {tag}\n' if text == '' else f'    {nums:>5}  {tag:<7} {text}\n'

def cmd_outline(args):
    out = ''
    for a in args:
        f = File(a); out += f'{a}  ({len(f.lines)} lines)\n'
        for s in f.syms:
            out += f'  {s.start_line:>5}-{s.end_line:<5} {"  " * s.depth}{clip(s.label, 110)}{"  (test)" if s.test and (s.depth == 0 or s.kind == "mod_item") else ""}\n'
    return out

def split_query(q):
    parts = re.split(r'::|\.', q); return (parts[-2] if len(parts) > 1 else None), parts[-1]
def find(files, q):
    owner, name = split_query(q); out = []
    for f in files:
        for s in f.syms:
            if s.name != name: continue
            if owner is not None:
                p = f.syms[s.parent] if s.parent is not None else None
                if p is None or p.name != owner: continue
            out.append((f, s))
    return out
def cmd_def(args):
    names = [a for a in args if not os.path.exists(a)]; paths = [a for a in args if os.path.exists(a)]
    files = code_files(paths); out = ''
    for q in names:
        found = find(files, q)
        if not found: out += f'def {q} — 0 definitions · searched {len(files)} {lang_word(files)} files\n'; continue
        out += f'def {q} — {len(found)} {"definition" if len(found) == 1 else "definitions"}\n'
        for f, s in found:
            out += f'  {f.path}:{s.start_line}-{s.end_line}  {clip(s.path, 110)}{"  (test)" if s.test else ""}\n      {f.signature(s)}\n'
    return out
def cmd_show(args):
    q = args[0]; files = code_files(args[1:]); out = ''
    for f, s in find(files, q):
        out += f'── {f.path}:{s.start_line}-{s.end_line}  {s.path}\n'
        w = len(str(s.end_line))
        for i in range(s.start_line, s.end_line + 1): out += f'{i:>{w}} {f.lines[i-1]}'.rstrip() + '\n'
    return out

class Hit: pass
def group_blocks(found, in_order):
    groups = []
    for f, hits in found:
        no_def = not any(h.kind == 'def' for h in hits); last = None
        for h in hits:
            if last is not None and groups[last]['sym'] == h.sym and groups[last]['test'] == h.test: groups[last]['hits'].append(h)
            else: groups.append(dict(f=f, sym=h.sym, hits=[h], test=h.test, no_def=no_def)); last = len(groups) - 1
    groups.sort(key=lambda g: (g['test'], g['no_def'], g['f'].path, g['hits'][0].line))
    out = ''; last_file = None
    for g in groups:
        f = g['f']
        if last_file != (f.path, g['test']):
            out += f.path + ('  (test/example file)' if f.file_test else '  (test code)' if g['test'] else '') + '\n'
        last_file = (f.path, g['test'])
        if g['sym'] is not None:
            s = f.syms[g['sym']]; out += f'  {clip(s.path, 110)}  [{s.start_line}-{s.end_line}]\n'
        else: out += '  (top level)\n'
        if in_order:
            rows = {}
            for h in g['hits']:
                for line, tag, text in h.why:
                    if line not in rows or tag == 'guard': rows[line] = (tag, text)
            for h in g['hits']: rows[h.line] = (h.kind, h.text)
            for line in sorted(rows): out += row(str(line), *rows[line])
        else:
            seen = []
            for h in g['hits']:
                for e in seen:
                    if e[0] == h.kind and e[1] == h.text: e[2].append(h.line); break
                else: seen.append((h.kind, h.text, [h.line]))
            for k, t, ls in seen: out += row(','.join(map(str, ls)), k, t)
    return out

def cmd_search(args):
    opts = {a for a in args if a.startswith('-')}; pos = [a for a in args if not a.startswith('-')]
    pat, paths = pos[0], pos[1:]
    rx = re.compile((r'\b(?:%s)\b' % pat) if '-w' in opts else pat)
    found = []; searched = 0; total = 0; tests = 0; kinds = {}; matched = {}; texts = []
    for p in walk(paths or ['.']):
        try: f = File(p)
        except Exception: continue
        searched += 1; per = {}; first = {}; texts.append(f.text)
        for m in rx.finditer(f.text):
            s = len(f.text[:m.start()].encode()); e = len(f.text[:m.end()].encode()); line = f.line_of(s)
            k = classify(f, s, max(e, s + 1))
            if line not in per or ORDER.index(k) < ORDER.index(per[line][0]): per[line] = (k, s, e)
            if line not in first: first[line] = (m.start(), m.end())
        hits = []
        for line in sorted(per):
            h = Hit(); h.line = line; h.kind, h.byte, h.end = per[line]; h.sym = f.innermost(h.byte) if f.tree is not None else None
            h.test = f.syms[h.sym].test if h.sym is not None else f.file_test; h.text = f.trimmed_line(line); h.why = []
            w = word_at(f.text, *first[line])
            if w: matched[w] = matched.get(w, 0) + 1
            hits.append(h); total += 1; tests += h.test; kinds[h.kind] = kinds.get(h.kind, 0) + 1
        if hits: found.append((f, hits))
    small = total <= 10 and '--brief' not in opts
    if small:
        for f, hits in found:
            if f.tree is None: continue
            for h in hits:
                t = f.src[h.byte:h.end]; lead = len(t) - len(t.lstrip()); st = h.byte + lead; en = st + len(t.strip())
                h.why = context(f, st, en if en > st else h.end)
    ks = ', '.join(f'{k} {kinds[k]}' for k in ORDER if k in kinds)
    out = f'/{pat}/ — {total} lines in {len(found)} files [{ks}] (in test/example code: {tests}) · searched {searched} files\n'
    out += identifiers_line(matched, texts)
    shown = lambda h: ('--all' in opts or small or h.kind not in ('comment', 'string')) and not ('--no-tests' in opts and h.test)
    hidden = {}
    for f, hits in found:
        for h in hits:
            if not shown(h): key = h.kind if h.kind in ('comment', 'string') and '--all' not in opts and not small else 'test'; hidden[key] = hidden.get(key, 0) + 1
    out += group_blocks([(f, [h for h in hits if shown(h)]) for f, hits in found if any(shown(h) for h in hits)], small)
    if hidden: out += 'not listed: ' + ', '.join(f'{n} {k}' for k, n in sorted(hidden.items())) + ' (--all, -k <kind> or drop --no-tests to list)\n'
    return out

def call_sites(files, name, why):
    rx = re.compile(r'\b%s\b' % re.escape(name)); out = []; refs_only = 0
    for f in files:
        per = {}
        for m in rx.finditer(f.text):
            s = len(f.text[:m.start()].encode()); e = len(f.text[:m.end()].encode()); line = f.line_of(s)
            ent = per.setdefault(line, [None, False]); k = classify(f, s, e)
            if k == 'call':
                if ent[0] is None: ent[0] = (s, e)
            elif k == 'ref': ent[1] = True
        hits = []
        for line in sorted(per):
            call, has_ref = per[line]
            if call is None: refs_only += has_ref; continue
            h = Hit(); h.line = line; h.kind = 'call'; h.byte = call[0]; h.sym = f.innermost(call[0]); h.test = f.syms[h.sym].test if h.sym is not None else f.file_test
            h.text = f.trimmed_line(line); h.why = context(f, *call) if why else []
            hits.append(h)
        if hits: out.append((f, hits))
    return out, refs_only
def count(n, one): return f'{n} {one}' if n == 1 else f'{n} {one}s'
def enclosing_fn(f, h):
    c = [s for s in f.syms if s.is_fn and s.start_byte <= h.byte < s.end_byte]
    if not c: return None
    s = max(c, key=lambda s: s.depth)
    return None if s.test else s.name
def cmd_callers(args):
    pos = [a for a in args if not a.startswith('-')]; query = pos[0]; _, name = split_query(query)
    files = code_files(pos[1:]); word = lang_word(files)
    sites, refs_only = call_sites(files, name, True)
    all_hits = [h for _, hs in sites for h in hs]; tests = sum(h.test for h in all_hits)
    nfiles = len(sites)
    out = f'callers of {query} — {count(len(all_hits), "call site")} in {count(nfiles, "file")} (in test/example code: {tests}) · searched {len(files)} {word} files\n'
    defs = [(f, s) for f in files for s in f.syms if s.is_fn and s.name == name]
    if not defs: out += f'  no function named {query} is defined in the searched files\n'
    for f, s in defs[:5]: out += f'  defined  {f.path}:{s.start_line}-{s.end_line}  {clip(s.path, 110)}\n'
    if len(defs) > 5: out += f'  … and {len(defs) - 5} more\n'
    if len(defs) > 1: out += f'  {len(defs)} functions are named {name}: receivers are not resolved, a call site may reach any of them\n'
    out += words_line('similar identifiers not matched', similar_words(name, [f.text for f in files]))
    out += group_blocks(sites, True)
    if refs_only: out += f'other uses of {name} that are not calls: {refs_only} (gx search -w {name} -k ref)\n'
    nexts = []
    for f, hs in sorted(sites, key=lambda x: x[0].path):
        for h in hs:
            g = enclosing_fn(f, h)
            if g and g not in nexts and g != name: nexts.append(g)
    order = []
    for g in [x for grp in [sorted(set(enclosing_fn(f, h) for h in hs) - {None}, key=lambda n: min(h.line for h in hs if enclosing_fn(f, h) == n)) for f, hs in sorted(sites, key=lambda x: x[0].path)] for x in grp]:
        if g not in order and g != name: order.append(g)
    for g in order:
        d = sum(1 for f in files for s in f.syms if s.is_fn and s.name == g)
        if d > 1: out += f'level 2 — {g} is not followed: {d} functions are named {g}\n'; continue
        s2, _ = call_sites(files, g, False); n = sum(len(hs) for _, hs in s2)
        if n == 0: out += f'level 2 — callers of {g} — no call site found\n'; continue
        out += f'level 2 — callers of {g} — {count(n, "call site")}\n' + group_blocks(s2, True)
    return out

HERITAGE = {'ts': ('class_heritage', 'extends_type_clause'), 'tsx': ('class_heritage', 'extends_type_clause'), 'cs': ('base_list',)}
ARGS = ('type_arguments', 'type_argument_list', 'argument_list', 'arguments')
def bases(f, s):
    """Names in the heritage of a type: the last identifier of each listed type, type arguments left out."""
    out = []
    def last_name(n):
        if n.type in ARGS: return None
        if n.type in ('identifier', 'type_identifier', 'property_identifier'): return T(n, f.src)
        r = None
        for c in n.children:
            x = last_name(c)
            if x: r = x
        return r
    def visit(n):
        for c in n.named_children:
            if c.type in ('extends_clause', 'implements_clause'): visit(c)
            elif c.type in ARGS: continue
            else:
                x = last_name(c)
                if x: out.append(x)
    for c in s.node.children:
        if c.type in HERITAGE.get(f.gram, ()): visit(c)
    return out
def methods(f, i, required):
    """Names of the function symbols directly inside symbol i, without (required) or with a body, in file order, once each.
    Constructors and destructors are left out."""
    out = []
    for s in f.syms:
        if s.parent == i and s.is_fn and s.label not in ('constructor', 'destructor') and (s.body_start is None) == required and s.name not in out: out.append(s.name)
    return out
def cmd_impls(args):
    pos = [a for a in args if not a.startswith('-')]; name = pos[0]; files = code_files(pos[1:]); out = ''; provided = []; required = []; subject = None
    for f in files:
        for i, s in enumerate(f.syms):
            if f.gram == 'rust': continue
            if s.name == name and s.kind in ('interface_declaration', 'class_declaration', 'abstract_class_declaration', 'record_declaration', 'struct_declaration'):
                out += f'{s.label}  {f.path}:{s.start_line}-{s.end_line}\n'
                required = methods(f, i, True); provided = methods(f, i, False); subject = s.label.split(' ')[0]
                out += f'  required: {", ".join(required) or "(none)"}\n  provided: {", ".join(provided) or "(none)"}\n'
    rows = []
    for f in files:
        if f.gram == 'rust': continue
        for i, s in enumerate(f.syms):
            if name in bases(f, s):
                own = [x.name for x in f.syms if x.parent == i and x.is_fn and x.label not in ('constructor', 'destructor')]
                own = [m for k, m in enumerate(own) if m not in own[:k]]
                ms = [m for m in own if m in provided or m in required] if subject else own
                inherits = [m for m in provided if m not in ms]
                total = len(provided) + len(required)
                long_def = len(ms) > 12 and len(ms) >= len(inherits); long_inh = len(inherits) > 12 and len(inherits) > len(ms)
                defines = '(none)' if not ms else (f'{len(ms)} methods' + (f' (all of the {subject or "trait"})' if total > 0 and len(ms) >= total else '')) if long_def else ', '.join(ms)
                r = f'  {f.path}:{s.start_line}-{s.end_line}  {clip(s.label, 120)}{"  (test)" if s.test else ""}\n      defines: {defines}'
                if provided:
                    inh = '(none)' if not inherits else f'{len(inherits)} provided methods (every one not listed in defines)' if long_inh else ', '.join(inherits)
                    r += f'\n      inherits default: {inh}'
                rows.append((s.test, r + '\n'))
    tests = sum(t for t, _ in rows)
    out += f'{len(rows)} impls of {name} ({len(rows) - tests} production, {tests} test) · searched {len(files)} {lang_word(files)} files\n'
    for _, r in sorted(rows, key=lambda x: x[0]): out += r
    return out

if __name__ == '__main__':
    cmd = sys.argv[1]; args = sys.argv[2:]
    sys.stdout.write({'outline': cmd_outline, 'def': cmd_def, 'show': cmd_show, 'search': cmd_search, 'callers': cmd_callers, 'impls': cmd_impls}[cmd](args))
