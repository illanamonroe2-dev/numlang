# Volo

**Volo** is an experimental, numeric-opcode programming language built from scratch in **Rust**. It implements a complete execution pipeline—from lexical analysis and recursive-descent parsing (AST) to a tree-walking interpreter with CLI and interactive REPL support.

## Features (v0.3)

- **Numeric Opcodes:** Uses integer opcodes (`0`–`8`) instead of traditional keywords for statements
- **Data Types:** Supports 64-bit integers (`Int`), floating-point numbers (`Float`) with automatic type promotion, UTF-8 strings (`Str`), and dynamic/nested arrays (`Array`)
- **Array Operations:** Zero-based indexing (`arr[0]`), element and nested mutation (`0 arr[0] = 99`), concatenation (`+`), and built-in `len()`
- **Control Flow & Functions:** Supports `if`/`else`, `while` loops, user-defined functions with local scope, and recursion
- **CLI & REPL:** Execute `.vl` source files or run code interactively line-by-line

## Opcode Reference

Instead of traditional keywords, Volo uses numeric opcodes to start statements:

| Opcode | Description | Example |
| :--- | :--- | :--- |
| `0` | Assign variable or array element | `0 x = 3.14` / `0 arr[0] = 99` |
| `1` | Print expression to stdout | `1 ("Hasil: " + x)` |
| `2` | Conditional `if` block | `2 (x > 0) { ... }` |
| `3` | Optional `else` block (follows `2`) | `3 { ... }` |
| `4` | `while` loop | `4 (i < len(arr)) { ... }` |
| `5` | Read user input into variable | `5 nama` |
| `6` | Define function | `6 tambah(a, b) { ... }` |
| `7` | Return value from function | `7 (a + b)` |
| `8` | Call function as a statement | `8 greet("Volo")` |

## Built-in Functions

- `len(value)` — Returns the element count of an `Array` or character count of a `Str`.

## Quick Start

### Run a `.vl` File

```bash
cargo run -- examples/v03_demo.vl
```

### Start Interactive REPL

```bash
cargo run
```

### Run Unit Tests

```bash
cargo test
```

## Example (`examples/v03_demo.vl`)

```text
6 rata_rata(data) {
    0 total = 0.0
    0 i = 0
    0 jumlah = len(data)
    4 (i < jumlah) {
        0 total = total + data[i]
        0 i = i + 1
    }
    7 (total / jumlah)
}

0 nilai = [80, 92.5, 88, 95.5]
0 nilai[0] = 85.0
1 ("Rata-rata: " + rata_rata(nilai))
```