# Run the development preview

1. In GitHub Actions, open **Build and publish installers** or **Portable development preview** and download your artifact. Use `preview-ubuntu-22.04-…` for all supported Ubuntu versions, `preview-macos-26-…` for Apple Silicon or `preview-windows-2022-…` for Windows x64.
2. Unzip the artifact. Put `preview.tar` in the repository root. Create `prod/target` if needed, then run `tar -xf preview.tar -C prod/target` with a clean preview folder.
3. Run the command for your platform.

## Ubuntu 22.04 LTS or newer (x86-64) and macOS 14+ (Apple Silicon)

```bash
(cd prod && ./target/preview/creator-desktop --dev-unlimited-reports)
```

## Windows 10 and 11 (x86-64)

```powershell
& .\prod\target\preview\creator-desktop.exe --dev-unlimited-reports
```
