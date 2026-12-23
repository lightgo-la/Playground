package com.example.demo

import demo.app.shared.generated.resources.*
import org.jetbrains.compose.resources.StringArrayResource
import org.jetbrains.compose.resources.StringResource

enum class UseCategory(val label: StringResource) {
    DRINKS(Res.string.drinks),
    DESSERTS(Res.string.desserts),
    LEFTOVERS(Res.string.leftovers),
}

class CoffeeUse(
    val id: String,
    val category: UseCategory,
    val name: StringResource,
    val summary: StringResource,
    val items: StringArrayResource,
    val steps: StringArrayResource,
    val note: StringResource? = null,
)

val coffeeUses = listOf(
    CoffeeUse(
        "latte", UseCategory.DRINKS,
        Res.string.latte, Res.string.latte_summary, Res.array.latte_items, Res.array.latte_steps,
    ),
    CoffeeUse(
        "iced_americano", UseCategory.DRINKS,
        Res.string.iced_americano, Res.string.iced_americano_summary,
        Res.array.iced_americano_items, Res.array.iced_americano_steps,
    ),
    CoffeeUse(
        "cafe_au_lait", UseCategory.DRINKS,
        Res.string.cafe_au_lait, Res.string.cafe_au_lait_summary,
        Res.array.cafe_au_lait_items, Res.array.cafe_au_lait_steps,
    ),
    CoffeeUse(
        "coffee_tonic", UseCategory.DRINKS,
        Res.string.coffee_tonic, Res.string.coffee_tonic_summary,
        Res.array.coffee_tonic_items, Res.array.coffee_tonic_steps,
    ),
    CoffeeUse(
        "affogato", UseCategory.DESSERTS,
        Res.string.affogato, Res.string.affogato_summary, Res.array.affogato_items, Res.array.affogato_steps,
    ),
    CoffeeUse(
        "coffee_jelly", UseCategory.DESSERTS,
        Res.string.coffee_jelly, Res.string.coffee_jelly_summary,
        Res.array.coffee_jelly_items, Res.array.coffee_jelly_steps,
    ),
    CoffeeUse(
        "coffee_ice", UseCategory.LEFTOVERS,
        Res.string.coffee_ice, Res.string.coffee_ice_summary,
        Res.array.coffee_ice_items, Res.array.coffee_ice_steps,
    ),
    CoffeeUse(
        "deodorizer", UseCategory.LEFTOVERS,
        Res.string.deodorizer, Res.string.deodorizer_summary,
        Res.array.deodorizer_items, Res.array.deodorizer_steps, Res.string.deodorizer_note,
    ),
    CoffeeUse(
        "scrub", UseCategory.LEFTOVERS,
        Res.string.scrub, Res.string.scrub_summary, Res.array.scrub_items, Res.array.scrub_steps, Res.string.scrub_note,
    ),
    CoffeeUse(
        "compost", UseCategory.LEFTOVERS,
        Res.string.compost, Res.string.compost_summary,
        Res.array.compost_items, Res.array.compost_steps, Res.string.compost_note,
    ),
)
