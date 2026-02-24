require "minitest/autorun"
require_relative "../lib/ranma"

class TestDpiTypes < Minitest::Test
  def test_physical_size
    size = Ranma::PhysicalSize.new(100, 200)
    assert_equal 100, size.width
    assert_equal 200, size.height
    assert_equal [100, 200], size.to_a
  end

  def test_logical_size
    size = Ranma::LogicalSize.new(1.5, 2.5)
    assert_equal 1.5, size.width
    assert_equal 2.5, size.height
    assert_equal [1.5, 2.5], size.to_a
  end

  def test_physical_position
    pos = Ranma::PhysicalPosition.new(10, 20)
    assert_equal 10, pos.x
    assert_equal 20, pos.y
    assert_equal [10, 20], pos.to_a
  end

  def test_logical_position
    pos = Ranma::LogicalPosition.new(1.5, 2.5)
    assert_equal 1.5, pos.x
    assert_equal 2.5, pos.y
    assert_equal [1.5, 2.5], pos.to_a
  end

  def test_physical_size_inspect
    size = Ranma::PhysicalSize.new(800, 600)
    assert_match(/PhysicalSize/, size.inspect)
  end

  def test_logical_size_inspect
    size = Ranma::LogicalSize.new(800.0, 600.0)
    assert_match(/LogicalSize/, size.inspect)
  end
end

class TestAppApiSurface < Minitest::Test
  def test_app_class_exists
    assert_kind_of Class, Ranma::App
  end

  def test_app_has_start_method
    assert_respond_to Ranma::App, :start
  end

  def test_app_has_exit_method
    assert_respond_to Ranma::App, :exit
  end

  def test_app_has_request_redraw_method
    assert_respond_to Ranma::App, :request_redraw
  end

  def test_app_has_on_menu_event_method
    assert_respond_to Ranma::App, :on_menu_event
  end

  def test_app_has_on_tray_event_method
    assert_respond_to Ranma::App, :on_tray_event
  end

  def test_app_window_class_exists
    assert_kind_of Class, Ranma::AppWindow
  end
end

class TestMenuApiSurface < Minitest::Test
  def test_menu_class_exists
    assert_kind_of Class, Ranma::Menu
  end

  def test_submenu_class_exists
    assert_kind_of Class, Ranma::Submenu
  end

  def test_menu_item_class_exists
    assert_kind_of Class, Ranma::MenuItem
  end

  def test_check_menu_item_class_exists
    assert_kind_of Class, Ranma::CheckMenuItem
  end

  def test_predefined_menu_item_class_exists
    assert_kind_of Class, Ranma::PredefinedMenuItem
  end

  def test_menu_new
    menu = Ranma::Menu.new
    assert_kind_of Ranma::Menu, menu
    refute_nil menu.id
  end

  def test_submenu_new
    submenu = Ranma::Submenu.new("File", true)
    assert_kind_of Ranma::Submenu, submenu
    assert_equal "File", submenu.text
    assert submenu.enabled?
  end

  def test_menu_item_new
    item = Ranma::MenuItem.new("Open", true)
    assert_kind_of Ranma::MenuItem, item
    assert_equal "Open", item.text
    assert item.enabled?
  end

  def test_check_menu_item_new
    item = Ranma::CheckMenuItem.new("Bold", true, false)
    assert_kind_of Ranma::CheckMenuItem, item
    assert_equal "Bold", item.text
    assert item.enabled?
    refute item.checked?
  end

  def test_predefined_separator
    item = Ranma::PredefinedMenuItem.separator
    assert_kind_of Ranma::PredefinedMenuItem, item
  end

  def test_predefined_quit
    item = Ranma::PredefinedMenuItem.quit(nil)
    assert_kind_of Ranma::PredefinedMenuItem, item
  end

  def test_predefined_about
    item = Ranma::PredefinedMenuItem.about(nil)
    assert_kind_of Ranma::PredefinedMenuItem, item
  end

  def test_predefined_copy
    item = Ranma::PredefinedMenuItem.copy(nil)
    assert_kind_of Ranma::PredefinedMenuItem, item
  end

  def test_menu_append
    menu = Ranma::Menu.new
    submenu = Ranma::Submenu.new("File", true)
    menu.append(submenu)  # should not raise
  end

  def test_submenu_append
    submenu = Ranma::Submenu.new("File", true)
    item = Ranma::MenuItem.new("Open", true)
    submenu.append(item)  # should not raise
  end
