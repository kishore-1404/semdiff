# Homebrew formula for semdiff
# To use: create a tap repo at github.com/semdiff/homebrew-tap
# and place this file at Formula/semdiff.rb
#
# Users install with:
#   brew tap semdiff/tap
#   brew install semdiff
#
# After each release, update the `url` and `sha256` below.
# Generate sha256 with: shasum -a 256 semdiff-<version>-<target>.tar.gz

class Semdiff < Formula
  desc "Semantically compare structured logs by auto-masking dynamic fields"
  homepage "https://github.com/semdiff/semdiff"
  version "0.1.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/semdiff/semdiff/releases/download/v0.1.0/semdiff-v0.1.0-aarch64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_ACTUAL_SHA256"
    end

    on_intel do
      url "https://github.com/semdiff/semdiff/releases/download/v0.1.0/semdiff-v0.1.0-x86_64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_ACTUAL_SHA256"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/semdiff/semdiff/releases/download/v0.1.0/semdiff-v0.1.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "REPLACE_WITH_ACTUAL_SHA256"
    end

    on_intel do
      url "https://github.com/semdiff/semdiff/releases/download/v0.1.0/semdiff-v0.1.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "REPLACE_WITH_ACTUAL_SHA256"
    end
  end

  def install
    bin.install "semdiff"
  end

  test do
    # Verify the binary runs
    assert_match "semdiff", shell_output("#{bin}/semdiff --version")
  end
end
