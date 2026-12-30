import java.util.Properties
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

// btleplug bringt einen Java-Teil mit, der zur Rust-Version passen muss. Er kommt deshalb direkt aus dem Paket, das Cargo benutzt.
val btleplug: File = run {
    val aus = providers.exec {
        workingDir = file("../../../..")
        commandLine("cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", "aarch64-linux-android")
    }.standardOutput.asText.get()
    val pakete = (groovy.json.JsonSlurper().parseText(aus) as Map<*, *>)["packages"] as List<*>
    val paket = pakete.map { it as Map<*, *> }.first { it["name"] == "btleplug" }
    File(paket["manifest_path"] as String).parentFile.resolve("src/droidplug/java/src/main/java")
}

// Schlüssel für veröffentlichte Fassungen; fehlt er, unterschreibt der Prüfschlüssel. Siehe CONTRIBUTING.md.
val schluessel = System.getenv("TORNANTE_SCHLUESSEL")

android {
    sourceSets["main"].java.srcDir(btleplug)
    signingConfigs {
        if (!schluessel.isNullOrEmpty()) create("veroeffentlicht") {
            storeFile = file(schluessel)
            storePassword = System.getenv("TORNANTE_KENNWORT")
            keyAlias = "tornante"
            keyPassword = System.getenv("TORNANTE_KENNWORT")
        }
    }
    compileSdk = 37
    namespace = "io.github.lobmaierleo.tornante"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "io.github.lobmaierleo.tornante"
        minSdk = 24
        targetSdk = 37
        versionCode = tauriProperties.getProperty("tauri.android.versionCode", "1").toInt()
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0")
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {
                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            signingConfig = signingConfigs.findByName("veroeffentlicht") ?: signingConfigs.getByName("debug")
            optimization {
               enable = true
            }
            proguardFiles(
                *fileTree(".") {
                  include("**/*.pro")
                  exclude("build/**")
                }.files.toTypedArray()
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
    buildFeatures {
        buildConfig = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.lifecycle:lifecycle-process:2.10.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

apply(from = file("tauri.build.gradle.kts"))
