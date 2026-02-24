require "rake/extensiontask"
require "rb_sys/extensiontask"
require "rake/testtask"

RbSys::ExtensionTask.new("mado") do |ext|
  ext.lib_dir = "lib/mado"
end

Rake::TestTask.new(:test) do |t|
  t.libs << "test"
  t.test_files = FileList["test/**/test_*.rb"]
end

task default: :compile
