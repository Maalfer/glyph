cask "glyph-terminal" do
  version "0.1.20261208151913"
  sha256 "58ef171a665d84f24f48a242201b245f994199d03dc0f2abaced283558bc4928"

  url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-universal.dmg"
  name "Glyph Terminal"
  desc "Modern terminal emulator written in Rust"
  homepage "https://github.com/Maalfer/glyph"

  livecheck do
    url "https://github.com/Maalfer/glyph/releases/latest"
    strategy :github_latest
  end

  depends_on :macos

  app "Glyph Terminal.app"

  zap trash: "~/Library/Application Support/GlyphTerminal"
end
