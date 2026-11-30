# 0006 — Structure for TypeScript, JavaScript and C#

- Status: implemented
- Author: research lead (claude-fable-5-2)
- Date: 2026-11-30

## Problem

On a file that is not Rust, `gx` searches text and prints line ranges, and that is all. Every hit is tagged `text` under `(top level)`; `outline`, `def`, `show <name>`, `callers` and `impls` see nothing. A tool that replaces grep for agents has to give the same answers on the languages agents work in. This spec gives `gx` the structure of TypeScript, JavaScript and C#, and makes the next language a table to write, not a tool to change.

## Evidence

**What agents asked of `gx`** (311 commands of the gx condition, 561 parts, all runs): `show` 307 times (278 by line range, 18 by name), `search` 190, `callers` 21, `def` 13, `impls` 12, `outline` 4, `matches` 2. So the order of importance for a new language is: search with tags and enclosing symbols, show by name, callers, def, impls. `matches` stays as it is.

**Tried before built.** [`bench/analysis/languages/proto.py`](../../bench/analysis/languages/proto.py) is a Python port of what `gx` does for Rust, with the part that depends on the language taken out into a table. The implementer may read it; it reads no benchmark question.

- The port was checked against the real tool: with a Rust table it gives the same output, byte for byte, as `gx` on 36 of 39 commands over the three Rust fixtures (`outline`, `def`, `show`, `search`, `callers`). The three that differ are things the port leaves out: calls inside macro arguments, `impls` for Rust, and the message for a name that is not found.
- With the TypeScript and C# tables of this spec it read every such file of two repositories, angular (`packages/`, at `63fa515`) and jellyfin (at `ce2884c`): 7,808 files, 68,376 symbols, no failure. Of 400 TypeScript files sampled, 2 have a syntax error for the grammar; of 400 JavaScript files, 24 (generated test data).
- The examples of this spec are the output of that program on the fixture below.

## Principle

One description per language says which syntax nodes are symbols, how an occurrence of a name is tagged, what is test code, and what is a condition, a loop or an exit. The commands read that description and contain no node kind of any language. Rust becomes the first such description; its output does not change.

## Fixture

A new fixture, `gx/tests/fixtures/langs/`, with two small projects that say the same thing in two languages. Ten files, each ending with one newline; the acceptance tests check their SHA-256. Every example below is run with `gx/tests/fixtures/langs/` as the working directory.

`web/src/util.ts` (`f4d11b13200c75ac4add327d271e6280653558ac34d8ac4b03f78278f64c378f`):

```
export function log(message: string): void {
  console.log(message);
}

export function Sealed() {
  return (target: Function) => {
    Object.seal(target);
  };
}
```

`web/src/shapes.ts` (`c88ecfb0460998087fad634e28982951d51fbab2fbef0514c9022bf328498564`):

```
import { log, Sealed } from './util';

export interface Shape {
  area(): number;
  name(): string;
}

export enum Kind {
  Round = 'round',
  Square = 'square',
}

export type Sized = Shape & { size: number };

export abstract class Base implements Shape {
  abstract area(): number;

  name(): string {
    return 'shape';
  }
}

@Sealed()
export class Circle extends Base {
  constructor(private radius: number) {
    super();
  }

  area(): number {
    return Math.PI * this.radius ** 2;
  }

  get diameter(): number {
    return this.radius * 2;
  }
}

export const DEFAULT_RADIUS = 1;

export const makeCircle = (radius: number): Circle => {
  if (radius <= 0) {
    throw new Error('bad radius');
  }
  log('makeCircle');
  return new Circle(radius);
};

export function totalArea(shapes: Shape[]): number {
  let sum = 0;
  for (const s of shapes) {
    sum += s.area();
  }
  return sum;
}
```

`web/src/report.ts` (`0b416ac95c7bc0f235048aa3cb690e0a82895732efd117d5df8ce9df08bda3c6`):

```
import { Kind, Shape, makeCircle, totalArea } from './shapes';
import { log } from './util';

export class Report {
  private shapes: Shape[] = [];

  add(kind: Kind, size: number): void {
    if (size === 0) {
      return;
    }
    switch (kind) {
      case Kind.Round:
        this.shapes.push(makeCircle(size));
        break;
      default:
        log('unknown kind');
    }
  }

  print = (): void => {
    try {
      log(`total ${totalArea(this.shapes)}`);
    } catch (e) {
      log('failed');
    }
  };
}
```

`web/src/report.spec.ts` (`85c2753f9341e4214748110bf248317f950f2a26a0ee479601ed8a4ab1db0e0a`):

```
import { Report } from './report';
import { Kind } from './shapes';

describe('Report', () => {
  it('adds a circle', () => {
    const report = new Report();
    report.add(Kind.Round, 2);
  });
});
```

`web/src/legacy.js` (`3fab4aa571ad3d35cc137522ccc05d7542cece982bca3622c1ae70cd25aee355`):

```
// Old entry point: totalArea is called from here too.
const { totalArea } = require('./shapes');

function printTotal(shapes) {
  console.log('totalArea', totalArea(shapes));
}

module.exports = { printTotal };
```

`web/src/Badge.tsx` (`f4904f7904d5907fd33f1486b54411d63a9f21482de690cb4dd2b9fb69ea3314`):

