# Volo

Volo is an experimental numeric-opcode programming language written in Rust. All control-flow keywords are replaced with integer opcodes (`0`–`8`), backed by a tree-walking interpreter, CLI inspection modes, and a WebAssembly browser playground.

**Try Volo in Browser:** `https://<illanamonroe2-dev>.github.io/volo/`

## Features (v0.3.0)

- **Data Types:** Integer (`i64`), Float (`f64`), String, and Array (with nested arrays and index mutation).
- **Operators:** Arithmetic (`+`, `-`, `*`, `/`, `%`), comparison (`==`, `!=`, `<`, `<=`, `>`, `>=`), and logical (`&&`, `||`, `!`) with short-circuit evaluation.
- **Functions & Recursion:** User-defined functions with parameters, return values, and recursive calls.
- **Built-in Functions:** `len`, `push`, `pop`, `int`, `float`, `str`.
- **CLI Inspection Modes:** `--tokens`, `--ast`, and `--explain` (translates numeric opcodes into readable pseudocode).
- **Web Playground (WASM):** Runs directly in the browser with `OUTPUT`, `EXPLAIN`, `TOKENS`, `AST`, and a `STDIN` queue for opcode `5`.

## Opcode Reference

| Opcode | Meaning | Example |
| :---: | :--- | :--- |
| `0` | Assign variable / array element | `0 x = 10` / `0 arr[0] = 99` |
| `1` | Print to output | `1 ("Hello " + name)` |
| `2` | If | `2 (x > 5) { ... }` |
| `3` | Else | `3 { ... }` |
| `4` | While loop | `4 (i < 10) { ... }` |
| `5` | Read input (stdin) | `5 name` |
| `6` | Function definition | `6 add(a, b) { ... }` |
| `7` | Return | `7 (a + b)` |
| `8` | Call function as statement | `8 push(arr, 42)` |

## Example Program

```text
6 average(data) {
    0 total = 0.0
    0 i = 0
    0 count = len(data)
    4 (i < count) {
        0 total = total + data[i]
        0 i = i + 1
    }
    7 (total / count)
}

0 scores = [80, 92.5, 88, 95.5]
8 push(scores, 100)
1 ("Data: " + scores)
1 ("Count: " + len(scores))
1 ("Average: " + average(scores))
