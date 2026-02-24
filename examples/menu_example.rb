require_relative "../lib/ranma"

Ranma::App.start do
  # Build menu bar
  menu = Ranma::Menu.new
  app_menu = Ranma::Submenu.new("MyApp", true)
  app_menu.append(Ranma::PredefinedMenuItem.about(nil))
  app_menu.append(Ranma::PredefinedMenuItem.separator)
  app_menu.append(Ranma::PredefinedMenuItem.quit(nil))

  file_menu = Ranma::Submenu.new("File", true)
  open_item = Ranma::MenuItem.new("Open", true)
  save_item = Ranma::MenuItem.new("Save", true)
  file_menu.append(open_item)
  file_menu.append(save_item)

  edit_menu = Ranma::Submenu.new("Edit", true)
  edit_menu.append(Ranma::PredefinedMenuItem.undo(nil))
  edit_menu.append(Ranma::PredefinedMenuItem.redo(nil))
  edit_menu.append(Ranma::PredefinedMenuItem.separator)
  edit_menu.append(Ranma::PredefinedMenuItem.cut(nil))
  edit_menu.append(Ranma::PredefinedMenuItem.copy(nil))
  edit_menu.append(Ranma::PredefinedMenuItem.paste(nil))
  edit_menu.append(Ranma::PredefinedMenuItem.select_all(nil))

  menu.append(app_menu)
  menu.append(file_menu)
  menu.append(edit_menu)
  menu.init_for_nsapp

  Ranma::App.on_menu_event do |event|
    puts "Menu event: #{event[:menu_id]}"
    if event[:menu_id] == open_item.id
      puts "Open was clicked!"
    elsif event[:menu_id] == save_item.id
      puts "Save was clicked!"
    end
  end

  window = Ranma::AppWindow.new(
    title: "Menu Example",
    inner_size: Ranma::LogicalSize.new(800, 600)
  )

  window.on_event do |event|
    case event[:type]
    when :close_requested
      Ranma::App.exit
    end
  end

  window.visible = true
end
