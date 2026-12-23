import org.jetbrains.compose.desktop.application.dsl.TargetFormat

plugins {
    alias(libs.plugins.kotlinJvm)
    alias(libs.plugins.composeMultiplatform)
    alias(libs.plugins.composeCompiler)
}

dependencies {
    implementation(project(":app:shared"))

    implementation(libs.compose.ui)
    implementation(libs.kotlinx.coroutinesSwing)

    implementation(libs.compose.uiToolingPreview)
}

compose.desktop {
    application {
        mainClass = "com.example.demo.MainKt"

        nativeDistributions {
            targetFormats(TargetFormat.Dmg, TargetFormat.Msi, TargetFormat.Deb)
            packageName = "Coffee Guide"
            packageVersion = "1.0.0"
            description = "Coffee brewing guide with a timer"
            vendor = "lightgo-la"
            copyright = "Copyright (c) 2026 lightgo-la. MIT License."
            licenseFile.set(rootProject.file("LICENSE"))

            windows {
                iconFile.set(project.file("icons/coffee.ico"))
                menu = true
                shortcut = true
                // Lets a newer installer replace an older one, so it must never change.
                upgradeUuid = "8ddad677-19fa-49db-a0c6-f143d8376b67"
            }
            macOS {
                iconFile.set(project.file("icons/coffee.icns"))
                bundleID = "io.github.lightgo-la.coffeeguide"
            }
            linux {
                iconFile.set(project.file("icons/coffee.png"))
                packageName = "coffee-guide"
            }
        }
    }
}
