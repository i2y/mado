require_relative "../lib/ranma"

# Clipboard example: get, set, clear
puts "=== Ranma Clipboard Example ==="

# Set text
Ranma::Clipboard.set_text("Hello from Ranma!")
puts "Set clipboard: 'Hello from Ranma!'"

# Get text
text = Ranma::Clipboard.get_text
puts "Got clipboard: '#{text}'"

# Clear
Ranma::Clipboard.clear
puts "Clipboard cleared"

begin
  text = Ranma::Clipboard.get_text
  puts "After clear: '#{text}'"
rescue => e
  puts "After clear: (empty or error: #{e.message})"
end
