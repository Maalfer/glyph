cask "glyph-terminal" do
  version "0.1.20261210155428"
  sha256 "f1e111d5bd241ce923f7e708e5c87226d3b6de3d33d3e7aed65e2c5bc48ce04f"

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
