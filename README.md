# Custos

Custos is a local-first Mac application for seeing what is using disk space and which supported AI-agent files are present. It does not require an account. The current build inventories folders you choose. It does not move or delete files.

Product requirements, architecture, evidence, and the roadmap are in [docs/requirements.md](docs/requirements.md). That is the only requirements document.

## Test

```sh
swift test
```

## Build a local app

```sh
./packaging/macos/package-app.sh
open build/Custos.app
```

The script builds an unsigned release binary and applies a local ad-hoc signature so the bundle can open. It is not Developer ID signed, notarized, or ready to distribute. The deployment target is macOS 26. The tests and the local build have been run on macOS 27.2.1 on Apple silicon.
