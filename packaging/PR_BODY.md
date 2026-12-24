### Package Information
- **PackageIdentifier:** `MahitSaxena.FlowingPen`
- **PackageVersion:** `1.5.0`
- **License:** MIT
- **Repository:** https://github.com/mahitss/Flowing_Pen
- **Release:** https://github.com/mahitss/Flowing_Pen/releases/tag/v1.5.0

### Summary
**Flowing Pen** is a Windows-native, private, subscription-free voice dictation and voice-driven text-editing desktop app built with Tauri v2, Rust, and React.

- **Privacy & Security:** API keys live strictly in Windows Credential Manager (never plaintext config). Audio capture, recent history, raw diff-guard transcript, and latency metrics remain exclusively in RAM with zero audio written to disk.
- **Offline Support:** Includes an optional loopback-only (`127.0.0.1`) Local Whisper (`whisper.cpp`) offline STT manager requiring no cloud API key.
- **Installers Included (x64):**
  - NSIS (`user` scope): `Flowing.Pen_1.5.0_x64-setup.exe`
  - MSI (`machine` scope): `Flowing.Pen_1.5.0_x64_en-US.msi`

### Manifest Target Layout in `microsoft/winget-pkgs`
```
manifests/m/MahitSaxena/FlowingPen/1.5.0/MahitSaxena.FlowingPen.yaml
manifests/m/MahitSaxena/FlowingPen/1.5.0/MahitSaxena.FlowingPen.locale.en-US.yaml
manifests/m/MahitSaxena/FlowingPen/1.5.0/MahitSaxena.FlowingPen.installer.yaml
```

### Verification Checklist
- [x] `winget validate --manifest packaging\winget` passes (`Manifest validation succeeded.`, exit code `0`).
- [x] Installer URLs and SHA-256 hashes verified against published GitHub Release `v1.5.0`.
- [x] Standard `1.6.0` schema manifests with no placeholders.
