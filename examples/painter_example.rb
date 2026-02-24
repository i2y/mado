require_relative "../lib/mado"

Mado::App.start do
  window = Mado::AppWindow.new(
    title: "Painter Example",
    inner_size: Mado::LogicalSize.new(800, 600)
  )

  window.visible = true

  surface = Mado::GpuSurface.new(window)
  painter = Mado::Painter.new(surface)

  window.on_event do |event|
    case event[:type]
    when :close_requested
      Mado::App.exit
    when :resized
      surface.resize(event[:width], event[:height])
      Mado::App.request_redraw
    when :redraw_requested
      painter.clear_all("#ffffff")

      # Draw a blue rectangle
      style = Mado::PainterStyle.new(fill_color: "#3366cc", border_radius: 8)
      painter.style(style)
      painter.fill_rect(50, 50, 200, 100)

      # Draw a red circle
      style = Mado::PainterStyle.new(fill_color: "#cc3333")
      painter.style(style)
      painter.fill_circle(400, 100, 60)

      # Draw text
      style = Mado::PainterStyle.new(
        fill_color: "#333333",
        font_size: 24
      )
      painter.style(style)
      painter.fill_text("Hello, Mado Painter!", 50, 200, nil)

      # Draw with shadow
      shadow = Mado::PainterShadow.new(
        color: "#00000040",
        offset_x: 4,
        offset_y: 4,
        blur_radius: 8
      )
      style = Mado::PainterStyle.new(
        fill_color: "#66cc66",
        border_radius: 12,
        shadow: shadow
      )
      painter.style(style)
      painter.fill_rect(50, 280, 300, 80)

      # Stroke rectangle
      style = Mado::PainterStyle.new(
        stroke_color: "#ff6600",
        stroke_width: 3,
        border_radius: 4
      )
      painter.style(style)
      painter.stroke_rect(400, 200, 150, 100)

      painter.flush
    end
  end

  Mado::App.request_redraw
end
