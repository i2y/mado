require "minitest/autorun"
require_relative "../lib/mado"

class TestDpiTypes < Minitest::Test
  def test_physical_size
    size = Mado::PhysicalSize.new(100, 200)
    assert_equal 100, size.width
    assert_equal 200, size.height
    assert_equal [100, 200], size.to_a
  end

  def test_logical_size
    size = Mado::LogicalSize.new(1.5, 2.5)
    assert_equal 1.5, size.width
    assert_equal 2.5, size.height
    assert_equal [1.5, 2.5], size.to_a
  end

  def test_physical_position
    pos = Mado::PhysicalPosition.new(10, 20)
    assert_equal 10, pos.x
    assert_equal 20, pos.y
    assert_equal [10, 20], pos.to_a
  end

  def test_logical_position
    pos = Mado::LogicalPosition.new(1.5, 2.5)
    assert_equal 1.5, pos.x
    assert_equal 2.5, pos.y
    assert_equal [1.5, 2.5], pos.to_a
  end

  def test_physical_size_inspect
    size = Mado::PhysicalSize.new(800, 600)
    assert_match(/PhysicalSize/, size.inspect)
  end

  def test_logical_size_inspect
    size = Mado::LogicalSize.new(800.0, 600.0)
    assert_match(/LogicalSize/, size.inspect)
  end
end

class TestAppApiSurface < Minitest::Test
  def test_app_class_exists
    assert_kind_of Class, Mado::App
  end

  def test_app_has_start_method
    assert_respond_to Mado::App, :start
  end

  def test_app_has_exit_method
    assert_respond_to Mado::App, :exit
  end

  def test_app_has_request_redraw_method
    assert_respond_to Mado::App, :request_redraw
  end

  def test_app_has_on_menu_event_method
    assert_respond_to Mado::App, :on_menu_event
  end

  def test_app_has_on_tray_event_method
    assert_respond_to Mado::App, :on_tray_event
  end

  def test_app_window_class_exists
    assert_kind_of Class, Mado::AppWindow
  end
end

class TestMenuApiSurface < Minitest::Test
  def test_menu_class_exists
    assert_kind_of Class, Mado::Menu
  end

  def test_submenu_class_exists
    assert_kind_of Class, Mado::Submenu
  end

  def test_menu_item_class_exists
    assert_kind_of Class, Mado::MenuItem
  end

  def test_check_menu_item_class_exists
    assert_kind_of Class, Mado::CheckMenuItem
  end

  def test_predefined_menu_item_class_exists
    assert_kind_of Class, Mado::PredefinedMenuItem
  end

  def test_menu_new
    menu = Mado::Menu.new
    assert_kind_of Mado::Menu, menu
    refute_nil menu.id
  end

  def test_submenu_new
    submenu = Mado::Submenu.new("File", true)
    assert_kind_of Mado::Submenu, submenu
    assert_equal "File", submenu.text
    assert submenu.enabled?
  end

  def test_menu_item_new
    item = Mado::MenuItem.new("Open", true)
    assert_kind_of Mado::MenuItem, item
    assert_equal "Open", item.text
    assert item.enabled?
  end

  def test_check_menu_item_new
    item = Mado::CheckMenuItem.new("Bold", true, false)
    assert_kind_of Mado::CheckMenuItem, item
    assert_equal "Bold", item.text
    assert item.enabled?
    refute item.checked?
  end

  def test_predefined_separator
    item = Mado::PredefinedMenuItem.separator
    assert_kind_of Mado::PredefinedMenuItem, item
  end

  def test_predefined_quit
    item = Mado::PredefinedMenuItem.quit(nil)
    assert_kind_of Mado::PredefinedMenuItem, item
  end

  def test_predefined_about
    item = Mado::PredefinedMenuItem.about(nil)
    assert_kind_of Mado::PredefinedMenuItem, item
  end

  def test_predefined_copy
    item = Mado::PredefinedMenuItem.copy(nil)
    assert_kind_of Mado::PredefinedMenuItem, item
  end

  def test_menu_append
    menu = Mado::Menu.new
    submenu = Mado::Submenu.new("File", true)
    menu.append(submenu)  # should not raise
  end

  def test_submenu_append
    submenu = Mado::Submenu.new("File", true)
    item = Mado::MenuItem.new("Open", true)
    submenu.append(item)  # should not raise
  end
