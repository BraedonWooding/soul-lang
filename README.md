# Soul-Lang

A simple compiler for playgrounding in.

## Some arbitrary syntax

```python
func fib(n: int) -> int {
    if (n <= 1) {
        return n;
    }

    return fib(n - 1) + fib(n - 2);
}

# Structs are just types
struct Record {
    # We are a unique GC'd like language, so this string is a struct
    # and while it's contents will be heap allocated it won't be.
    Name: String,
    Value: int,
}

# And of course ADTs
enum Option[T] {
    None,
    Some(T)
}
```

## Performance Stats

### Lexer

- Originally sat at ~56 MiB/s
- Got a ~8% win to ~60 MiB/s by swapping a dictionary for an unrolled struct of balancing state.
- Got a ~2% win to ~61.5 MiB/s by removing a log that was accidentally inserted
- Got a ~-2% loss to ~60 MiB/s due to introducing interning into the lexer, we only intern identifiers and the loss that we have here will be offset by a parser win when doing comparisons.

Our lexer currently runs at ~60 MiB/s.  In other words given an average line length of 80 characters we can parse around ~800,000 lines per second.  Acceptable for now, the flamegraph below shows the current lexer performance;

[Flamegraph](./flamegraph.svg)
> note: flamegraph taken on debug so it's not representative on release performance but is easier to investigate.

Areas to improve;
1. Operators are relatively expensive at 10%; we can probably get Rust to generate a hard coded search tree (i.e. nested if statements) easily enough.
2. We have a dictionary for our balancing state, it's probably much cheaper just to unroll that into some manual ints. -> **done** already, got us ~8% win.
3. Removing the concept of "peek", we are probably better loading the entire thing into memory so that we can don't have to push onto strings (which is not cheap since it requires reallocations).

Our lexing does slightly higher complexity than some other lexers since it forms compound operators and does number hint parsing (a hint indicates that it's likely to be able to be parsed directly as that kind without any more processing).
