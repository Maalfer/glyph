#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-}"
if [ -z "$VERSION" ]; then
  VERSION=$(grep '^version' Cargo.toml | head -n1 | sed 's/.*"\(.*\)".*/\1/')
fi

ARM_URL="https://github.com/Maalfer/glyph/releases/download/v${VERSION}/glyph-terminal-${VERSION}-macos-arm64.tar.gz"
INTEL_URL="https://github.com/Maalfer/glyph/releases/download/v${VERSION}/glyph-terminal-${VERSION}-macos-x86_64.tar.gz"

echo "Calculando SHA256 para version $VERSION"
ARM_SHA=$(curl -Lsf "$ARM_URL" | shasum -a 256 | awk '{print $1}')
INTEL_SHA=$(curl -Lsf "$INTEL_URL" | shasum -a 256 | awk '{print $1}')

cat > Formula/glyph-terminal.rb <<RUBY
class GlyphTerminal < Formula
  desc "Modern Warp-style terminal emulator written in Rust"
  homepage "https://github.com/Maalfer/glyph"
  version "${VERSION}"
  license "MIT"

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
    assert_predicate bin/"glyph-terminal", :exist?
  end
end
RUBY

echo "Formula actualizada: Formula/glyph-terminal.rb"
