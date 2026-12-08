class GlyphTerminal < Formula
  desc "Modern Warp-style terminal emulator written in Rust"
  homepage "https://github.com/Maalfer/glyph"
  version "0.1.20261208174256"
  license "MIT"

  livecheck do
    url :stable
    strategy :github_latest
  end

  on_macos do
    on_arm do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-arm64.tar.gz"
      sha256 "554ef28dc6927923f9ad741e0ee6f47b66432be0853f3c28d50482409179f480"
    end
    on_intel do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-x86_64.tar.gz"
      sha256 "3fec99a2deb211fc290ede21080264844011a4fef64f9def2d7c4a0b11cb906c"
    end
  end

  def install
    bin.install "glyph-terminal"
  end

  test do
    assert_path_exists bin/"glyph-terminal"
    assert_predicate bin/"glyph-terminal", :executable?
    assert_match version.to_s, shell_output("#{bin}/glyph-terminal --version")
  end
end
