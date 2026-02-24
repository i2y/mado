require_relative "../lib/ranma"

Ranma::App.start do
  window = Ranma::AppWindow.new(
    title: "Event Handling Example",
    inner_size: Ranma::LogicalSize.new(800, 600)
  )

  window.on_event do |event|
    case event[:type]
    when :close_requested
      puts "Window close requested"
      Ranma::App.exit
    when :resized
      puts "Resized: #{event[:width]}x#{event[:height]}"
    when :moved
      puts "Moved: (#{event[:x]}, #{event[:y]})"
    when :focused
      puts "Focused: #{event[:focused]}"
    when :keyboard_input
      puts "Key: #{event[:key_code]} #{event[:state]}"
    when :mouse_input
      puts "Mouse: #{event[:button]} #{event[:state]}"
    end
  end

  window.visible = true
end
