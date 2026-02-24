require_relative "../lib/ranma"

window = nil

Ranma.run do |event, app|
  case event[:type]
  when :new_events
    window ||= app.create_window(
      title: "Low-Level API Example",
      inner_size: Ranma::LogicalSize.new(800, 600)
    )
  when :window_event
    case event[:event][:type]
    when :close_requested
      :exit
    end
  else
    :wait
  end
end
