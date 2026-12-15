plugins {
    id("com.android.application") version "9.5.3"
    id("org.jetbrains.kotlin.plugin.compose") version "2.5.0"
    id("org.jetbrains.kotlin.plugin.serialization") version "2.5.0"
}

android {
    namespace = "androidx.compose.material3.samples"
    compileSdk = 37
    compileSdkMinor = 2
    defaultConfig {
        applicationId = "dev.daybrite.materialcatalog.compose"
        minSdk = 26
        targetSdk = 37
        versionCode = 1
        versionName = "1.0"
    }
    buildFeatures { compose = true }
    sourceSets["main"].res.srcDir("../upstream/res")
    sourceSets["main"].kotlin.srcDir("../upstream/samples")
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.compose.material3.adaptive:adaptive-navigation3:1.3.0")
    implementation("androidx.activity:activity-compose:1.13.0")
    implementation("androidx.compose.material3:material3:1.6.0-alpha02")
    implementation("androidx.compose.material3:material3-adaptive-navigation-suite:1.6.0-alpha02")
    implementation("androidx.compose.material:material-icons-extended:1.7.8")
    implementation("androidx.compose.material3.adaptive:adaptive-navigation:1.3.0")
    implementation("androidx.navigation:navigation-compose:2.10.2")
    implementation("androidx.navigation3:navigation3-ui:1.1.0")
    implementation("androidx.graphics:graphics-shapes:1.1.0")
}
