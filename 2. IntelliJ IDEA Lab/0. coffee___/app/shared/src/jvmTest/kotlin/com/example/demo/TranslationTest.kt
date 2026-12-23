package com.example.demo

import org.w3c.dom.Element
import java.awt.Font
import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class TranslationTest {
    /** Each entry with its number of lines, so a step missing from one language is caught too. */
    private fun entries(folder: String): Map<String, Int> {
        val file = File("src/commonMain/composeResources/$folder/strings.xml")
        val nodes = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(file).documentElement.childNodes
        return (0 until nodes.length).mapNotNull { nodes.item(it) as? Element }
            .associate { it.getAttribute("name") to it.getElementsByTagName("item").length }
    }

    /** The web font is cut down to common characters, and a missing one shows up as an empty box. */
    @Test
    fun webFontHasEveryCharacter() {
        val font = Font.createFont(Font.TRUETYPE_FONT, File("../webApp/src/webMain/composeResources/font/NotoSansKR.ttf"))
        val text = listOf("values", "values-ko").joinToString("") {
            File("src/commonMain/composeResources/$it/strings.xml").readText().replace(Regex("<[^>]+>"), "")
        }
        assertEquals(emptySet(), text.filterNot { it.isWhitespace() || font.canDisplay(it) }.toSet())
    }

    @Test
    fun koreanMatchesEnglish() {
        val english = entries("values")
        assertTrue(english.isNotEmpty())
        assertEquals(english, entries("values-ko"))
    }
}
