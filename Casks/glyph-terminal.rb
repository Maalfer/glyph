cask "glyph-terminal" do
  version "0.1.20261208160129"
  sha256 "4008da1bcfdbbcefbfd69752de91706f1bc555c6b5f95ee8f9651ab23841e866"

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

  # The build is ad-hoc signed (no Apple Developer ID yet), so Homebrew's
  # download quarantine would make Gatekeeper block the first launch.
  # Remove it after install so the app opens straight away.
  postflight_steps do
    run "/usr/bin/xattr",
        args:         ["-dr", "com.apple.quarantine", "{{appdir}}/Glyph Terminal.app"],
        must_succeed: false
  end

  zap trash: "~/Library/Application Support/GlyphTerminal"
end
