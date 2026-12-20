class FieldFormBuilder < ActionView::Helpers::FormBuilder
  def field(attribute, unit: nil, prefix: nil, hint: nil, &block)
    error_id = field_id(attribute, :error)
    hint_id = field_id(attribute, :hint)
    described_by = [ (hint_id if hint), (error_id if errors_on?(attribute)) ].compact.join(" ").presence
    input = @template.capture({ aria: { invalid: errors_on?(attribute) || nil, describedby: described_by } }, &block)

    @template.tag.div(class: "field") do
      @template.safe_join([
        label(attribute),
        @template.tag.div(@template.safe_join([ affix(prefix), input, affix(unit) ].compact), class: "control"),
        (@template.tag.p(hint, id: hint_id, class: "hint") if hint),
        error(attribute)
      ].compact)
    end
  end

  def error(attribute)
    return unless errors_on?(attribute)

    @template.tag.p(object.errors.full_messages_for(attribute).join(". "), id: field_id(attribute, :error), class: "error")
  end

  private

  def errors_on?(attribute) = object.present? && object.errors.include?(attribute)

  def affix(text)
    @template.tag.span(text, class: "affix") if text
  end
end
