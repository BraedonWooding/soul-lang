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
enum Option<T> {
    None,
    Some(T)
}
```

## Performance Stats

### Lexer

Our lexer currently runs at ~56 MiB/s.
