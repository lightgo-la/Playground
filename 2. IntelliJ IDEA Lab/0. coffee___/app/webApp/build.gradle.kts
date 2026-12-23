import org.jetbrains.kotlin.gradle.ExperimentalWasmDsl
import org.jetbrains.kotlin.gradle.targets.js.webpack.KotlinWebpack
import org.jetbrains.kotlin.gradle.targets.js.webpack.KotlinWebpackConfig

plugins {
    alias(libs.plugins.kotlinMultiplatform)
    alias(libs.plugins.composeMultiplatform)
    alias(libs.plugins.composeCompiler)
}

kotlin {
    js {
        browser { webpackTask { noSourceMapsInProduction() } }
        binaries.executable()
    }

    @OptIn(ExperimentalWasmDsl::class)
    wasmJs {
        browser { webpackTask { noSourceMapsInProduction() } }
        binaries.executable()
    }

    sourceSets {
        commonMain.dependencies {
            implementation(project(":app:shared"))

            implementation(libs.compose.ui)
            implementation(libs.compose.components.resources)
        }
        webMain.dependencies {
            implementation(libs.wrappers.browser)
        }
    }
}

/** The published site needs no map back to the Kotlin sources. */
fun KotlinWebpack.noSourceMapsInProduction() {
    if (mode == KotlinWebpackConfig.Mode.PRODUCTION) sourceMaps = false
}
