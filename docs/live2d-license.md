# Live2D licensing

This repository is Apache-2.0.

Live2D Cubism SDK and Cubism Core are separate products with their own licenses. UPAP does not redistribute Cubism. The Live2D adapter implements the Live2D control surface (standard parameter names and expression ids), a `CubismSink` trait, and a JSON sidecar.

When you supply a licensed Cubism Core library with `--cubism-core` or `UPAP_CUBISM_CORE`, `crates/upap-cubism` loads that library at runtime, opens the `.moc3` through Core, and draws the model. The Core binary, headers, and SDK stay outside this repository.

Users who connect a real Cubism runtime must comply with Live2D's license themselves.
