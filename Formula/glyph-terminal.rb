class GlyphTerminal < Formula
  desc "Modern Warp-style terminal emulator written in Rust"
  homepage "https://github.com/Maalfer/glyph"
  version "0.1.20261208160129"
  license "MIT"

  livecheck do
    url :stable
    strategy :github_latest
  end

  on_macos do
    on_arm do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-arm64.tar.gz"
      sha256 "ba3de3873aebc63be4d1e142f4eccf58ffb64e93e1a94e1d5861f2d7a1c7514a"
    end
    on_intel do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-x86_64.tar.gz"
      sha256 "3de502a0a8b9fd857c9b95cebe37370dc0d976bd24ffe46213fab0a2c9724d8d"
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
