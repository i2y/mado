require_relative "../lib/ranma"

Ranma::App.start do
  window = Ranma::AppWindow.new(
    title: "Hello Ranma!",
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
