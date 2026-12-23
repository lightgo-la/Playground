package com.example.demo

import java.io.File
import kotlin.test.Test
import kotlin.test.assertTrue

class OpenSourceTest {
    @Test
    fun everyLicenseFileIsThere() {
        for (file in openSource.mapNotNull { it.file }) {
            assertTrue(File("src/commonMain/composeResources/files/licenses/$file").length() > 0, file)
        }
    }
}
