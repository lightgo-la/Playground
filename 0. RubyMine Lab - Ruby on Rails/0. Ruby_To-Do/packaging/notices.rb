# frozen_string_literal: true

# exe에 담기는 다른 사람의 소프트웨어 고지문. 원문은 licenses/에 있다.
module Notices
  PARTS = {
    "Ruby 4.0 (bundled gems date, json, fiddle, zlib 등 포함)" =>
      ["https://www.ruby-lang.org/", %w[ruby-COPYING ruby-BSDL ruby-LEGAL]],
    "Prism (Ruby에 내장된 구문 분석기)" => ["https://github.com/ruby/prism", %w[prism]],
    "syntax_suggest" => ["https://github.com/ruby/syntax_suggest", %w[syntax_suggest]],
    "RubyInstaller for Windows" => ["https://rubyinstaller.org/", %w[rubyinstaller]],
    "tk 0.6.0 (Ruby gem)" => ["https://github.com/ruby/tk", %w[ruby-tk ruby-BSDL]],
    "Tcl 8.6" => ["https://www.tcl-lang.org/", %w[tcl]],
    "Tk 8.6" => ["https://www.tcl-lang.org/", %w[tk]],
    "GNU MP (GMP) 6.3.0 - libgmp-10.dll" => ["https://gmplib.org/", %w[lgpl-3.0 gpl-3.0]],
    "libffi" => ["https://github.com/libffi/libffi", %w[libffi]],
    "zlib" => ["https://zlib.net/", %w[zlib]],
    "winpthreads (mingw-w64)" => ["https://www.mingw-w64.org/", %w[winpthread]],
    "MinGW-w64 runtime" => ["https://www.mingw-w64.org/", %w[mingw-w64 mingw-w64-runtime]],
    "OCRAN 1.5.1 (실행 파일 생성 도구)" => ["https://github.com/largo/ocran", %w[ocran]],
    "LZMA SDK (실행 파일의 압축 해제 코드)" => ["https://www.7-zip.org/sdk.html", %w[lzma]]
  }.freeze

  INTRO = <<~TEXT
    THIRD-PARTY NOTICES

    Todo.exe에는 아래 소프트웨어가 들어 있으며, 각각의 라이선스를 따릅니다. 이 파일을 Todo.exe와 함께 배포하세요.
    Todo.exe contains the software listed below, each under its own license. Distribute this file together with Todo.exe.

    GNU MP는 LGPL v3(또는 GPL v2) 이상으로 제공되는 라이브러리이며, 수정하지 않은 DLL(libgmp-10.dll)로 동적 연결됩니다.
    소스는 https://gmplib.org/ 와 https://packages.msys2.org/base/mingw-w64-gmp 에서 받을 수 있습니다. 다른 판으로
    바꾸려면 Ruby 설치 폴더의 libgmp-10.dll을 교체한 뒤 이 프로그램의 소스에서 packaging/build_exe.rb로 다시 만드세요.
    GNU MP is used unmodified as a dynamically linked DLL under the LGPL v3 or later (or GPL v2 or later). To use a modified
    version, replace libgmp-10.dll in your Ruby installation and rebuild with packaging/build_exe.rb from the source.
  TEXT

  module_function

  def text
    list = PARTS.map { |name, (url, _files)| "- #{name}\n  #{url}" }
    bodies = PARTS.map do |name, (_url, files)|
      "#{'=' * 78}\n#{name}\n#{'=' * 78}\n\n#{files.map { |file| license(file) }.join("\n#{'-' * 78}\n\n")}"
    end
    [INTRO, list.join("\n"), *bodies].join("\n")
  end

  def license(name)
    File.read(File.join(__dir__, "licenses", "#{name}.txt"), encoding: "UTF-8")
  end
end
