class GlyphTerminal < Formula
  desc "Modern Warp-style terminal emulator written in Rust"
  homepage "https://github.com/Maalfer/glyph"
  version "0.1.20261219110034"
  license "MIT"

  livecheck do
    url :stable
    strategy :github_latest
  end

  on_macos do
    on_arm do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-arm64.tar.gz"
      sha256 "c2cbec72b54c143989e85146ba668a3bdac13357d887423159cdad7ef19d82b2"
    end
    on_intel do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-x86_64.tar.gz"
      sha256 "98384c172d0e56b1d6d9bfcfa6ce8c2632e5b033261641b60cc3e0ab58ce7cdb"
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
