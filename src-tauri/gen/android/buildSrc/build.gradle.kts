plugins {
    `kotlin-dsl`
}

gradlePlugin {
    plugins {
        create("pluginsForCoolKids") {
            id = "rust"
            implementationClass = "RustPlugin"
        }
    }
}

repositories {
    google()
    mavenCentral()
}

dependencies {
    compileOnly(gradleApi())
    implementation("com.android.tools.build:gradle:9.5.2")
    // Decides the Kotlin version for the whole project. Google's ads library needs 2.4 or newer.
    implementation("org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21")
}

