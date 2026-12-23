# Coffee Guide

How to brew coffee, and what to do with it afterwards. One Compose Multiplatform app for Android, iOS, desktop and web,
in English and Korean.

- **Brew:** seven methods, from a drip bag to cold brew. Pick a dose and a strength to get the amount of water, then
  follow the timer, which shows how much to pour at each step.
- **Use:** drinks, desserts, and ideas for leftover coffee and grounds.

## Run

| Target  | Command                                               |
|---------|-------------------------------------------------------|
| Desktop | `./gradlew :app:desktopApp:run`                       |
| Web     | `./gradlew :app:webApp:wasmJsBrowserDevelopmentRun`   |
| Android | `./gradlew :app:androidApp:assembleDebug`             |
| iOS     | Open [app/iosApp](app/iosApp) in Xcode (needs a Mac)  |
| Server  | `./gradlew :server:run` (template only, the app does not use it) |

## Test

`./gradlew :core:jvmTest :app:shared:jvmTest :server:test`

## Package

- Desktop installer for the current system: `./gradlew :app:desktopApp:packageDistributionForCurrentOS`
- Web, to `app/webApp/build/dist/wasmJs/productionExecutable`: `./gradlew :app:webApp:wasmJsBrowserDistribution`

## Where things are

- `core`: `Stopwatch`, the timer logic without any UI.
- `app/shared`: the app. Brewing data is in `BrewMethod.kt`, the ideas are in `CoffeeUse.kt`.
- `app/shared/src/commonMain/composeResources`: all text, in `values` (English) and `values-ko` (Korean). Change both
  together; a test compares them.
- `app/androidApp`, `app/iosApp`, `app/desktopApp`, `app/webApp`: entry points.

## Step alerts

A sound says when the next step begins, also while the app is not on screen:

- Android plans exact alarms and shows a notification (`StepAlertReceiver`). Without the exact-alarm permission it
  falls back to ordinary alarms, which Android may deliver late.
- iOS plans local notifications. Not tried on a device yet.
- Desktop keeps running when minimised, and web plans the sounds on the audio clock.

## Font

The web app ships Noto Sans KR, cut down to common characters by `tools/subset_font.py`. It is licensed under the
[SIL Open Font License 1.1](app/shared/src/commonMain/composeResources/files/licenses/noto-sans-kr.txt), which stays with
the font whatever the license of the rest.

## License

[MIT](LICENSE), except the font above. The app lists the open-source code it ships, with the license texts, under
**About this app > Open-source licenses** at the end of the Brew tab. That list is in `About.kt`: keep it up to date
when a dependency is added. The texts are in `app/shared/src/commonMain/composeResources/files/licenses`.

The app collects no data: see the [privacy policy](PRIVACY.md).

## Release

Before any store: check that the name "Coffee Guide" is free there, and that no one holds it as a trademark. The App
Store accepts each name only once.

### Android (Google Play)

1. Make an upload key once, and keep it and its passwords safe. Losing it means asking Google for a new one.

   ```
   keytool -genkeypair -v -keystore upload.jks -alias upload -keyalg RSA -keysize 2048 -validity 10000
   ```

2. Next to `settings.gradle.kts`, add `keystore.properties` (Git ignores it, and `*.jks`):

   ```
   storeFile=upload.jks
   storePassword=...
   keyAlias=upload
   keyPassword=...
   ```

3. `./gradlew :app:androidApp:bundleRelease` makes `app/androidApp/build/outputs/bundle/release/androidApp-release.aab`.
   Release builds are shrunk with R8.

In Play Console:

- **Exact alarms:** declare the app as a timer app for `USE_EXACT_ALARM`. If Google refuses, delete that line from
  `app/shared/src/androidMain/AndroidManifest.xml` and `android:maxSdkVersion="32"` from the
  `SCHEDULE_EXACT_ALARM` line. Users then allow exact alarms under Settings > Apps > Special app access > Alarms &
  reminders; without that the app still works, with ordinary alarms.
- **Data safety:** no data collected, no data shared.
- **Privacy policy:** the address of [PRIVACY.md](PRIVACY.md) in the public repository.
- A personal developer account made after 13 November 2023 must run a closed test with at least 12 testers for 14
  days in a row before it can publish.

### iOS (App Store)

- Needs a Mac and the Apple Developer Program. Put the team ID in `app/iosApp/Configuration/Config.xcconfig`.
- `PrivacyInfo.xcprivacy` declares no tracking, no collected data, and the system calls that Kotlin and Compose make.
  `Info.plist` says the app uses no encryption, so App Store Connect does not ask at each upload.
- In App Store Connect, give the privacy policy address and answer "Data Not Collected".

### Desktop

- Installers are not signed. Windows shows a SmartScreen warning until the MSI is signed with a code-signing
  certificate (`signtool`). macOS blocks the app until it is signed with a Developer ID and notarized, on a Mac.
- The installers show [LICENSE](LICENSE). The bundled Java runtime carries its own licenses in `runtime/legal`.

### Web

`wasmJsBrowserDistribution` makes static files for any web server that sends `.wasm` files as `application/wasm`.
Production builds leave out source maps.
