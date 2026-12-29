# Showcase

[The guide](README.md)

Twelve small apps in one window: music, messages, weather, photos, tasks, files, a
plant nursery, a club, a bakery, waterworks, settings and a studio to play with the glass. [Their code](../../examples/showcase/src/apps) is a good place to copy
from.

```sh
git clone https://github.com/thirawat27/Alovira
cd Alovira
cargo run --release -p showcase
```

| | |
|---|---|
| ![Another city, one more on the list, and Fahrenheit](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/weather.webp) | ![Glass that bends more, magnifies and turns thick](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/glass.webp) |
| ![Pictures get a tint and more light](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/photos.webp) | ![Switches, a color, and everything turns dark](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/settings.webp) |
| ![A large table, an order, panes to arrange and a guide](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/nursery.webp) | ![A message is sent and answered](https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/messages.webp) |

Drop a picture on the window to use it as the wallpaper. This saves pictures of every page
without opening a window:

```sh
cargo run --release -p showcase -- --capture captures
```

The films above were made by the showcase as well. This needs `ffmpeg`:

```sh
cargo run --release -p showcase -- --film films
```

These show a timer that floats on the desktop, and measure what every page costs:

```sh
cargo run --release -p showcase -- --float
cargo run --release -p showcase -- --bench bench.txt
```