```
import { Kind } from './shapes';

export function Badge(props: { kind: Kind }) {
  return <span className="badge">{props.kind}</span>;
}
```

`dotnet/Shapes/IShape.cs` (`3bb0d2e8f204035550c9ce884f88f2e9871943e740fbc3a4fe501b8d819f5c38`):

```
namespace Shapes;

public interface IShape
{
    double Area();

    string Describe()
    {
        return "shape";
    }
}
```

`dotnet/Shapes/Circle.cs` (`6c7f6204498d58c2840d783d6866eac397458b6122ed1bc9ea49505feb967370`):

```
using System;

namespace Shapes;

public enum Kind
{
    Round,
    Square,
}

public class Circle : IShape
{
    private readonly double _radius;

    public Circle(double radius)
    {
        _radius = radius;
    }

    public double Diameter => _radius * 2;

    public double Area()
    {
        return Math.PI * _radius * _radius;
    }
}

public record Square(double Side) : IShape
{
    public double Area() => Side * Side;
}
```

`dotnet/Shapes/Report.cs` (`de90e27054f7374de822e198a30fc935bb104fab95b85a5044ca0c02c0f1760f`):

```
using System;
using System.Collections.Generic;

namespace Shapes;

public class Report
{
    private readonly List<IShape> _shapes = new();

    [Obsolete("use a factory")]
    public void Register(Kind kind, double size)
    {
        if (size == 0)
        {
            return;
        }

        switch (kind)
        {
            case Kind.Round:
                _shapes.Add(new Circle(size));
                break;
            default:
                Log("unknown kind");
                break;
        }
    }

    public double Total()
    {
        double sum = 0;
        foreach (var shape in _shapes)
        {
            sum += shape.Area();
        }

        return sum;
    }

    private static void Log(string message)
    {
        Console.WriteLine(message);
    }
}
```

`dotnet/Shapes.Tests/ReportTests.cs` (`3b435300a87b062b0b00c51dcccf56290fc626bbaf0d0357656c7d959ddadb24`):

```
using Shapes;
using Xunit;

public class ReportTests
{
    [Fact]
    public void RegistersACircle()
    {
        var report = new Report();
        report.Register(Kind.Round, 2);
        Assert.Equal(12.566, report.Total(), 3);
    }
}
```

## Interface

### A. Languages

| Language | Extensions | Grammar |
|---|---|---|
| Rust | `.rs` | as today |
| TypeScript | `.ts` `.mts` `.cts` | `tree-sitter-typescript` 0.23.2, `LANGUAGE_TYPESCRIPT` |
| TypeScript | `.tsx` | the same crate, `LANGUAGE_TSX` |
| JavaScript | `.js` `.mjs` `.cjs` | `LANGUAGE_TYPESCRIPT` |
| JavaScript | `.jsx` | `LANGUAGE_TSX` |
| C# | `.cs` | `tree-sitter-c-sharp` 0.24.0 |

JavaScript is read with the TypeScript grammars and the TypeScript tables. A file with syntax errors is still read: the tree the grammar gives is used as it is.

Every command that reads Rust files today reads the files of all these languages: `def`, `show <name>`, `callers` and `impls` look in all of them, `outline` and `search` handle each file by its language. `matches` reads Rust files only, as today.

**The word in messages.** Where a message says `Rust files` today (`searched 3 Rust files`), the word is the language of the files read when they are all of one language (`Rust`, `TypeScript`, `JavaScript`, `C#`), and `code` when they are of several. With no file read, it is `Rust`, as today. `matches` always says `Rust`.

### B. Symbols

A symbol has a label (what `outline` prints), a name (what `def` looks for), and is or is not a function (what `callers` follows). As for Rust, a symbol found anywhere inside another is its child, whatever nodes lie between them, and its path is the labels from the outermost, joined with ` > `. A node whose name is missing is not a symbol.

**TypeScript and JavaScript.**

| Node | Label | Function |
|---|---|---|
| `class_declaration`, `abstract_class_declaration` | `class <name>` | |
| `interface_declaration` | `interface <name>` | |
| `enum_declaration` | `enum <name>` | |
| `type_alias_declaration` | `type <name>` | |
| `internal_module`, `module` | `namespace <name>` | |
| `function_declaration`, `generator_function_declaration`, `function_signature` | `function <name>` | yes |
| `method_definition`, `method_signature`, `abstract_method_signature` | see below | yes |
| `public_field_definition` whose value is a function | `method <name>` | yes |
| `variable_declarator` at top level, whose name is an identifier | see below | see below |

- A value "is a function" when it is an `arrow_function`, a `function_expression` or a `generator_function`.
- A method named `constructor` has the label `constructor`, and its name is the name of the class it is in. A method with a `get` or `set` keyword has the label `get <name>` or `set <name>`. Any other has `method <name>`.
- A `variable_declarator` is "at top level" when, going up from it through `lexical_declaration`, `variable_declaration`, `export_statement` and `ambient_declaration` nodes, the next node is the `program`, or a `statement_block` whose parent is an `internal_module` or a `module`. If its value is a function, the label is `function <name>` and it is a function. Otherwise the label is the first keyword of its declaration and the name (`const <name>`, `let <name>`, `var <name>`).

