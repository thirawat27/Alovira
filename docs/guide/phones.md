# On phones

[The guide](README.md) ·
[Android](#android) ·
[iOS](#ios) ·
[What is covered](#what-is-covered) ·
[What is different](#what-is-different)

A program also runs on Android, drawn with Vulkan by the same code. It was tried in the emulator with
Android 14, and on a phone. It runs on iOS as well, which was only tried in the simulators of iPhone and iPad so far.

## Android

Turn on the feature `android`. It changes nothing on other systems:

```sh
cargo add alovira --features android
```

Android loads a library instead of a program, and `Cargo.toml` asks for one:

```toml
[package]
name = "hello"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib", "rlib"]

[package.metadata.android]
package = "org.example.hello"
build_targets = ["aarch64-linux-android"]

[package.metadata.android.sdk]
min_sdk_version = 28
target_sdk_version = 35

[package.metadata.android.application]
label = "Hello"
theme = "@android:style/Theme.DeviceDefault.NoActionBar"

[package.metadata.android.application.activity]
config_changes = "orientation|screenSize|screenLayout|smallestScreenSize|density|keyboard|keyboardHidden|navigation|touchscreen|uiMode|fontScale|locale|layoutDirection|colorMode|mcc|mnc"
```

The program is in `src/lib.rs`. `android_main!` tells Android where it starts:

```rust,no_run
use alovira::prelude::*;

pub fn main() -> Result<(), Error> {
    let mut name = String::new();
    alovira::run("Hello", move |ui| {
        ui.padded(20.0, |ui| {
            ui.heading("Hello");
            ui.text_field("Your name", &mut name);
        });
    })
}

alovira::android_main!(main);
```

`src/main.rs` with `fn main() -> Result<(), alovira::Error> { hello::main() }` runs the same on the desktop.

`cargo-apk` builds the package. It needs the SDK and the NDK of Android, in the folders that `ANDROID_HOME` and
`ANDROID_NDK_ROOT` name:

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk
cargo apk run --lib
```

Without this `theme` Android keeps room at the top for a bar with the name of the program.

`config_changes` is what the program goes on through. After any other change, such as new colors for the whole phone,
Android wants to start it anew, and it closes instead. Android also ends programs that the user left, without
telling them. So save what matters when it changes, not at the end.

## iOS

An iPhone starts `main`, so the program stays as it is and needs no feature. `cargo build --target
aarch64-apple-ios` builds it on a Mac with Xcode, which also has to pack and sign it. For the simulator the target is
`aarch64-apple-ios-sim`. The function `run` never returns there, and an error at the start goes to the log, in a line
that begins with `alovira:`.

All of this was tried in the simulators of iPhone and iPad, and never on a device.

A program that is built with the SDK of iOS 27 only starts if its `Info.plist` has this part, with the name of a
configuration:

```xml
<key>UIApplicationSceneManifest</key>
<dict>
    <key>UIApplicationSupportsMultipleScenes</key>
    <false/>
    <key>UISceneConfigurations</key>
    <dict>
        <key>UIWindowSceneSessionRoleApplication</key>
        <array>
            <dict>
                <key>UISceneConfigurationName</key>
                <string>Default</string>
            </dict>
        </array>
    </dict>
</dict>
<key>UILaunchScreen</key>
<dict/>
```

Without `UILaunchScreen` the system takes the program for an old one and shows it smaller than the screen. For an iPad,
`UIDeviceFamily` has the numbers 1 and 2, and `UISupportedInterfaceOrientations` names all four directions.

In the simulator a program ends at once with `not supported in the simulator`, because `wgpu-hal` 31.0.1 tries
something there that only real devices can do. Until that is fixed, use a copy of it that does not, next to the
`Cargo.toml` of your program:

```sh
cp -R ~/.cargo/registry/src/*/wgpu-hal-31.0.1 wgpu-hal
sed -i '' 's/^    !is_virtual && !tier1_mac$/    !is_virtual \&\& !tier1_mac \&\& !cfg!(target_abi = "sim")/' wgpu-hal/src/metal/adapter.rs
```

```toml
[patch.crates-io]
wgpu-hal = { path = "wgpu-hal" }
```

## What is covered

The bars, the camera and the keyboard of a phone lie over the program. What a program draws stays out of there by
itself, and so do its dialogs, menus and messages. `ui.ctx.safe_area()` is the free part, and `ui.ctx.screen()` still
the whole one, for a picture that goes to the edges.

In a test, `Viewport::with_insets` covers a part of a window without a phone.

## What is different

- There is one window, as large as the phone makes it. `open_window` opens none, and options for the frame, the place
  and the icon do nothing.
- The key or the gesture that goes back works like Escape, so it closes a dialog or a menu. When there is none,
  it closes the program, and `Program::close_requested` can say no.
- While the user is elsewhere, the program stands still and nothing wakes it. Threads go on until Android stops them.
- A finger that rests on a field opens a menu to cut, copy, paste and select everything. On iOS a keyboard with keys
  only has the shortcut Cmd+V, which joins lines by spaces.
- On Android copying and pasting work only inside of the program, and links do not open. On iOS both reach the system,
  which may ask the user before a program pastes what another one copied.
- File dialogs are answered as if the user closed them, and there is no tray and there are no messages of the system.
- The keyboard of Android writes all languages, and its suggested words, since Android 10. Before that it types what
  single keys can, which leaves out Thai, Chinese, Japanese and Korean, among others.
- With the feature `android-screen-reader`, TalkBack and others read a program since Android 10. A swipe goes
  from one widget to the next, and a double tap uses it. A finger that is laid on a widget does not say its name yet,
  because `winit` keeps those movements to itself. Nobody tried it on a device yet.
- `App::follow_system_theme` follows the phone. The clock in the bar of Android stays white.
- Before iOS 15 the keyboard is not counted in what is covered, so it may hide the field.
