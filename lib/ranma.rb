require_relative "ranma/version"
require_relative "ranma/ranma"

module Ranma
  class << self
    alias_method :_run, :run

    def run(&block)
      _run(block)
    end
  end

  class App
    class << self
      alias_method :_start, :start
      alias_method :_on_menu_event, :on_menu_event
      alias_method :_on_tray_event, :on_tray_event

      def start(&block)
        _start(block)
      end

      def on_menu_event(&block)
        _on_menu_event(block)
      end

      def on_tray_event(&block)
        _on_tray_event(block)
      end
    end
  end

  class AppWindow
    alias_method :_on_event, :on_event

    def on_event(&block)
      _on_event(block)
    end
  end

  class WebView
    alias_method :_on_ipc_message, :on_ipc_message
    alias_method :_on_navigation, :on_navigation

    def on_ipc_message(&block)
      _on_ipc_message(block)
    end

    def on_navigation(&block)
      _on_navigation(block)
    end
  end

  class HotKey
    alias_method :_register, :register

    def register(&block)
      _register(block)
    end
  end
end
