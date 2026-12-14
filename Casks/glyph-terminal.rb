cask "glyph-terminal" do
  version "0.1.20261214083534"
  sha256 "67419bb16b6bac00d6eb8642ef43ac68240fc6ddef82ab078f2c8499bf4166ea"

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