end

class TestTrayApiSurface < Minitest::Test
  def test_tray_icon_class_exists
    assert_kind_of Class, Mado::TrayIcon
  end

  def test_tray_icon_new
    tray = Mado::TrayIcon.new
    assert_kind_of Mado::TrayIcon, tray
    refute_nil tray.id
  end

  def test_tray_icon_set_tooltip
    tray = Mado::TrayIcon.new
    tray.set_tooltip("Test")  # should not raise
  end
end

class TestThemeApiSurface < Minitest::Test
  def test_theme_class_exists
    assert_kind_of Class, Mado::Theme
  end

  def test_theme_detect
    result = Mado::Theme.detect
    assert_includes [:dark, :light, :unspecified], result
  end
end

class TestVideoModeApiSurface < Minitest::Test
  def test_video_mode_class_exists
    assert_kind_of Class, Mado::VideoMode
  end
end

class TestClipboardApiSurface < Minitest::Test
  def test_clipboard_class_exists
    assert_kind_of Class, Mado::Clipboard
  end

  def test_clipboard_has_get_text
    assert_respond_to Mado::Clipboard, :get_text
  end

  def test_clipboard_has_set_text
    assert_respond_to Mado::Clipboard, :set_text
  end

  def test_clipboard_has_clear
    assert_respond_to Mado::Clipboard, :clear
  end

  def test_clipboard_roundtrip
    Mado::Clipboard.set_text("mado_test_123")
    assert_equal "mado_test_123", Mado::Clipboard.get_text
  end
end

class TestHotKeyApiSurface < Minitest::Test
  def test_hotkey_class_exists
    assert_kind_of Class, Mado::HotKey
  end

  def test_hotkey_new
    hotkey = Mado::HotKey.new([:control, :shift], :a)
    assert_kind_of Mado::HotKey, hotkey
    refute_nil hotkey.id
  end

  def test_hotkey_inspect
    hotkey = Mado::HotKey.new([:control], :b)
    assert_match(/HotKey/, hotkey.inspect)
  end
end

class TestWebViewApiSurface < Minitest::Test
  def test_webview_class_exists
    assert_kind_of Class, Mado::WebView
  end
end

class TestGpuSurfaceApiSurface < Minitest::Test
  def test_gpu_surface_class_exists
    assert_kind_of Class, Mado::GpuSurface
  end
end

class TestPainterApiSurface < Minitest::Test
  def test_painter_class_exists
    assert_kind_of Class, Mado::Painter
  end

  def test_painter_style_class_exists
    assert_kind_of Class, Mado::PainterStyle
  end

  def test_painter_shadow_class_exists
    assert_kind_of Class, Mado::PainterShadow
  end

  def test_painter_font_metrics_class_exists
    assert_kind_of Class, Mado::PainterFontMetrics
  end

  def test_painter_style_new
    style = Mado::PainterStyle.new(
      fill_color: "#ff0000",
      stroke_color: "#00ff00",
      stroke_width: 2.0,
      font_family: "Arial",
      font_size: 14.0,
      border_radius: 4.0
    )
    assert_kind_of Mado::PainterStyle, style
    assert_equal "#ff0000", style.fill_color
    assert_equal "#00ff00", style.stroke_color
    assert_equal 2.0, style.stroke_width
    assert_equal "Arial", style.font_family
    assert_equal 14.0, style.font_size
    assert_equal 4.0, style.border_radius
  end

  def test_painter_shadow_new
    shadow = Mado::PainterShadow.new(
      color: "#00000080",
      offset_x: 2.0,
      offset_y: 3.0,
      blur_radius: 5.0
    )
    assert_kind_of Mado::PainterShadow, shadow
    assert_equal "#00000080", shadow.color
    assert_equal 2.0, shadow.offset_x
    assert_equal 3.0, shadow.offset_y
    assert_equal 5.0, shadow.blur_radius
  end
end
