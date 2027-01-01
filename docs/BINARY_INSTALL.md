# Native installation — Shimmy 2.7.2

Open the [v2.7.2 release](https://github.com/Michael-A-Kuykendall/shimmy/releases/tag/v2.7.2).
Download the archive for your system and `BUNDLE-SHA256SUMS` from the same release.
Check the archive before extracting it. Keep the bundled license files.
Skip any platform without a matching archive and checksum.

| System | Archive |
|---|---|
| Linux x86-64 | shimmy-linux-x86_64.tar.gz |
| Linux ARM64 | shimmy-linux-arm64.tar.gz |
| macOS ARM64 | shimmy-macos-arm64.tar.gz |
| Windows x86-64 | shimmy-windows-x86_64.zip |

The 2.7.2 Linux binaries require glibc 2.34 or newer. The 2.7.0 Linux ARM64 binary required glibc 2.39.

## Linux x86-64

In a directory containing just the checksum list and the selected archive, run

```bash
sha256sum --check --ignore-missing BUNDLE-SHA256SUMS &&
  tar -xzf shimmy-linux-x86_64.tar.gz &&
  ./shimmy --version
```

For macOS or Linux ARM64, compare the output of `shasum -a 256` on the corresponding archive with its entry before extracting it.

## Windows x86-64

Run `Get-FileHash .\shimmy-windows-x86_64.zip -Algorithm SHA256` in PowerShell.
Compare the full hash with the Windows entry. If it matches, extract the ZIP and run `.\shimmy.exe --version` in the extracted directory.

## Homebrew and Scoop

Check the version offered by the custom tap or bucket before installing.

```bash
brew tap Michael-A-Kuykendall/shimmy https://github.com/Michael-A-Kuykendall/shimmy.git
brew install Michael-A-Kuykendall/shimmy/shimmy
brew test Michael-A-Kuykendall/shimmy/shimmy
```

```powershell
scoop bucket add shimmy https://github.com/Michael-A-Kuykendall/shimmy
scoop install shimmy/shimmy
```

Confirm `shimmy --version` reports 2.7.2. See [quickstart](quickstart.md) and [verified model coverage](SUPPORTED_MODELS.md).
