module BrewRecipesHelper
  def brew_time(seconds)
    minutes, rest = seconds.divmod(60)
    return "#{rest} sec" if minutes.zero?

    rest.zero? ? "#{minutes} min" : "#{minutes} min #{rest} sec"
  end

  def brew_method_name(key) = t(key, scope: :brew_methods)

  def brew_method_options
    BrewRecipe.brew_rules.keys.map { |key| [ brew_method_name(key), key ] }
  end

  def grind_size_options
    BrewRecipe::GRIND_SIZES.map { |key| [ key.humanize, key ] }
  end

  def brew_rule_texts
    BrewRecipe.brew_rules.transform_values { |ranges| ranges.transform_values { |range| range_text(range) } }
  end

  def rule_hint(recipe, attribute)
    range = BrewRecipe.brew_rules.dig(recipe.brew_method, attribute)
    tag.p(range && "Recommended #{range_text(range)}", class: "hint", data: { brew_rules_target: "hint", attribute: attribute })
  end
end
