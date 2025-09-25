# Abusing Rust's type system

My playground to abuse the Rust's type system into doing magic

- type-level UInt (by hand and by the `type_operators` crate)
- my `generic_array`
- array to store types
- my badly-made ski calculus interpreter in Rust's type system

idk, maybe someone is going to make Doom run in the Rust's type system lol (probably not me)

## Next-generation trait solver

Turns out, the next-generation trait solver significantly reduces the compile time and memory usage on this project (more than 5x). You should enable this whenever possible.

### Windows
```
set RUSTFLAGS=-Znext-solver
cargo +nightly run
```

### Linux
```
RUSTFLAGS="-Znext-solver" cargo +nightly run
```