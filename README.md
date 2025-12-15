# bgpkit-parser-cbindings

```
cargo build --release
```

```
gcc c_tests/test.c -o test \
    -L./target/release -lbgpkit_parser_cbindings \
    -ldl -lpthread
```

```
cbindgen --crate bgpkit-parser-cbindings --output bgpkit_parser_cbindings.h
```