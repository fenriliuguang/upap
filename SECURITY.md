# Security

## Reporting

Report a vulnerability privately to the repository owner. Do not open a public issue for an unfixed security problem.

Include:

- The affected version or commit
- The protocol message, host, or adapter involved
- Steps to reproduce
- The impact you observed

## Scope

The reference runtime binds to localhost by default:

- Protocol: `ws://127.0.0.1:18765/upap/v1`
- Inspector: `http://127.0.0.1:18766/`

v1 has no authentication. Treat a reachable UPAP port as local control of the puppet. Do not expose the default ports to an untrusted network.

This repository does not ship secrets. Do not commit tokens, model licenses, or Cubism SDK files.

## Supported versions

Security fixes target the current `main` branch and the latest tagged reference implementation.
