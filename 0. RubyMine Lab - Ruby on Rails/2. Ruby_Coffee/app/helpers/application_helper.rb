module ApplicationHelper
  def nav_link(text, path, controller)
    link_to text, path, aria: { current: ("page" if controller_name == controller) }
  end

  def kg(weight) = "#{compact_number(weight)} kg"

  def compact_number(number)
    number_with_precision(number, precision: 3, delimiter: ",", strip_insignificant_zeros: true)
  end

  def range_text(range) = "#{range.begin}–#{range.end}"
end
