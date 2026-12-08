cask "glyph-terminal" do
  version "0.1.20261208151913"
  sha256 "17a8249bf40572c53f646325ccf85cfd6613f72bf35081ced0bf56f6f918c17e"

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
  # Note: postflight_steps does not allow system_command, so the classic
  # postflight block is used here (style C: offense is advisory).
  postflight do
    system_command "/usr/bin/xattr",
                   args: ["-dr", "com.apple.quarantine", "#{appdir}/Glyph Terminal.app"],
                   sudo: false
  end

  zap trash: "~/Library/Application Support/GlyphTerminal"
end
