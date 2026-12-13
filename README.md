# NumLang

**NumLang** is an experimental, numeric-opcode programming language built from scratch in **Rust**. It implements a complete execution pipeline—from lexical analysis and recursive-descent parsing (AST) to a tree-walking interpreter with CLI and interactive REPL support.

## Features (v0.2)

- **Data Types:** 64-bit integers (`i64`) and strings (`String`) with `+` concatenation
- **Operators:** Arithmetic (`+`, `-`, `*`, `/`, unary `-`) with proper operator precedence, plus comparison operators (`==`, `!=`, `<`, `<=`, `>`, `>=`)
- **Control Flow:** Conditional branching (`if` / `else`) and `while` loops
- **Functions:** Function definitions, parameters, local scoping, return values, and recursion
- **Interactive I/O:** Standard input reading with automatic integer/string type detection
- **Comments:** Single-line comments using `#`
- **CLI & REPL:** Execute `.num` source files or run code interactively line-by-line
- **Unit Testing:** Built-in test suite covering expressions, control flow, strings, recursion, and error handling

## Opcode Reference

Instead of traditional keywords, NumLang uses numeric opcodes to start statements:

| Opcode | Description | Example |
| :---: | :--- | :--- |
| `0` | Variable assignment | `0 x = 10` |
| `1` | Print expression | `1 ("Result: " + x)` |
| `2` | Conditional (`if`) | `2 (x > 5) { 1 (x) }` |
| `3` | Alternative branch (`else`, after `2`) | `3 { 1 (0) }` |
| `4` | Loop (`while`) | `4 (i < 5) { 0 i = i + 1 }` |
| `5` | Read keyboard input into variable | `5 name` |
| `6` | Function definition | `6 add(a, b) { 7 (a + b) }` |
| `7` | Return value from function | `7 (a + b)` |
| `8` | Call function as a statement | `8 greet("NumLang")` |

## Example

```text
# Recursive factorial in NumLang
6 factorial(n) {
    2 (n <= 1) {
        7 (1)
    }
    7 (n * factorial(n - 1))
}

1 ("5! = " + factorial(5))