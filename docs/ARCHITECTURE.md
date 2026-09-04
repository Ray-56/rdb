# Architecture

The final dependency flow is one-directional:

```text
CLI
 |
 v
Lexer -> Parser -> AST -> Compiler -> Program -> VM
                                      |          |
                                      v          v
                                   Catalog -> Cursor -> B-Tree Page
                                                       |
                                                       v
                                           Record Decoder -> Pager
                                                               |
                                                               v
                                                         SQLite file
```

## Components

- **Pager** owns file access, validates one-based page numbers, and returns one
  complete page at a time. It knows nothing about SQL or B-Trees.
- **B-Tree Page** validates page headers, cell pointers, table-interior cells,
  table-leaf cells, and overflow chains.
- **Record Decoder** converts a cell payload's serial types and bodies into
  shared `Value` instances. It knows neither table nor column names.
- **Catalog** maps `sqlite_schema` rows into schema objects, filters internal
  objects, and resolves user tables case-insensitively.
- **Lexer** produces offset-bearing tokens for the supported SQL subset.
- **Parser** turns those tokens into an AST and never accesses storage.
- **Compiler** resolves catalog metadata and deterministically emits bytecode;
  it never reads rows or runs instructions.
- **VM** owns the program counter, registers, and VM cursors. It does not parse
  SQL or parse raw pages.
- **Cursor** is the traversal boundary between the VM and table B-Trees. It
  stores page/cell positions and a bounded interior-page traversal stack, not a
  permanent mutable borrow of the Pager.
- **CLI** parses process arguments, routes dot commands or SQL, formats results,
  and maps errors to stdout, stderr, and exit codes. It does not parse pages or
  interpret opcodes.

`Value` is shared between record decoding, query results, and VM registers to
avoid cyclic module dependencies.
