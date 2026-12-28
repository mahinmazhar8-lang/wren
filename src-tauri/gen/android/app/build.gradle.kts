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

val keystore = Properties().apply {
    val f = rootProject.file("keystore.properties")
    if (f.exists()) f.inputStream().use { load(it) }
}

val admob = Properties().apply { rootProject.file("admob.properties").inputStream().use { load(it) } }

android {
    compileSdk = 37
    // Compressed engines make a smaller file to download and share.
    packaging {
        jniLibs.useLegacyPackaging = true
        // smaller download: the app's code is stored compressed too
        dex.useLegacyPackaging = true
    }
    if (keystore.isNotEmpty()) {
        signingConfigs.create("release") {
            storeFile = rootProject.file(keystore.getProperty("storeFile"))
            storePassword = keystore.getProperty("password")
            keyAlias = keystore.getProperty("keyAlias")
            keyPassword = keystore.getProperty("password")
        }
    }
    namespace = "app.wren.mobile"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "app.wren.mobile"
        manifestPlaceholders["admobAppId"] = admob.getProperty("appId").trim()
        buildConfigField("String", "ADMOB_BANNER", "\"${admob.getProperty("bannerId").trim()}\"")
        buildConfigField("String", "ADMOB_CARD", "\"${(admob.getProperty("cardId") ?: admob.getProperty("bannerId")).trim()}\"")
        minSdk = 28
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
            signingConfig = signingConfigs.findByName("release")
            // Not shrunk: shrinking saves a few MB, but it removed classes that libraries make by name,
            // and the app then stopped as soon as it opened.
            optimization {
               enable = false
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
    implementation("com.google.android.gms:play-services-ads:25.6.0")
    implementation("com.google.android.ump:user-messaging-platform:4.0.0")
    // runs Wren's own voice (called from Rust); 1.23.2 is the smallest version that can
    implementation("com.microsoft.onnxruntime:onnxruntime-android:1.23.2")
    // reads text in photos; the recogniser is inside the app and works offline
    implementation("com.google.mlkit:text-recognition:16.0.1")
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

// The NDK's C++ library comes with debug data the app never uses; leaving it out makes the download 2 MB smaller.
System.getenv("NDK_HOME")?.let { ndk ->
    tasks.matching { it.name.startsWith("strip") && it.name.endsWith("ReleaseDebugSymbols") }.configureEach {
        val out = outputs.files
        doLast {
            val strip = File(ndk, "toolchains/llvm/prebuilt").walkTopDown().maxDepth(3).first { it.name.startsWith("llvm-strip") }.path
            out.asFileTree.filter { it.name == "libc++_shared.so" }.forEach {
                check(ProcessBuilder(strip, "--strip-unneeded", it.path).inheritIO().start().waitFor() == 0) { "Could not strip ${it.name}" }
            }
        }
    }
}
