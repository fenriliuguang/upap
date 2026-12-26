# Contributing

Thanks for helping with UPAP.

## Before you change code

- Read the canonical spec: [`spec/upap-v1.md`](spec/upap-v1.md)
- Keep hosts backend-agnostic. Native names such as `ParamAngleX` or `Blink_L` belong in adapter mapping files.
- Do not add the Live2D Cubism SDK to this repository. See [`docs/live2d-license.md`](docs/live2d-license.md).

## Development

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

The TypeScript SDK lives in [`sdk/ts`](sdk/ts). The adapter SDK lives in [`sdk/adapter`](sdk/adapter). The software face renderer and wgpu textured VRM/glTF renderer live in [`crates/upap-render`](crates/upap-render). Optional Cubism Core loading lives in [`crates/upap-cubism`](crates/upap-cubism); do not add Cubism binaries to this repository. The browser inspector and native window are served by the desktop-pet host.

## Pull requests

- Describe the protocol or runtime behavior that changed.
- Add or update tests for negotiate, degrade, interrupt, derive, speech, or arbitration changes.
- Keep UPAP v1 compatible unless the spec version is intentionally bumped.
- Update [`docs/plan-status.md`](docs/plan-status.md) when a planned item moves between completed, partial, deferred, or out of scope.

## License

By contributing, you agree that your contribution is licensed under [Apache-2.0](LICENSE).
