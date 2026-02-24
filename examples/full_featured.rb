require_relative "../lib/ranma"

Ranma::App.start do
  # Theme detection
  puts "Theme: #{Ranma::Theme.detect}"

  # Menu
  menu = Ranma::Menu.new
  app_menu = Ranma::Submenu.new("FullFeatured", true)
  app_menu.append(Ranma::PredefinedMenuItem.about(nil))
  app_menu.append(Ranma::PredefinedMenuItem.separator)
  app_menu.append(Ranma::PredefinedMenuItem.quit(nil))

  file_menu = Ranma::Submenu.new("File", true)
  open_item = Ranma::MenuItem.new("Open", true)
  file_menu.append(open_item)

  view_menu = Ranma::Submenu.new("View", true)
  dark_mode_item = Ranma::CheckMenuItem.new("Dark Mode", true, Ranma::Theme.detect == :dark)
  view_menu.append(dark_mode_item)

  menu.append(app_menu)
  menu.append(file_menu)
  menu.append(view_menu)
  menu.init_for_nsapp

  Ranma::App.on_menu_event do |event|
    puts "Menu: #{event[:menu_id]}"
  end

  # Tray
  tray = Ranma::TrayIcon.new
  tray.set_tooltip("Full Featured App")

  Ranma::App.on_tray_event do |event|
    puts "Tray: #{event[:button]} at #{event[:x]},#{event[:y]}"
  end

  # Window
  window = Ranma::AppWindow.new(
    title: "Full Featured",
    inner_size: Ranma::LogicalSize.new(800, 600)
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
      Ranma::App.exit
    when :received_ime_text
      puts "IME: #{event[:text]}"
    when :resized
      puts "Resized: #{event[:width]}x#{event[:height]}"
    end
  end

  window.visible = true
end
