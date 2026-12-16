# frozen_string_literal: true

# 단일 exe의 시작 파일. 젬은 exe 안에 들어 있으므로 Bundler를 거치지 않는다.
if defined?(Ocran)
  # exe를 만드는 중: 창을 투명하게 한 번 열어 필요한 파일을 ocran이 모두 찾게 하고 끝낸다.
  require "tmpdir"
  ENV["TODO_FILE"] = File.join(Dir.mktmpdir, "tasks.json")
else
  # exe 안에서는 Tcl DLL이 스크립트 폴더를 스스로 찾지 못하므로 풀린 자리를 알려 준다.
  unpacked = File.expand_path("../..", __dir__)
  { "TCL_LIBRARY" => "tcl8*/init.tcl", "TK_LIBRARY" => "tk8*/tk.tcl" }.each do |name, script|
    ENV[name] = File.dirname(Dir.glob("msys64/*/lib/#{script}", base: unpacked).map { |path| File.join(unpacked, path) }.first)
  end
end

require_relative "../lib/todo/gui"

if defined?(Ocran)
  Tk.root.attributes("alpha", 0.0)
  store = Todo.store
  store.add("build", due: Date.today, note: "note")
  gui = Todo::GUI.new(store)
  gui.edit(1)
  gui.dialog.due.open
  gui.dialog.due.popup.close
  gui.dialog.close
  gui.toggle([1])
  Tk.update
else
  Todo::GUI.new(Todo.store).run
end
