#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-}"
if [ -z "$VERSION" ]; then
  VERSION=$(grep '^version' Cargo.toml | head -n1 | sed 's/.*"\(.*\)".*/\1/')
fi

BASE_URL="https://github.com/Maalfer/glyph/releases/download/v${VERSION}"
ARM_URL="${BASE_URL}/glyph-terminal-${VERSION}-macos-arm64.tar.gz"
INTEL_URL="${BASE_URL}/glyph-terminal-${VERSION}-macos-x86_64.tar.gz"
DMG_URL="${BASE_URL}/glyph-terminal-${VERSION}-macos-universal.dmg"

echo "Calculando SHA256 para version $VERSION"
# La red puede fallar a mitad de descarga: reintentar un par de veces.
ARM_SHA=$(curl -Lsf --retry 3 --retry-delay 2 "$ARM_URL" | shasum -a 256 | awk '{print $1}')
INTEL_SHA=$(curl -Lsf --retry 3 --retry-delay 2 "$INTEL_URL" | shasum -a 256 | awk '{print $1}')
DMG_SHA=$(curl -Lsf --retry 3 --retry-delay 2 "$DMG_URL" | shasum -a 256 | awk '{print $1}')

cat > Formula/glyph-terminal.rb <<RUBY
class GlyphTerminal < Formula
  desc "Modern Warp-style terminal emulator written in Rust"
  homepage "https://github.com/Maalfer/glyph"
  version "${VERSION}"
  license "MIT"

  livecheck do
    url :stable
    strategy :github_latest
  end

  on_macos do
    on_arm do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-arm64.tar.gz"
      sha256 "${ARM_SHA}"
    end
    on_intel do
      url "https://github.com/Maalfer/glyph/releases/download/v#{version}/glyph-terminal-#{version}-macos-x86_64.tar.gz"
      sha256 "${INTEL_SHA}"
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
RUBY

cat > Casks/glyph-terminal.rb <<RUBY
cask "glyph-terminal" do
  version "${VERSION}"
  sha256 "${DMG_SHA}"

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
RUBY

echo "Formula y Cask actualizadas para v${VERSION}"
echo "  Formula/glyph-terminal.rb  (arm64: ${ARM_SHA:0:12}... intel: ${INTEL_SHA:0:12}...)"
echo "  Casks/glyph-terminal.rb    (dmg:   ${DMG_SHA:0:12}...)"