end

class TestTrayApiSurface < Minitest::Test
  def test_tray_icon_class_exists
    assert_kind_of Class, Ranma::TrayIcon
  end

  def test_tray_icon_new
    tray = Ranma::TrayIcon.new
    assert_kind_of Ranma::TrayIcon, tray
    refute_nil tray.id
  end

  def test_tray_icon_set_tooltip
    tray = Ranma::TrayIcon.new
    tray.set_tooltip("Test")  # should not raise
  end
end

class TestThemeApiSurface < Minitest::Test
  def test_theme_class_exists
    assert_kind_of Class, Ranma::Theme
  end

  def test_theme_detect
    result = Ranma::Theme.detect
    assert_includes [:dark, :light, :unspecified], result
  end
end

class TestVideoModeApiSurface < Minitest::Test
  def test_video_mode_class_exists
    assert_kind_of Class, Ranma::VideoMode
  end
end

class TestClipboardApiSurface < Minitest::Test
  def test_clipboard_class_exists
    assert_kind_of Class, Ranma::Clipboard
  end

  def test_clipboard_has_get_text
    assert_respond_to Ranma::Clipboard, :get_text
  end

  def test_clipboard_has_set_text
    assert_respond_to Ranma::Clipboard, :set_text
  end

  def test_clipboard_has_clear
    assert_respond_to Ranma::Clipboard, :clear
  end

  def test_clipboard_roundtrip
    Ranma::Clipboard.set_text("ranma_test_123")
    assert_equal "ranma_test_123", Ranma::Clipboard.get_text
  end
end

class TestHotKeyApiSurface < Minitest::Test
  def test_hotkey_class_exists
    assert_kind_of Class, Ranma::HotKey
  end

  def test_hotkey_new
    hotkey = Ranma::HotKey.new([:control, :shift], :a)
    assert_kind_of Ranma::HotKey, hotkey
    refute_nil hotkey.id
  end

  def test_hotkey_inspect
    hotkey = Ranma::HotKey.new([:control], :b)
    assert_match(/HotKey/, hotkey.inspect)
  end
end

class TestWebViewApiSurface < Minitest::Test
  def test_webview_class_exists
    assert_kind_of Class, Ranma::WebView
  end
end

class TestGpuSurfaceApiSurface < Minitest::Test
  def test_gpu_surface_class_exists
    assert_kind_of Class, Ranma::GpuSurface
  end
end

class TestPainterApiSurface < Minitest::Test
  def test_painter_class_exists
    assert_kind_of Class, Ranma::Painter
  end

  def test_painter_style_class_exists
    assert_kind_of Class, Ranma::PainterStyle
  end

  def test_painter_shadow_class_exists
    assert_kind_of Class, Ranma::PainterShadow
  end

  def test_painter_font_metrics_class_exists
    assert_kind_of Class, Ranma::PainterFontMetrics
  end

  def test_painter_style_new
    style = Ranma::PainterStyle.new(
      fill_color: "#ff0000",
      stroke_color: "#00ff00",
      stroke_width: 2.0,
      font_family: "Arial",
      font_size: 14.0,
      border_radius: 4.0
    )
    assert_kind_of Ranma::PainterStyle, style
    assert_equal "#ff0000", style.fill_color
    assert_equal "#00ff00", style.stroke_color
    assert_equal 2.0, style.stroke_width
    assert_equal "Arial", style.font_family
    assert_equal 14.0, style.font_size
    assert_equal 4.0, style.border_radius
  end

  def test_painter_shadow_new
    shadow = Ranma::PainterShadow.new(
      color: "#00000080",
      offset_x: 2.0,
      offset_y: 3.0,
      blur_radius: 5.0
    )
    assert_kind_of Ranma::PainterShadow, shadow
    assert_equal "#00000080", shadow.color
    assert_equal 2.0, shadow.offset_x
    assert_equal 3.0, shadow.offset_y
    assert_equal 5.0, shadow.blur_radius
  end
end
