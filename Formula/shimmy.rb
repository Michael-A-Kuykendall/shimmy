class Shimmy < Formula
  desc "Local model inference server with the default Airframe engine"
  homepage "https://github.com/Michael-A-Kuykendall/shimmy"
  version "2.7.1"
  # Primary components; complete dependency terms are installed under share/shimmy.
  license all_of: ["Apache-2.0", "MIT"]

  on_macos do
    depends_on arch: :arm64
    url "https://github.com/Michael-A-Kuykendall/shimmy/releases/download/v2.7.1/shimmy-macos-arm64.tar.gz"
    sha256 "2c14a408189967a11abfbfa29be75710bf00350233d7b3ba5dfd0303f5d90de2"
  end

  on_linux do
    on_intel do
      url "https://github.com/Michael-A-Kuykendall/shimmy/releases/download/v2.7.1/shimmy-linux-x86_64.tar.gz"
      sha256 "7b43e847e8887dff21208869129cf3731a175437397ba533a4992b03314108b8"
    end
    on_arm do
      url "https://github.com/Michael-A-Kuykendall/shimmy/releases/download/v2.7.1/shimmy-linux-arm64.tar.gz"
      sha256 "4cb6d9acf706fc98b420fc10e40b332b3c81c4152ec263752be458e5e5aba334"
    end
  end

  def install
    odie "Shimmy 2.7.1 has no macOS Intel binary." if OS.mac? && Hardware::CPU.intel?
    bin.install "shimmy"
    (share/"shimmy").install "LICENSES", "THIRD-PARTY-NOTICES.md", "DISTRIBUTION-LICENSE.txt", "native-manifest.json"
  end

  def caveats
    <<~EOS
      The 2.7.1 Linux binaries require glibc 2.34 or newer. The 2.7.0 Linux ARM64 binary required glibc 2.39.
      Component and third-party licenses, including the additional Apache-2.0
      grant for libfse 0.1.4, are installed under #{share}/shimmy.
      Native CLI validation is not Metal/M4, DGX or general GPU certification.
      See https://github.com/Michael-A-Kuykendall/shimmy/blob/main/docs/SUPPORTED_MODELS.md
    EOS
  end

  test do
    assert_match "2.7.1", shell_output("#{bin}/shimmy --version")
    assert_match "serve", shell_output("#{bin}/shimmy --help")
    assert_path_exists share/"shimmy/LICENSES/libfse-0.1.4/LICENSE-GRANT-0.1.4.md"
    assert_path_exists share/"shimmy/THIRD-PARTY-NOTICES.md"
  end
end
