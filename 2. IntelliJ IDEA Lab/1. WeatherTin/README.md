# WeatherTin

A weather app that also suggests a coffee for the weather. One Kotlin codebase runs on Android, iOS, the web and the
desktop, with an optional server.

![WeatherTin in a wide window: saved places beside the forecast, a coffee and colors to wear](docs/wide.png)

| Forecast | Hours and days | Places |
|---|---|---|
| ![Current weather, coffee and colors to wear on a narrow screen](docs/phone-forecast.png) | ![Hourly and daily forecast](docs/phone-details.png) | ![Saved places with their weather](docs/phone-places.png) |

- Search for cities, save several, and switch between them. The last forecast is kept for when you are offline.
- Current weather, the next 24 hours, 7 days, humidity, wind, UV index, sunrise and sunset.
- A coffee, a clothing color tone with three swatches, and what to wear, chosen from the sky and how warm it feels.
- °C and m/s, or °F and mph. The app is in English.

Weather and place data come from [Open-Meteo](https://open-meteo.com) (CC BY 4.0). No key is needed, but its free service
is for non-commercial use only.

### Code

- [/core](./core/src/commonMain/kotlin): the forecast model, the Open-Meteo client, the coffee and clothing rules.
- [/app/shared](./app/shared/src/commonMain/kotlin): the screens and `WeatherViewModel`. Texts are in `composeResources`.
- `/app/androidApp`, `/app/desktopApp`, `/app/webApp`, `/app/iosApp`: the entry points, each with its own storage.
- [/server](./server/src/main/kotlin): the same data over HTTP, cached (forecasts 10 minutes, places 1 day).

### Server

The apps read Open-Meteo directly. To share one cache between several apps, start the server and enter its address under
Settings, such as `http://localhost:8080` (`http://10.0.2.2:8080` from the Android emulator). Android release builds and
iOS accept only `https` addresses.

- `GET /api/places?q=Seoul`
- `GET /api/forecast?lat=37.57&lon=126.98`
- `GET /health`

### Running the apps

Use the run configurations provided by the run widget in your IDE's toolbar. You can also use these commands and
options:

- Android app: `./gradlew :app:androidApp:assembleDebug`
- Desktop app:
    - Hot reload: `./gradlew :app:desktopApp:hotRun --auto`
    - Standard run: `./gradlew :app:desktopApp:run`
- Server: `./gradlew :server:run`
- Web app:
    - Wasm target (faster, modern browsers): `./gradlew :app:webApp:wasmJsBrowserDevelopmentRun`
    - JS target (slower, supports older browsers): `./gradlew :app:webApp:jsBrowserDevelopmentRun`
- iOS app: open the [/app/iosApp](./app/iosApp) directory in Xcode and run it from there.

### Running tests

Use the run button in your IDE's editor gutter, or run tests using Gradle tasks:

- Android tests: `./gradlew :app:shared:testAndroidHostTest`
- Desktop tests: `./gradlew :app:shared:jvmTest`
- Server tests: `./gradlew :server:test`
- Web tests:
    - Wasm target: `./gradlew :app:shared:wasmJsTest`
    - JS target: `./gradlew :app:shared:jsTest`
- iOS tests: `./gradlew :app:shared:iosSimulatorArm64Test`

The browser tests need Chrome.

### License

[MIT](./LICENSE), except the font. The web app ships Noto Sans KR, which stays under the
[SIL Open Font License 1.1](./app/webApp/src/webMain/resources/licenses/noto-sans-kr.txt).
