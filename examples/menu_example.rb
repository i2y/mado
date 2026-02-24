require_relative "../lib/mado"

Mado::App.start do
  # Build menu bar
  menu = Mado::Menu.new
  app_menu = Mado::Submenu.new("MyApp", true)
  app_menu.append(Mado::PredefinedMenuItem.about(nil))
  app_menu.append(Mado::PredefinedMenuItem.separator)
  app_menu.append(Mado::PredefinedMenuItem.quit(nil))

  file_menu = Mado::Submenu.new("File", true)
  open_item = Mado::MenuItem.new("Open", true)
  save_item = Mado::MenuItem.new("Save", true)
  file_menu.append(open_item)
  file_menu.append(save_item)

  edit_menu = Mado::Submenu.new("Edit", true)
  edit_menu.append(Mado::PredefinedMenuItem.undo(nil))
  edit_menu.append(Mado::PredefinedMenuItem.redo(nil))
  edit_menu.append(Mado::PredefinedMenuItem.separator)
  edit_menu.append(Mado::PredefinedMenuItem.cut(nil))
  edit_menu.append(Mado::PredefinedMenuItem.copy(nil))
  edit_menu.append(Mado::PredefinedMenuItem.paste(nil))
  edit_menu.append(Mado::PredefinedMenuItem.select_all(nil))

  menu.append(app_menu)
  menu.append(file_menu)
  menu.append(edit_menu)
  menu.init_for_nsapp

  Mado::App.on_menu_event do |event|
    puts "Menu event: #{event[:menu_id]}"
    if event[:menu_id] == open_item.id
      puts "Open was clicked!"
    elsif event[:menu_id] == save_item.id
      puts "Save was clicked!"
    end
  end

  window = Mado::AppWindow.new(
    title: "Menu Example",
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
