require_relative "../lib/mado"

Mado::App.start do
  window = Mado::AppWindow.new(
    title: "HotKey Example",
    inner_size: Mado::LogicalSize.new(400, 300)
  )

  window.on_event do |event|
    case event[:type]
    when :close_requested
      Mado::App.exit
    end
  end

  # Register Ctrl+Shift+A global hotkey
  hotkey = Mado::HotKey.new([:control, :shift], :a)
  hotkey.register do
    puts "Ctrl+Shift+A pressed!"
  end

  puts "Press Ctrl+Shift+A to trigger hotkey (HotKey id=#{hotkey.id})"
  puts "Close window to exit."

  window.visible = true
end
