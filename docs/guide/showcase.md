# Showcase

[The guide](README.md)

Thirteen small apps in one window: music, messages, weather, photos, tasks, files, a
plant nursery, a club, a bakery, waterworks, a cinema, settings and a studio to play with the glass. [Their code](../../examples/showcase/src/apps) is a good place to copy
from.

```sh
git clone https://github.com/thirawat27/Alovira
cd Alovira
cargo run --release -p showcase
```

Drop a picture on the window to use it as the wallpaper. This saves pictures of every page
without opening a window:

```sh
cargo run --release -p showcase -- --capture captures
```

The films below were made by the showcase as well. This needs `ffmpeg`:

```sh
cargo run --release -p showcase -- --film films
```

This films all of it as one long film, chapter by chapter, or only one chapter such as `maps`. The map
of Thailand in it comes from OpenFreeMap, with the data of OpenStreetMap, so it needs the network.
[This is the film](https://github.com/thirawat27/Alovira/blob/main/assets/motion/showcase.mp4):

```sh
cargo run --release -p showcase -- --reel films
```

These show a timer that floats on the desktop, and measure what every page costs:

```sh
cargo run --release -p showcase -- --float
cargo run --release -p showcase -- --bench bench.txt
```

## The fourteen apps

| | |
|---|---|
| **Music**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/queue.webp" width="400" alt="Songs line up, one is taken out, and the next one plays"> | **Messages**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/messages.webp" width="400" alt="A message is sent and answered"> |
| **Weather**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/weather.webp" width="400" alt="Another city, one more on the list, and Fahrenheit"> | **Photos**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/photos.webp" width="400" alt="Pictures get a tint and more light"> |
| **Tasks**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/tasks.webp" width="400" alt="Cards in the columns of a board"> | **Files**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/files.webp" width="400" alt="A long list of files, and what is known about one of them"> |
| **Nursery**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/nursery.webp" width="400" alt="A large table, an order, panes to arrange and a guide"> | **Club**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/club.webp" width="400" alt="The calendar of a rowing club"> |
| **Bakery**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/bakery.webp" width="400" alt="Rings, a funnel and a map of what is sold"> | **Waterworks**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/nodes.webp" width="400" alt="Pumps, tanks and filters as nodes that are linked"> |
| **Cinema**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/cinema.webp" width="400" alt="Seats of a hall, two of them chosen"> | **Settings**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/settings.webp" width="400" alt="Switches, a color, and everything turns dark"> |
| **Glass**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/glass.webp" width="400" alt="Glass that bends more, magnifies and turns thick"> | **Pieces**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/choosing.webp" width="400" alt="Questions, mentions, emojis, weeks and a tree, each on a plate of its own"> |

## For work

| | |
|---|---|
| **Dashboard**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/dashboard.webp" width="400" alt="A dashboard with lines, prices, a histogram and dots"> | **Map**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/map.webp" width="400" alt="Bangkok on a map of OpenStreetMap, with pins and pipes"> |
| **Table and properties**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/pumps.webp" width="400" alt="A table with filters and sums, and the properties of a row"> | **Code**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/code.webp" width="400" alt="Code with colors, numbers and blocks that fold"> |
| **Form and print**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/report.webp" width="400" alt="A form, and the page that it prints"> | **Charts and lists**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/greenhouse.png" width="400" alt="A list with a row pulled aside, beside a picture of a plant and two charts"> |
| **Where money goes**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/takings.webp" width="400" alt="Bands from what came in to where it went, goals, sums by day and waiting times"> | **Counter with codes**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/counter.webp" width="400" alt="A keyboard on the screen, a square code and a barcode"> |

## Conversations and tools

| | |
|---|---|
| **Assistant**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/assistant.webp" width="400" alt="A conversation, the steps of an answer and a permission"> | **Spreadsheet and ribbon**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/spreadsheet.webp" width="400" alt="A table with formulas, and tools in groups"> |
| **JSON, terminal and toolbar**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/tools.webp" width="400" alt="A tree of JSON, the output of a shell and a page with tools above it"> | **Sunburst, film and watermark**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/parts.webp" width="400" alt="A ring of costs in two steps, a moving picture and an invoice marked as a draft"> |
| **Rewind**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/past.webp" width="400" alt="A picture of tiles, and a bar that steps back through every state it had"> | |

## Up close

| | |
|---|---|
| **Shelf of records**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/records.webp" width="400" alt="Records fly from the shelf to the player in an app made with Alovira"> | **Touch**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/touch.webp" width="400" alt="A finger throws a shelf of records, taps one and pulls a slider"> |
| **Windows inside**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/windows.webp" width="400" alt="A note is moved, resized, written and folded"> | **Icons by name**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/icons.webp" width="400" alt="Icons are found by their name, and one is copied"> |
| **Calendar**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/dates.webp" width="400" alt="The first and the last day are chosen in a calendar"> | **Markdown**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/guide.webp" width="400" alt="A finger throws a page made with Markdown"> |
| **Glass drops**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/drops.webp" width="400" alt="Glass drops bend what lies behind them"> | **Inspector**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/inspector.webp" width="400" alt="The inspector tells what the pointer is on"> |
| **Glass in your own renderer**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/embed.png" width="400" alt="A menu of glass that bends the hills behind it"> | **Built in icons**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/icons.png" width="400" alt="All built in icons with their names"> |
| **Panes**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/panes.webp" width="400" alt="Panes are dragged to other places"> | **Banner and filters**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/status.webp" width="400" alt="A banner is closed and filters are chosen"> |
| **Slider and switch**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/controls.webp" width="400" alt="A slider and a switch change a picture"> | **Sorting a table**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/table.webp" width="400" alt="A table is sorted, and a name in it is written anew"> |
| **Form**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/form.webp" width="400" alt="A form that finds places and suggests words"> | **Writing**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/writing.webp" width="400" alt="Words turn bold, and a line of code is added"> |
| **Drops that split**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/share.webp" width="400" alt="A button splits into three drops and back"> | **Board**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/board.webp" width="400" alt="Dragging cards on a board"> |

## Styles and materials

| | |
|---|---|
| **Styles**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/styles.webp" width="400" alt="Six of the styles: flat, bold, soft, editorial, terminal and compact"> | **Materials**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/pictures/materials.png" width="400" alt="The same settings made of six materials"> |
| **Changing the material**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/materials.webp" width="400" alt="The whole window changes its material"> | **Dock**<br><img src="https://raw.githubusercontent.com/thirawat27/Alovira/main/assets/motion/dock.webp" width="400" alt="Pulling the glass mark along the dock"> |
