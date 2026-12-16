# frozen_string_literal: true

# build_exe.rb가 ocran보다 먼저 불러온다. ocran은 Ruby 확장 폴더의 DLL과 Tk 예제를 모두 담으므로
# 쓰지 않는 것을 빼고, 고지문에 없는 실행 파일이 섞이면 빌드를 멈춘다.
require "ocran/stub_builder"

module OnlyNeeded
  # exe 안에서의 경로로 고른다. 마지막 둘은 이 파일을 불러오면서 딸려 오는 빌드 도구다.
  UNUSED = %r{
    /(?:libssl|libcrypto|libyaml)-[^/]+\.dll\z | /(?:openssl|psych)\.so-assembly\.manifest\z | /tk8[^/]*/demos/ |
    /ocran-\d[^/]*(?:/|\.gemspec\z) | /only_needed\.rb\z
  }x
  # 여기에 새 파일을 더할 때는 notices.rb에도 고지를 더한다.
  NOTICED = /\A(?:rubyw\.exe|(?:x64-ucrt-ruby\d+|libgmp-10|libffi-8|libwinpthread-1|libz-1|zlib1|tcl86|tk86|tcldde14|tclreg13|msys-2\.0)\.dll)\z/

  def cp(source, target)
    return if target.to_s.match?(UNUSED)

    name = File.basename(target.to_s)
    raise "고지문에 없는 실행 파일: #{target}" if name.match?(/\.(?:dll|exe)\z/i) && !name.match?(NOTICED)

    super
  end
end

Ocran::StubBuilder.prepend(OnlyNeeded)
