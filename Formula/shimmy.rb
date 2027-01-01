class Shimmy < Formula
  desc "Local model inference server with the default Airframe engine"
  homepage "https://github.com/Michael-A-Kuykendall/shimmy"
  version "2.7.0"
  # Primary components; complete dependency terms are installed under share/shimmy.
  license all_of: ["Apache-2.0", "MIT"]

  on_macos do
    depends_on arch: :arm64
    url "https://github.com/Michael-A-Kuykendall/shimmy/releases/download/v2.7.0/shimmy-macos-arm64.tar.gz"
    sha256 "66846df17499364517f65059ff22d994b291398f030225a3ae6859cd38cc13ec"
  end

  on_linux do
    on_intel do
      url "https://github.com/Michael-A-Kuykendall/shimmy/releases/download/v2.7.0/shimmy-linux-x86_64.tar.gz"
      sha256 "520a727d456c42046b040754964b0a8d8c347606d0b78e5d9f982620e9b4198d"
    end
    on_arm do
      url "https://github.com/Michael-A-Kuykendall/shimmy/releases/download/v2.7.0/shimmy-linux-arm64.tar.gz"
      sha256 "b3127d931fe4094388785848f11ffd9ea56fcbbe2834f44b47a50de4b58db2b3"
    end
  end

  def install
    odie "Shimmy 2.7.0 has no macOS Intel binary." if OS.mac? && Hardware::CPU.intel?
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
    assert_match "2.7.0", shell_output("#{bin}/shimmy --version")
    assert_match "serve", shell_output("#{bin}/shimmy --help")
    assert_path_exists share/"shimmy/LICENSES/libfse-0.1.4/LICENSE-GRANT-0.1.4.md"
    assert_path_exists share/"shimmy/THIRD-PARTY-NOTICES.md"
  end
end
