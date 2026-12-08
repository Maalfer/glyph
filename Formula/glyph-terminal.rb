class GlyphTerminal < Formula
  desc "Modern Warp-style terminal emulator written in Rust"
  homepage "https://github.com/Maalfer/glyph"
  version "0.1.20261208165426"
  license "MIT"

  livecheck do
    url :stable
    strategy :github_latest
  end

  on_macos do
    on_arm do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-arm64.tar.gz"
      sha256 "1ee97664f1e9ee33e8976ffa86844212a686274ca4be48b7c06fcfad6e9c4013"
    end
    on_intel do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-x86_64.tar.gz"
      sha256 "d0f35d10b364ef6e4986a1509804a7f75ef692203f9bef8f1bb7630260a2deee"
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
