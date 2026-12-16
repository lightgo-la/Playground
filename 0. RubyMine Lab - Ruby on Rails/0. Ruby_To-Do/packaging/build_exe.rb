# frozen_string_literal: true

# dist/Todo.exe와 고지문을 만든다. 실행: ruby packaging/build_exe.rb
require "fileutils"
require "rbconfig"
require "tk"
require_relative "../lib/todo/gui/paint"
require_relative "notices"

ROOT = File.expand_path("..", __dir__)
DIST = File.join(ROOT, "dist")
VERSION = "1.0.0.0"

# 창 아이콘과 같은 그림을 여러 크기로 담은 .ico
def icon
  paint = Todo::GUI::Paint
  paint.define_singleton_method(:cached) { |*_key, &draw| draw.call } # Tk 그림 대신 PNG 자료를 그대로 받는다.
  pictures = [16, 24, 32, 48, 64, 256].to_h { |size| [size, paint.full_check(size, "#1e5b49", "#ffffff")] }
  offset = 6 + 16 * pictures.size
  entries = pictures.map do |size, data|
    [size % 256, size % 256, 0, 0, 1, 32, data.bytesize, offset].pack("C4S2L2").tap { offset += data.bytesize }
  end
  [0, 1, pictures.size].pack("S3") + entries.join + pictures.values.join
end

FileUtils.mkdir_p(DIST)
File.binwrite(File.join(DIST, "todo.ico"), icon)
File.write(File.join(DIST, "THIRD-PARTY-NOTICES.txt"), Notices.text, encoding: "UTF-8")

# tk 젬의 예제 그림과 문서는 빼되, 이 표시 파일이 없으면 RubyGems가 젬을 거부하므로 따로 넣는다.
tk_marker = Gem::Specification.find_by_name("tk").gem_build_complete_path

system(RbConfig.ruby, "-r", File.join(__dir__, "only_needed.rb"), "-S", "ocran", File.join(ROOT, "packaging", "todo_app.rb"),
       File.join(ROOT, "LICENSE"), File.join(DIST, "THIRD-PARTY-NOTICES.txt"), tk_marker,
       "--windows", "--no-gem-files=tk", "--output", File.join(DIST, "Todo.exe"), "--icon", File.join(DIST, "todo.ico"),
       "--file-version", VERSION, "--product-version", VERSION, "--version-string", "ProductName", "To-do",
       "--version-string", "FileDescription", "To-do", "--version-string", "CompanyName", "yhlee",
       "--version-string", "LegalCopyright", "Copyright (c) 2026 yhlee", *ARGV, exception: true)
File.delete(File.join(DIST, "todo.ico"))
puts "완료: #{File.join(DIST, 'Todo.exe')}"
