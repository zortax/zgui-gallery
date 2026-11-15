# calc

A small calculator with a **hand-written** lexer and a Pratt parser.

## Usage

```sh
cargo run --release
```

Type an expression and press <kbd>Enter</kbd>:

| Input         | Output   |
|---------------|----------|
| `2 * (3 + 4)` | `= 14`   |
| `2 ^ 3 ^ 2`   | `= 512`  |
| `pi / 2`      | `= 1.57` |

> Exponents are right associative, as in mathematics.

- [x] numbers and identifiers
- [x] precedence climbing
- [ ] user-defined functions
