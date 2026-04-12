class Kenbun < Formula
  desc "Terminal system resource monitor for Linux and macOS"
  homepage "https://github.com/axatbhardwaj/kenbun"
  url "https://github.com/axatbhardwaj/kenbun/archive/v2.0.0.tar.gz"
  sha256 "PLACEHOLDER"
  license "MIT"
  head "https://github.com/axatbhardwaj/kenbun.git", branch: "master"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    assert_match "kenbun", shell_output("#{bin}/kenbun --version")
  end
end
