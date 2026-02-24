require_relative "lib/ranma/version"

Gem::Specification.new do |spec|
  spec.name = "ranma"
  spec.version = Ranma::VERSION
  spec.authors = ["Yasushi Itoh"]
  spec.summary = "Ruby bindings for native windowing, GPU 2D rendering, and WebView — powered by Rust"
  spec.description = "ranma wraps a suite of Rust crates: tao (windowing and event loop), " \
                     "wry (WebView), Vello+wgpu (GPU 2D graphics), muda (native menus), tray-icon (system tray), " \
                     "arboard (clipboard), global-hotkey, and dark-light (theme detection)."
  spec.homepage = "https://github.com/i2y/ranma"
  spec.metadata = {
    "source_code_uri" => "https://github.com/i2y/ranma",
    "bug_tracker_uri" => "https://github.com/i2y/ranma/issues",
    "changelog_uri"   => "https://github.com/i2y/ranma/releases"
  }
  spec.license = "MIT"
  spec.required_ruby_version = ">= 3.0.0"

  spec.files = Dir["lib/**/*.rb", "ext/**/*.{rs,toml,rb,wgsl}", "Cargo.toml", "Cargo.lock", "LICENSE", "README.md"]
  spec.extensions = ["ext/ranma/extconf.rb"]

  spec.require_paths = ["lib"]

  spec.add_dependency "rb_sys"
end
