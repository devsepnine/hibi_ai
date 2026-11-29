class Hibi < Formula
  desc "Graphical and terminal installer for Claude Code and Codex CLI configurations"
  homepage "https://github.com/devsepnine/hibi_ai"
  version "2.5.1"
  license "MIT"

  on_macos do
    url "https://github.com/devsepnine/hibi_ai/releases/download/v2.5.1/hibi-ai-2.5.1-macos.tar.gz"
    sha256 "c73e73970ebb2627d76acfccbdf16e4b711a43253eb0d6bfe43ed8584730bee6"
  end

  on_linux do
    url "https://github.com/devsepnine/hibi_ai/releases/download/v2.5.1/hibi-ai-2.5.1-linux.tar.gz"
    sha256 "ff3adb641196d56c74f74c22dd204dc491ae697cb09f29262eb21a3635c9129f"

    depends_on "patchelf" => :build
    depends_on "libx11"
    depends_on "libxcursor"
    depends_on "libxi"
    depends_on "libxkbcommon"
    depends_on "libxrandr"
    depends_on "wayland"
  end

  def install
    if OS.linux?
      libexec.install "hibi"
      system "patchelf", "--add-rpath", HOMEBREW_PREFIX/"lib", libexec/"hibi"
      (bin/"hibi").write <<~SH
        #!/bin/sh
        entry="${XDG_DATA_HOME:-$HOME/.local/share}/applications/hibi.desktop"
        if [ ! -e "$entry" ] && [ ! -L "$entry" ]; then
          mkdir -p -- "${entry%/*}" && ln -s -- #{(opt_share/"applications/hibi.desktop").to_s.shellescape} "$entry"
        fi
        exec #{(opt_libexec/"hibi").to_s.shellescape} "$@"
      SH
    else
      libexec.install "hibi"
      (bin/"hibi").write <<~SH
        #!/bin/sh
        app="$HOME/Applications/Hibi.app"
        if [ ! -e /Applications/Hibi.app ] && [ ! -e "$app" ] && [ ! -L "$app" ]; then
          if mkdir -p "$HOME/Applications" && mkdir "$app" && cp -R #{(opt_libexec/"Hibi.app/Contents").to_s.shellescape} "$app/"; then
            /usr/bin/mdimport "$app" >/dev/null 2>&1 || true
            /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$app" || true
          fi
        fi
        exec #{(opt_libexec/"hibi").to_s.shellescape} "$@"
      SH
    end

    share_dir = share/"hibi"
    %w[agents commands contexts hooks mcps output-styles plugins rules skills statusline].each do |d|
      share_dir.install d if File.exist?(d)
    end
    share_dir.install "settings.json" if File.exist?("settings.json")
    share_dir.install "CLAUDE.md" if File.exist?("CLAUDE.md")
    share_dir.install "AGENTS.md" if File.exist?("AGENTS.md")
    share_dir.install "mcp.md" if File.exist?("mcp.md")
    share_dir.install "catalog-base.json", "launcher"

    if OS.linux?
      system "/bin/sh", share_dir/"launcher/register-linux-menu.sh", opt_libexec/"hibi",
             share_dir/"launcher", share/"applications", opt_pkgshare/"launcher"
    else
      contents = libexec/"Hibi.app/Contents"
      (contents/"MacOS").mkpath
      (contents/"Resources").mkpath
      (contents/"Info.plist").write (share_dir/"launcher/Info.plist").read
      system "/usr/bin/plutil", "-replace", "CFBundleVersion", "-string", "1", contents/"Info.plist"
      system "/usr/bin/plutil", "-remove", "CFBundleShortVersionString", contents/"Info.plist"
      (contents/"Resources").install share_dir/"launcher/Hibi.icns"
      (buildpath/"launcher.c").write <<~C
        #include <stdio.h>
        #include <unistd.h>
        int main(int argc, char **argv) {
          const char *program = #{(opt_libexec/"hibi").to_s.dump};
          execv(program, argv);
          perror(program);
          return 1;
        }
      C
      system ENV.cc, "launcher.c", "-o", contents/"MacOS/hibi"
      system "/usr/bin/codesign", "--force", "--sign", "-", contents.parent
    end
  end

  def caveats
    "Run hibi once to register it in your user account's application menu."
  end

  test do
    assert_match "hibi v#{version} ", shell_output("#{bin}/hibi --version")
    assert_path_exists pkgshare/"catalog-base.json"
    assert_path_exists share/"hibi/skills/technical-writing/SKILL.md"
  end
end
