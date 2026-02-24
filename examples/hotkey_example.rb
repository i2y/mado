require_relative "../lib/ranma"

Ranma::App.start do
  window = Ranma::AppWindow.new(
    title: "HotKey Example",
    inner_size: Ranma::LogicalSize.new(400, 300)
  )

  window.on_event do |event|
    case event[:type]
    when :close_requested
      Ranma::App.exit
    end
  end

  # Register Ctrl+Shift+A global hotkey
  hotkey = Ranma::HotKey.new([:control, :shift], :a)
  hotkey.register do
    puts "Ctrl+Shift+A pressed!"
  end

  puts "Press Ctrl+Shift+A to trigger hotkey (HotKey id=#{hotkey.id})"
  puts "Close window to exit."

  window.visible = true
end
