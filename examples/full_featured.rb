require_relative "../lib/mado"

Mado::App.start do
  # Theme detection
  puts "Theme: #{Mado::Theme.detect}"

  # Menu
  menu = Mado::Menu.new
  app_menu = Mado::Submenu.new("FullFeatured", true)
  app_menu.append(Mado::PredefinedMenuItem.about(nil))
  app_menu.append(Mado::PredefinedMenuItem.separator)
  app_menu.append(Mado::PredefinedMenuItem.quit(nil))

  file_menu = Mado::Submenu.new("File", true)
  open_item = Mado::MenuItem.new("Open", true)
  file_menu.append(open_item)

  view_menu = Mado::Submenu.new("View", true)
  dark_mode_item = Mado::CheckMenuItem.new("Dark Mode", true, Mado::Theme.detect == :dark)
  view_menu.append(dark_mode_item)

  menu.append(app_menu)
  menu.append(file_menu)
  menu.append(view_menu)
  menu.init_for_nsapp

  Mado::App.on_menu_event do |event|
    puts "Menu: #{event[:menu_id]}"
  end

  # Tray
  tray = Mado::TrayIcon.new
  tray.set_tooltip("Full Featured App")

  Mado::App.on_tray_event do |event|
    puts "Tray: #{event[:button]} at #{event[:x]},#{event[:y]}"
  end

  # Window
  window = Mado::AppWindow.new(
    title: "Full Featured",
    inner_size: Mado::LogicalSize.new(800, 600)
  )

  # Multi-monitor info
  if (mon = window.current_monitor)
    puts "Monitor: #{mon.name}, scale: #{mon.scale_factor}"
    modes = mon.video_modes
    puts "#{modes.length} video modes available"
    modes.first(3).each do |mode|
      puts "  #{mode.inspect}"
    end
  end

  window.on_event do |event|
    case event[:type]
    when :close_requested
      Mado::App.exit
    when :received_ime_text
      puts "IME: #{event[:text]}"
    when :resized
      puts "Resized: #{event[:width]}x#{event[:height]}"
    end
  end

  window.visible = true
end