**The lines of a TypeScript symbol** are those of its node, widened in two steps: a `variable_declarator` that is the only one of its declaration takes the lines of that declaration; then, while the parent is an `export_statement` or an `ambient_declaration`, the lines of that parent. Last, the `decorator` nodes that directly precede that node among its siblings belong to the symbol: it begins at the first of them (the decorators of a method are siblings of the method, not children). So a symbol begins at its first decorator, or at its `export` keyword. The enclosing symbol of a position is found with these widened lines.

**C#.**

| Node | Label | Function |
|---|---|---|
| `class_declaration` | `class <name>` | |
| `struct_declaration` | `struct <name>` | |
| `record_declaration` | `record <name>` | |
| `interface_declaration` | `interface <name>` | |
| `enum_declaration` | `enum <name>` | |
| `delegate_declaration` | `delegate <name>` | |
| `method_declaration` | `method <name>` | yes |
| `local_function_statement` | `function <name>` | yes |
| `constructor_declaration` | `constructor` (the name is its `name` field, the class's name) | yes |
| `destructor_declaration` | `destructor` (the name is its `name` field) | yes |
| `operator_declaration` | `operator <text of its operator field>`; the name is the label | yes |
| `conversion_operator_declaration` | `operator <text of its type field>`; the name is the label | yes |
| `property_declaration` | `property <name>` | |
| `event_declaration` | `event <name>` | |
| `indexer_declaration` | `indexer`; the name is `this` | |

Namespaces are not symbols: one line of the file would be the parent of everything in it. The lines of a C# symbol are those of its node, attributes included.

**The body** of a symbol is the `body` field of its node, or for a variable or a field whose value is a function, the `body` field of that value. It counts as a body only when it begins with `{`.

**The signature** printed by `def` is, as for Rust, the text from the start of the symbol to its body, or to its end when it has no body, on one line, without a final `;` when there is no body, cut as today. For these languages it starts after the decorators and attributes: at the first child, that is not a `decorator`, an `attribute_list` or a `comment`, of the node the first two steps above give (for C#, of the symbol's node); and when that child is the declaration node itself, at the first child of the declaration that is not one of those.

Example: `gx outline web/src/shapes.ts`

```
web/src/shapes.ts  (54 lines)
      3-6     interface Shape
      4-4       method area
      5-5       method name
      8-11    enum Kind
     13-13    type Sized
     15-21    class Base
     16-16      method area
     18-20      method name
     23-36    class Circle
     25-27      constructor
     29-31      method area
     33-35      get diameter
     38-38    const DEFAULT_RADIUS
     40-46    function makeCircle
     48-54    function totalArea
```

Example: `gx outline dotnet/Shapes/Circle.cs dotnet/Shapes.Tests/ReportTests.cs`

```
dotnet/Shapes/Circle.cs  (31 lines)
      5-9     enum Kind
     11-26    class Circle
     15-18      constructor
     20-20      property Diameter
     22-25      method Area
     28-31    record Square
     30-30      method Area
dotnet/Shapes.Tests/ReportTests.cs  (13 lines)
      4-13    class ReportTests  (test)
      6-12      method RegistersACircle
```

Example: `gx def Circle`

```
def Circle — 4 definitions
  dotnet/Shapes/Circle.cs:11-26  class Circle
      public class Circle : IShape
  dotnet/Shapes/Circle.cs:15-18  class Circle > constructor
      public Circle(double radius)
  web/src/shapes.ts:23-36  class Circle
      export class Circle extends Base
  web/src/shapes.ts:25-27  class Circle > constructor
      constructor(private radius: number)
```

Example: `gx def makeCircle print Report.Total Diameter Shape.area`

```
def makeCircle — 1 definition
  web/src/shapes.ts:40-46  function makeCircle
      export const makeCircle = (radius: number): Circle =>
def print — 1 definition
  web/src/report.ts:20-26  class Report > method print
      print = (): void =>
def Report.Total — 1 definition
  dotnet/Shapes/Report.cs:29-38  class Report > method Total
      public double Total()
def Diameter — 1 definition
  dotnet/Shapes/Circle.cs:20-20  class Circle > property Diameter
      public double Diameter => _radius * 2
def Shape.area — 1 definition
  web/src/shapes.ts:4-4  interface Shape > method area
      area(): number
```

Example: `gx show makeCircle`

```
── web/src/shapes.ts:40-46  function makeCircle
40 export const makeCircle = (radius: number): Circle => {
41   if (radius <= 0) {
42     throw new Error('bad radius');
43   }
44   log('makeCircle');
45   return new Circle(radius);
46 };
```

### C. Tags

A hit is tagged from the smallest node that covers the match, as for Rust. The tests are made in this order; the first that holds gives the tag.

**TypeScript and JavaScript.**

1. `comment`: an ancestor (or the node) is a `comment`.
2. `string`: an ancestor is a `string`, a `template_string` or a `regex`, and no `template_substitution` lies between the node and that ancestor.
3. `use`: an ancestor is an `import_statement`, or an `export_statement` that has a `source` field.
4. `def`: the node is the `name` field of a node of the symbol table above (for a `variable_declarator`, only at top level), or of a `property_signature`, a `public_field_definition` or an `enum_assignment`; or its parent is an `enum_body`.
5. `call`: going up from the node through `member_expression` (when coming from its `property` field) and `non_null_expression`, the next node is a `call_expression` reached by its `function` field, or a `new_expression` reached by its `constructor` field.
6. `impl`: an ancestor is a `class_heritage` or an `extends_type_clause`, with no `statement_block`, `class_body`, `interface_body` or `object_type` between.
7. `ref`: anything else.

**C#.**

1. `comment`: an ancestor is a `comment`.
2. `string`: an ancestor is a `string_literal`, a `verbatim_string_literal`, a `raw_string_literal`, a `character_literal` or an `interpolated_string_expression`, and no `interpolation` lies between.
3. `use`: an ancestor is a `using_directive` or an `extern_alias_directive`.
4. `def`: the node is the `name` field of a node of the symbol table above, or of an `enum_member_declaration`; or of a `variable_declarator` whose grandparent is a `field_declaration` or an `event_field_declaration`.
5. `call`: going up from the node through `member_access_expression`, `member_binding_expression` and `qualified_name` (when coming from their `name` field), `generic_name` (when the node is its first child) and `conditional_access_expression` (when coming from its last child), the next node is an `invocation_expression` reached by its `function` field, or an `object_creation_expression` reached by its `type` field.
6. `impl`: an ancestor is a `base_list`, with no `block` or `declaration_list` between.
7. `ref`: anything else.

Local variables and parameters are `ref`, as in Rust. A decorator `@Sealed()` is a `call`; a C# attribute is a `ref`.

Example: `gx search totalArea web`

```
/totalArea/ — 6 lines in 3 files [def 1, call 2, ref 1, use 1, comment 1] (in test/example code: 0) · searched 6 files
web/src/shapes.ts
  function totalArea  [48-54]
       48  def     export function totalArea(shapes: Shape[]): number {
web/src/legacy.js
  (top level)
        1  comment // Old entry point: totalArea is called from here too.
        2  ref     const { totalArea } = require('./shapes');
  function printTotal  [4-6]
        5  call    console.log('totalArea', totalArea(shapes));
web/src/report.ts
  (top level)
        1  use     import { Kind, Shape, makeCircle, totalArea } from './shapes';
  class Report > method print  [20-26]
       22  call    log(`total ${totalArea(this.shapes)}`);
```

Example: `gx search Sealed web`

```
/Sealed/ — 3 lines in 2 files [def 1, call 1, use 1] (in test/example code: 0) · searched 6 files
web/src/util.ts
  function Sealed  [5-9]
        5  def     export function Sealed() {
web/src/shapes.ts
  (top level)
        1  use     import { log, Sealed } from './util';
  class Circle  [23-36]
       23  call    @Sealed()
```

Example: `gx search Area dotnet`

```
/Area/ — 4 lines in 3 files [def 3, call 1] (in test/example code: 0) · searched 4 files
dotnet/Shapes/Circle.cs
  class Circle > method Area  [22-25]
       22  def     public double Area()
  record Square > method Area  [30-30]
       30  def     public double Area() => Side * Side;
dotnet/Shapes/IShape.cs
  interface IShape > method Area  [5-5]
        5  def     double Area();
dotnet/Shapes/Report.cs
  class Report > method Total  [29-38]
       32  cond    foreach (var shape in _shapes)
       34  call    sum += shape.Area();
```

### D. Test code

Unchanged for Rust. For every language, a file under a directory named `tests`, `benches` or `examples` is a test file, as today. In addition:

- **TypeScript and JavaScript**: a file whose name has `.spec.` or `.test.` before its last extension (`report.spec.ts`), or that is under a directory named `test`, `__tests__` or `e2e`.
- **C#**: a file under a directory whose name is `test` (in any letter case) or ends with `Tests` or `.Test` (`Shapes.Tests`). And a symbol that carries an attribute named `Fact`, `Theory`, `Test`, `TestMethod`, `TestCase`, `TestClass` or `TestFixture` is test code, with everything in it, as a Rust function with `#[test]` is. The attribute's name is compared after dropping what precedes its last `.` and a final `Attribute`.

Directory names are those of the path as `gx` prints it.

Example: `gx search Kind dotnet --no-tests`

```
/Kind/ — 4 lines in 3 files [def 1, ref 3] (in test/example code: 1) · searched 4 files
dotnet/Shapes/Circle.cs
  enum Kind  [5-9]
        5  def     public enum Kind
dotnet/Shapes/Report.cs
  class Report > method Register  [10-27]
       11  ref     public void Register(Kind kind, double size)
       13  guard   if (size == 0)  (returns)
       18  cond    switch (kind)
       20  ref     case Kind.Round:
not listed: 1 test (--all, -k <kind> or drop --no-tests to list)
```

### E. Conditions and guards

`cond` and `guard` rows are found as for Rust: from the hit up to the function that encloses it, each condition or loop passed gives a `cond` row, and in each block passed, each earlier statement that contains an exit gives a `guard` row with the exit named.

| | TypeScript and JavaScript | C# |
|---|---|---|
| The walk stops at | `function_declaration`, `generator_function_declaration`, `method_definition`, `arrow_function`, `function_expression`, `generator_function` | `method_declaration`, `constructor_declaration`, `destructor_declaration`, `operator_declaration`, `conversion_operator_declaration`, `local_function_statement`, `lambda_expression`, `anonymous_method_expression`, `accessor_declaration` |
| `if`, from the `consequence` field | `if_statement`: the line of `if` | the same |
| `else` | from an `else_clause` (a named child of it): the line of the `if` and the line of `else` | `if_statement`, from the `alternative` field: the line of `if` and the line of `else` |
| A case | `switch_case` or `switch_default` of a `switch_statement`: the line of `switch` and the first line of the case | `switch_section` of a `switch_statement`: the same; `switch_expression_arm` of a `switch_expression`: the first line of the expression and the first line of the arm |
| A loop, from the `body` field | `for_statement`, `for_in_statement`, `while_statement`, `do_statement`: its first line | `for_statement`, `foreach_statement`, `while_statement`, `do_statement`: its first line |
| `catch`, from the `body` field | `catch_clause`: its first line | the same |
| A block | `statement_block` | `block` |
| Exits | `return_statement` (`returns`), `throw_statement` (`throws`), `break_statement` (`breaks`), `continue_statement` (`continues`) | the same node names |

An exit is looked for inside a statement without entering a node at which the walk stops. A `break` counts only outside any loop and any `switch_statement` met on the way down; a `continue` only outside any loop. Unlike Rust, where a closure is followed only inside a function, the walk here stops at the nearest function-like node and its rows are kept whether or not a named function encloses it.

Example: `gx callers makeCircle web`

```
callers of makeCircle — 1 call site in 1 file (in test/example code: 0) · searched 6 code files
  defined  web/src/shapes.ts:40-46  function makeCircle
web/src/report.ts
  class Report > method add  [7-18]
        8  guard   if (size === 0) {  (returns)
       11  cond    switch (kind) {
       12  cond    case Kind.Round:
       13  call    this.shapes.push(makeCircle(size));
level 2 — callers of add — 1 call site
web/src/report.spec.ts  (test/example file)
  (top level)
        7  call    report.add(Kind.Round, 2);
```

Example: `gx callers Area dotnet`

```
callers of Area — 1 call site in 1 file (in test/example code: 0) · searched 4 C# files
  defined  dotnet/Shapes/Circle.cs:22-25  class Circle > method Area
  defined  dotnet/Shapes/Circle.cs:30-30  record Square > method Area
  defined  dotnet/Shapes/IShape.cs:5-5  interface IShape > method Area
  3 functions are named Area: receivers are not resolved, a call site may reach any of them
dotnet/Shapes/Report.cs
  class Report > method Total  [29-38]
       32  cond    foreach (var shape in _shapes)
       34  call    sum += shape.Area();
level 2 — callers of Total — 1 call site
dotnet/Shapes.Tests/ReportTests.cs  (test/example file)
  class ReportTests > method RegistersACircle  [6-12]
       11  call    Assert.Equal(12.566, report.Total(), 3);
```

### F. The commands

`outline`, `def`, `show <name>`, `search` and `callers` do for these languages what they do for Rust, reading sections B to E. Three things are added.

**`Owner.name`.** In `def`, `show` and `callers`, a name may be written `Owner.name` as well as `Owner::name`; both mean the symbol `name` whose parent symbol is named `Owner`. An argument that is an existing file is a file, as today, before it is a name.

**`callers`.** The functions are the symbols marked "Function" in section B; the call sites are the occurrences tagged `call`. A class has no call site of its own; its constructor has the class's name, so `gx callers Circle` lists the `new Circle(…)` sites and names the constructor as the definition. As for Rust, receivers are not resolved: `x.log()` is a call of every function named `log`.

**`impls <Name>`** answers, for these languages, who implements an interface or extends a class.

- The subject is each symbol named `<Name>` that is an interface, a class (abstract or not), a struct or a record. For each, two lines as for a Rust trait: its label and place, then `required:` and `provided:`. Required are the names of its child symbols that are functions and have no body; provided, those that have one. Constructors and destructors are left out. Each name once, in file order.
- An implementer is a symbol whose heritage names `<Name>`. The heritage is, in TypeScript, the types listed in the `class_heritage` of a class (`extends` and `implements`) and in the `extends_type_clause` of an interface; in C#, the types of the `base_list`. A listed type is compared by its last identifier: `ns.Base<T>` is `Base`. Only what the declaration lists counts: a class that extends an implementer is not listed.
- For each implementer, as for a Rust impl: its place and label, then `defines:` with the names of its child functions (constructors and destructors left out) that are among the subject's required or provided names, in file order; all of them when no subject was found in the files read. Then `inherits default:` with the provided names it does not define, when the subject provides any.
- The count line and the order (production first) are as today. Rust traits and their impls are found as today, in the same answer.

Example: `gx impls Shape web`

```
interface Shape  web/src/shapes.ts:3-6
  required: area, name
  provided: (none)
1 impls of Shape (1 production, 0 test) · searched 6 code files
  web/src/shapes.ts:15-21  class Base
      defines: area, name
```

Example: `gx impls Base web`

```
class Base  web/src/shapes.ts:15-21
  required: area
  provided: name
1 impls of Base (1 production, 0 test) · searched 6 code files
  web/src/shapes.ts:23-36  class Circle
      defines: area
      inherits default: name
```

Example: `gx impls IShape dotnet`

```
interface IShape  dotnet/Shapes/IShape.cs:3-11
  required: Area
  provided: Describe
2 impls of IShape (2 production, 0 test) · searched 4 C# files
  dotnet/Shapes/Circle.cs:11-26  class Circle
      defines: Area
      inherits default: Describe
  dotnet/Shapes/Circle.cs:28-31  record Square
      defines: Area
      inherits default: Describe
```

### G. Two consequences for what exists

**The message of `outline` for a file of no known language** becomes `  no outline: structure is read from Rust, TypeScript, JavaScript and C# files only`.

**The `text` fixture holds a TypeScript file**, `app.ts`, which was text until now. Its golden files change, and only in what follows from this spec: the tags and the group lines of the rows of `app.ts`, the `cond` and `guard` rows that small answers gain, and the order of files where a file with a definition now comes first. List every golden file that changed in the implementation notes. For reference, in `gx/tests/fixtures/text/`:

`gx outline app.ts` prints

```
app.ts  (7 lines)
      1-7     class UserService
      2-4       method getUser
      6-6       method getUserLegacy
```

and `gx search getUser` prints

```
/getUser/ — 5 lines in 3 files [def 2, text 3] (in test/example code: 0) · searched 3 files
matched identifiers: getUser 3 · getUserLegacy 2
app.ts
  class UserService > method getUser  [2-4]
        2  def     getUser(id: number) {
  class UserService > method getUserLegacy  [6-6]
        6  def     getUserLegacy(id: number) { return null; }
conf/settings.json
  (top level)
        3  text    "getUser": true
notes.md
  (top level)
        3  text    Call getUser before render.
        4  text    TODO: remove getUserLegacy.
```

### H. A first word that is a file

Five batch parts of the runs were a bare `path:A-B` with no command (`gx show a.rs:1-9 + b.rs:20-40`). When the first word of a command, or of a part of a batch, is not a command and is an existing file, or `<existing file>:<A>-<B>`, the command is `show`. The `===` line of a batch shows the part with `show` in front.

Example: `gx web/src/util.ts:1-3 + def log`

```
=== show web/src/util.ts:1-3
── web/src/util.ts:1-3  lines 1-3
1 export function log(message: string): void {
2   console.log(message);
3 }
=== def log
def log — 1 definition
  web/src/util.ts:1-3  function log
      export function log(message: string): void
```

### I. Help

The help text becomes exactly this. The limit checked by the test is raised to 2,500 bytes.

```
gx — search and read code, for AI agents

SEARCH (any text file)                            gx search <regex> [path...]
  <regex> is an extended one: | is "or", \( is a parenthesis. One that is not
  valid, or finds nothing, is tried as grep's basic syntax (\| is "or"), then
  as a fixed string; a "note:" line says so.
  -i  -w  -F  -e <regex>     as in grep; -n -r -E -H -I are accepted, do nothing
  -A <n>  -B <n>  -C <n>     lines of context after, before, around each hit
  --include <glob>  --exclude <glob>  --exclude-dir <glob>     (repeatable)
  --not <regex>     drop hits whose line matches (replaces `| grep -v`)
  -v                lines that do not match
  -l                only the files, with their number of hits
  --plain           grep's own output, path:line:text, for pipelines
  -                 as a path: search standard input
  -k <tags>  --all  --why  --brief  --no-tests  --tests-only

READ                                              gx show <file> | <file>:120-160 | <name>
  A first word that is a file, with or without :A-B, means show.
LIST FILES, with line counts                      gx files [path...]

ASK ABOUT CODE (Rust, TypeScript, JavaScript, C#)
  Who calls a function, and when?                 gx callers <name> [--depth 1-4]
  Where is a name defined, with what signature?   gx def <name>...
  Who implements this trait or interface, or extends this class?   gx impls <Type>
  What breaks if an enum gets a new variant?      gx matches <Enum>   (Rust only)
  What is in a file?                              gx outline <file>...

Several commands in one call: gx <cmd> ... + <cmd> ...
<name> is a function, a type, or Type::function (Type.function is read the same).
Paths after a command narrow it.

OUTPUT
  Lines are numbered and tagged: def impl call ref use comment string text,
  ctx (context), cond (enclosing if/else/match/loop), guard (earlier return,
  break or continue). Hits are grouped by file and enclosing symbol. A search
  with at most 10 hit lines is printed in full. Headers say how many files were
  searched; "not listed" and "budget reached" lines say what was left out.
  A "note:" line says that a pattern or a path was not read as typed.
  --budget <bytes>   default 6000; show: 12000; def and --plain: none
  Finding nothing is not an error: exit status is 0. Usage errors exit with 2.
```

## Code organisation and tests

1. Work on branch `impl/0006-languages`.
2. One module per language holds everything of sections B to E for it; the commands hold no node kind. Rust is moved into such a module without changing any output. A fourth language must be addable by writing one module and adding its extensions to one list.
3. Dependencies: `tree-sitter-typescript = "0.23.2"` and `tree-sitter-c-sharp = "0.24.0"`. If either cannot be used with the `tree-sitter` crate of this repository, stop and report it.
4. Every example above is a golden test on the `langs` fixture, named `spec6_<something>`, and its golden file must equal the text given here.
5. No existing golden file may change, except `help.out` and its copies, and those of the `text` fixture as section G says. No golden file of the Rust fixtures (`mini`, `flow`, `many`, `reading`) may change. If one does, stop and report it.
6. Add tests, with input you write, for: a `.jsx` and a `.mts` file; a file with a syntax error (the symbols before the error are still found); `else` and `else if` in both languages; a C# `switch` expression; a `break` inside a `switch` that is not a guard; `callers` of a constructor in both languages; a decorator before `export` and one on a method (the method begins at its decorator); several variables in one declaration; a C# attribute that makes a symbol test code; `impls` of a name that is a Rust trait and a TypeScript interface in the same directory; `def Owner.name`; the word `code` in a message; section H alone and in a batch.
7. Update `gx/README.md`.

## Acceptance tests

- `cargo fmt --check`, `cargo build --release` and `cargo test` pass in `gx/` with no warning and nothing ignored.
- Every example above produces exactly the output shown.
- The ten fixture files have the SHA-256 values given.
- The research lead compares `gx outline` with the prototype on the 7,808 TypeScript, JavaScript and C# files of angular and jellyfin, and the tags of `gx search` with the prototype's on a sample of names.

## Out of scope

- `matches` for these languages. It was used twice in 561 parts, and what "breaks" when an enum gains a member is a different question in each language.
- Members that are not symbols: enum members, fields, properties of an interface. They are tagged `def` by `search` and not found by `def`.
- Test blocks (`describe`, `it`) as symbols; hits in a spec file are grouped under `(top level)` or under a function they are in.
- Angular templates: a method used only in a template, inline or in an `.html` file, has no call site that `gx` sees.
- `require(...)` in JavaScript is a `ref`, not a `use`; `module.exports.f = function` is not a symbol.
- Speed. Reading more languages means parsing more files; the next spec is about that.

## Open questions

None. If an example in this spec contradicts a rule in this spec, or a rule of this spec contradicts another, stop and report it; do not pick one.

## Implementation notes

Implemented on branch `impl/0006-languages` by claude-opus-5-5. The languages are `gx/src/lang/{rust,typescript,csharp}.rs` behind the `Syntax` trait of `gx/src/lang/mod.rs`; a new language is one module and one line in its `EXTENSIONS` list. The Rust node kinds of `matches` moved into `lang/rust.rs` too, so no command names a node kind. Both grammar crates load with `tree-sitter` 0.27.2. Every golden file of the examples was extracted from this spec's text by a script, not produced by the build; the ten fixture files were extracted the same way and match the SHA-256 values given.

### Points where the spec does not settle something, for a ruling

1. **`Owner.name`.** Section F says both forms mean "the symbol `name` whose parent symbol is named `Owner`". `Owner::name` already meant something wider for Rust (each earlier segment names an enclosing symbol, outer to inner, not necessarily adjacent; an `impl` also answers to its trait's name). To keep the Rust output unchanged, both forms keep that meaning, for every language. `.` now separates segments in Rust queries too.
2. **Section H against spec 0003, section C.** A segment whose first word is a file is `show` even after a segment of another command (`gx def log + web/src/util.ts:1-3` runs `show` for the second part), because H says "the command is show" without condition. H is read strictly: a file, or `<file>:<A>-<B>` with both numbers; `<file>:<A>` and a directory are not, and stay an unknown command when they come first.
3. **`defines:` when the subject has no function.** Section F filters `defines:` by the subject's names unless "no subject was found". The prototype filters unless the subject's lists are empty. I followed the spec: a subject found with no function gives `defines: (none)`.
4. **Long lists in `impls`.** "As for a Rust impl" was read as including the existing rule for more than 12 names (`defines: 26 methods`, `… (all of the trait)`, `N provided methods (every one not listed in defines)`), now applied to every language; the word `trait` then appears for interfaces and classes. The prototype lists every name. This is the only difference found with the prototype on the samples below.
5. **The last identifier of a listed type.** The prototype finds no name in `extends ns.Base` (the last part is a `property_identifier`) nor in C# `global::IThing` (`alias_qualified_name`). I followed the spec's rule (`ns.Base<T>` is `Base`) and take `Base` and `IThing`.
6. **A constructor in a class with no name** (a class expression): its name falls back to `constructor`, as in the prototype; the spec says "the name of the class".
7. **`required` and `provided` across languages.** When several subjects are found (a Rust trait and a TypeScript interface of the same name), `inherits default:` and the filter of `defines:` use the lists of the last one in file order, as `impls` did for several Rust traits. Rust impl rows keep listing all their functions, as today.
8. **Directories of a test path.** The language rules of section D (TypeScript `test`, `__tests__`, `e2e`; C# `test`, `*Tests`, `*.Test`) are applied to the directories of the path as printed. The rule for every language (`tests`, `benches`, `examples`) is applied as before, to every component of the path.
9. **The word in messages** is computed from the files loaded for the command (after `--include` and `--exclude`), not from those actually parsed.

### Existing tests that changed

Golden files:

- `help.out`, `spec2_g_help.out`, `spec4_l_help.out`, `spec5_f_help.out`: the help text of section I.
- `spec4_b_search_rn.out` (the same text as section G's `gx search getUser`), `spec4_e_search_not.out`: the rows of `app.ts` are tagged `def` and grouped under `class UserService > method getUser` / `getUserLegacy`, and the header counts change accordingly.
- `spec4_d_search_context.out`: the same, the `ctx` rows going with the group of their hit.
- `spec4_f_search_files_only.out`: the header's counts only.
- `spec4_k_outline_ts.out`: the outline of section G.

No `cond` or `guard` row appeared and no file order changed on the `text` fixture. No golden file of `mini`, `flow`, `many` or `reading` changed.

Assertions written in `tests/golden.rs` that this spec changes:

- `spec4_c_include_exclude`, `spec4_e_not_twice`, `spec4_k_head_one`: the counts and groups of `app.ts`, as above.
- `spec4_f_budget`: with `--budget 180`, the header is 7 bytes longer (`[def 2, text 3]` for `[text 5]`), so one file fewer fits: `app.ts  (2)` then `budget reached, 2 files not shown`.
- `spec5_e_outline_range_not_rust`: the message of section G.
- `help_is_under_2300_bytes` became `help_is_under_2500_bytes` (section I); the help is 2,364 bytes.
- `spec3_c_first_segment_needs_a_command`: its first segment was `src/store.rs:36-37`, which section H now runs as `show`. It now checks the same error with a word that is not a file (`load_all`).

### Limits noticed

- The Rust rule for files declared by `#[cfg(test)] mod x;` stays in `files.rs`: it reads files, not syntax, and applies to `.rs` files only.
- `search` now parses every TypeScript, JavaScript and C# file it finds a hit in; on angular's `packages/` (5,523 files) `gx outline` of every file takes about 5 s.
- Checked against `bench/analysis/languages/proto.py`: `gx outline` gives the same output, byte for byte, on all 5,523 TypeScript and JavaScript files under angular `packages/` (all eight extensions, `node_modules` left out) and all 2,292 `.cs` files of jellyfin, 7,815 files in all (the spec counts 7,808; I did not find which file set it used). `search -w`, `def`, `callers` and `impls` gave the same output on 14 sampled names, except for point 4.
- Rust output was compared with the `main` build on ripgrep, nushell, helix and zed (`search`, `--why`, `callers`, `def`, `impls`, `matches`, `show`, `outline`). The output is the same, except that on nushell the header says `searched 2016 code files` where it said `searched 2015 Rust files`: the repository holds one JavaScript or TypeScript file.

### After review

- Point 4: the long form of `defines:` is now `N methods (all of the <word>)`, where `<word>` is the first word of the subject's label (`trait`, `interface`, `class`, `struct`, `record`); Rust output is unchanged. Test: `spec6_f_long_defines_names_the_subject` (a TypeScript interface of 13 functions, all defined by one class).
- The test helpers `run_text` and `run_in` in `gx/tests/golden.rs` no longer panic when the child exits before reading its standard input: a `BrokenPipe` error on that write is tolerated, any other error still fails the test. `cargo test --release` then passed 20 runs out of 20 in a row, and 10 out of 10 with four CPU-bound processes running beside it.

## Review by the research lead

Accepted and merged on 2026-11-30. `cargo fmt --check`, the release build and the 185 tests pass with no warning and nothing ignored. The fifteen examples were reproduced byte for byte outside the implementer's tests, and the ten fixture files match their SHA-256. The spec did not contradict itself.

**Checked against the prototype on real code** ([`bench/analysis/languages/compare.py`](../../bench/analysis/languages/compare.py)), angular `packages/` and jellyfin:

| What | Compared | Identical |
|---|---|---|
| `gx outline`, every TypeScript, JavaScript and C# file | 7,808 files | 7,808 |
| The header of `gx search -w <word> <file>` (tags, test code), words and files drawn at random | 400 | 400 |
| `gx def`, `gx callers`, `gx impls` on names drawn at random in `packages/router`, `packages/core` and `Jellyfin.Api` | 480 answers | 480 |

Two programs written apart, one in Python by the author of the spec and one in Rust by its implementer, agree on all of it. That says the tables are implemented as written. It does not say the tables are right: both programs share them.

**Rust is unchanged.** The 311 commands the subjects of the earlier runs typed, run with the build of spec 0005 and with this one on helix, nushell and zed: 289 outputs identical; 20 differ only in the line that says how many files were searched (`2016 code files` where it said `2015 Rust files`: the repository holds a file of another language); 2 differ because hits in such files are now tagged as code and no longer as text.

**Rulings.** Points 1 to 3 and 5 to 9 are accepted as implemented and become the specified behaviour. Point 1 means that `Owner.name` and `Owner::name` keep the wider meaning `::` already had: any enclosing symbol, and for a Rust impl also its trait. On point 4 the implementer was asked for a change, made after review: a long list reads `13 methods (all of the interface)`, with the subject's own word, where it would have said `trait`.

**A defect in the tests, older than this spec, found and fixed.** The helper that feeds standard input to `gx` in the tests panicked when `gx` exited before reading it. One run of `cargo test` in six failed here under load, on a different test each time. The helper now tolerates that; ten runs in a row pass.

**Gaps seen on real code**, recorded for later:

- TypeScript overloads: each overload signature is a symbol, so a method with two signatures and a body counts as three functions of that name, and `callers` then warns about ambiguity that is not one.
- An interface that only declares properties (common in C#) shows `required: (none)`: members that are not functions are not listed.
- Member calls are matched by name, as in Rust: `console.log(…)` is a call of any function named `log`. In TypeScript this is noisier than in Rust.
