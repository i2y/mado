require_relative "../lib/mado"

# Clipboard example: get, set, clear
puts "=== Mado Clipboard Example ==="

# Set text
Mado::Clipboard.set_text("Hello from Mado!")
puts "Set clipboard: 'Hello from Mado!'"

# Get text
text = Mado::Clipboard.get_text
puts "Got clipboard: '#{text}'"

# Clear
Mado::Clipboard.clear
puts "Clipboard cleared"

begin
  text = Mado::Clipboard.get_text
  puts "After clear: '#{text}'"
rescue => e
  puts "After clear: (empty or error: #{e.message})"
end
