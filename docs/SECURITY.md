# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

**DO NOT** open a public GitHub issue for security vulnerabilities.

Please report security issues via email to: **security@custombrowser.dev** (placeholder)

You should receive a response within 48 hours. If the issue is confirmed,
we will release a patch as soon as possible depending on complexity.

## Security Architecture

Custom Browser employs multiple layers of defense:

1. **Process Isolation**: Each tab runs in a separate sandboxed renderer process
2. **Site Isolation**: Different origins run in different processes
3. **Tracker Blocking**: Built-in tracker and ad blocking (EasyList-compatible)
4. **CSP Enforcement**: Content Security Policy headers are enforced
5. **HSTS**: HTTP Strict Transport Security with preload list
6. **Encrypted Storage**: All local data encrypted at rest
7. **HTTPS-First**: Default to HTTPS when available

## Responsible Disclosure

We follow a coordinated disclosure process:

1. Reporter submits vulnerability privately
2. We acknowledge within 48 hours
3. We investigate and develop a fix
4. We release the fix and publish an advisory
5. Credit is given to the reporter (unless anonymity is requested)

## Scope

- The browser engine (Rust crates)
- The Qt6 GUI layer
- The IPC protocol between processes
- Network protocol implementations
- Data storage and encryption

## Out of Scope

- Issues in third-party dependencies (report upstream)
- Social engineering attacks
- Physical access attacks
- Denial of service via resource exhaustion (these are tracked as performance issues)
