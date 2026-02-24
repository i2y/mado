require_relative "../lib/mado"

Mado::App.start do
  window = Mado::AppWindow.new(
    title: "WebView Example",
    inner_size: Mado::LogicalSize.new(800, 600)
  )

  window.on_event do |event|
    case event[:type]
    when :close_requested
      Mado::App.exit
    when :resized
      wv.set_bounds(0, 0, event[:width], event[:height]) if defined?(wv) && wv
    end
  end

  wv = Mado::WebView.new(window, html: <<~HTML)
    <!DOCTYPE html>
    <html>
    <head><title>Mado WebView</title></head>
    <body style="font-family: sans-serif; padding: 20px;">
      <h1>Hello from Mado WebView!</h1>
      <p>This is rendered by wry.</p>
      <button onclick="window.ipc.postMessage('hello')">Send IPC</button>
    </body>
    </html>
  HTML

  wv.on_ipc_message do |msg|
    puts "IPC message received: #{msg}"
  end

  size = window.inner_size
  wv.set_bounds(0, 0, size.width, size.height)
  wv.set_visible(true)

  window.visible = true
end
