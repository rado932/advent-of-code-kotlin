plugins {
    kotlin("jvm") version "2.1.10"
}

repositories {
    mavenCentral()
}

dependencies {
    // Z3 with bundled native libraries
    implementation("tools.aqua:z3-turnkey:4.14.1")
    // or a slightly older stable: implementation("tools.aqua:z3-turnkey:4.12.4")
}

sourceSets {
    named("main") {
        java.srcDirs("src")
    }
}

tasks.wrapper {
    gradleVersion = "8.10.2"
}
