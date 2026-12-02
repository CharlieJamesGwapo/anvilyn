# Basic inspection fixture

This project contains no credentials and needs no external service. From the ANVILYN repository root, try:

```sh
anvilyn --config examples/anvilyn.toml --json inspect
anvilyn --config examples/anvilyn.toml --json context
```

Both `examples/anvilyn.toml` and this directory's own `anvilyn.toml` resolve to this fixture root. The runtime creates private `.anvilyn/` audit state when invoked. The Rust sample is for manifest detection; ANVILYN does not compile or execute it during inspection.
