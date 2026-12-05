# macOS packaging and distribution blockers

This folder builds a **local** app bundle. It does not produce a public or notarized release.

## What `package-app.sh` does

- Builds the universal (or host) release Rust core and the SwiftUI app
- Writes `build/Custos.app` with `Info.plist`
- Applies an **ad-hoc** signature (`codesign --sign -`) so the bundle can open on this Mac

## What it does not do

- Developer ID Application signing
- Hardened-runtime distribution entitlements for a shipped product
- Notarization or stapling
- DMG or PKG creation
- An update channel
- Storing or reading signing secrets

`codesign --verify --strict` on the ad-hoc bundle is a local integrity check. It is not Gatekeeper or notarization evidence.

## P9 blockers (owner-gated)

Public or paid distribution waits on the P9 exit checklist in [docs/requirements.md](../../docs/requirements.md) section 32. In short:

1. Owner approval to distribute named bytes
2. Apple Developer Program membership and Developer ID certificates (never commit secrets here)
3. Notarization credentials and a staple of the exact artifact
4. DMG and/or PKG of those bytes
5. An approved update story (Sparkle 2 only after signed updates and key storage are approved; manual signed builds may serve a private trial)
6. License and privacy materials (DEC-COM-001: restore without payment)
7. Clean-machine install of the exact release
8. N01–N10 claims only after reference-hardware protocol (P10)

Until those pass, treat `build/Custos.app` as a developer build. Do not add a signing script that prints success for notarization or Developer ID without the real tooling and credentials.
