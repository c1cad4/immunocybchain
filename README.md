[**◈ C1CAD4**](https://github.com/c1cad4)　/　`IDENTITY`　/　`RUST`

# immunocybchain

**Detect a repeated message within a bounded window.**

The demo claims the same message twice in a 1,024-entry `ReplayWindow`. The second claim should fail. Verify signatures separately before trusting the sender.

```sh
cargo test --locked
cargo run --locked --example demo
```

---

[Demo](examples/demo.rs) · [Source](src/) · [Integration](docs/ECOSYSTEM.md) · [License](LICENSE)
