class GlyphTerminal < Formula
  desc "Modern Warp-style terminal emulator written in Rust"
  homepage "https://github.com/Maalfer/glyph"
  version "0.1.20261208110412"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-arm64.tar.gz"
      sha256 "REPLACE_WITH_RELEASE_SHA256_ARM64"
    end
    on_intel do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-x86_64.tar.gz"
      sha256 "REPLACE_WITH_RELEASE_SHA256_X86_64"
    end
  end

  def install
    bin.install "glyph-terminal"
  end

  test do
    assert_predicate bin/"glyph-terminal", :exist?
  end
end
