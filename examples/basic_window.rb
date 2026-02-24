require_relative "../lib/mado"

Mado::App.start do
  window = Mado::AppWindow.new(
    title: "Hello Mado!",
    inner_size: Mado::LogicalSize.new(800, 600)
  )

  window.on_event do |event|
    case event[:type]
    when :close_requested
      Mado::App.exit
    end
  end

  window.visible = true
end
