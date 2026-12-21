// Written by `convert.py` from the files in `svg`. Change those instead.

use alovira_core::{Icon, Layer};

/// Accessibility.
pub const ACCESSIBILITY: Icon = Icon::line("Accessibility", "M10 4.8A2 2 0 1 0 14 4.8A2 2 0 1 0 10 4.8ZM5.5 9.5H18.5M12 9.5V14.5M12 14.5L8.5 21M12 14.5L15.5 21");
/// Air conditioner.
pub const AIR_CONDITIONER: Icon = Icon::line("Air conditioner", "M4.5 5H19.5Q21.5 5 21.5 7V11Q21.5 13 19.5 13H4.5Q2.5 13 2.5 11V7Q2.5 5 4.5 5ZM6 9.7H18M7 16.5V19M12 16.5V20.5M17 16.5V19");
/// Air conditioner, filled.
pub const AIR_CONDITIONER_SOLID: Icon = Icon::layers("Air conditioner, filled", &[Layer::solid("M4.5 5H19.5Q21.5 5 21.5 7V11Q21.5 13 19.5 13H4.5Q2.5 13 2.5 11V7Q2.5 5 4.5 5Z"), Layer::line("M4.5 5H19.5Q21.5 5 21.5 7V11Q21.5 13 19.5 13H4.5Q2.5 13 2.5 11V7Q2.5 5 4.5 5Z"), Layer::line("M6 9.7H18").width(1.8).cut(), Layer::line("M7 16.5V19M12 16.5V20.5M17 16.5V19")]);
/// Airplane mode.
pub const AIRPLANE: Icon = Icon::solid("Airplane mode", "M11.55 1.4L12.45 1.4Q13.8 1.4 13.8 2.75L13.8 7.45Q13.8 8.8 14.96 9.49L21.09 13.14Q22.2 13.8 22.2 15.09L22.2 15.31Q22.2 16.6 20.95 16.27L15.11 14.74Q13.8 14.4 13.73 15.75L13.67 17.05Q13.6 18.4 14.74 19.13L15.55 19.65Q16.4 20.2 16.4 21.21L16.4 21.39Q16.4 22.4 15.42 22.13L13.3 21.56Q12 21.2 10.7 21.56L8.58 22.13Q7.6 22.4 7.6 21.39L7.6 21.21Q7.6 20.2 8.45 19.65L9.26 19.13Q10.4 18.4 10.33 17.05L10.27 15.75Q10.2 14.4 8.89 14.74L3.05 16.27Q1.8 16.6 1.8 15.31L1.8 15.09Q1.8 13.8 2.91 13.14L9.04 9.49Q10.2 8.8 10.2 7.45L10.2 2.75Q10.2 1.4 11.55 1.4Z");
/// Airplane mode, off.
pub const AIRPLANE_OFF: Icon = Icon::layers("Airplane mode, off", &[Layer::solid("M11.55 1.4L12.45 1.4Q13.8 1.4 13.8 2.75L13.8 7.45Q13.8 8.8 14.96 9.49L21.09 13.14Q22.2 13.8 22.2 15.09L22.2 15.31Q22.2 16.6 20.95 16.27L15.11 14.74Q13.8 14.4 13.73 15.75L13.67 17.05Q13.6 18.4 14.74 19.13L15.55 19.65Q16.4 20.2 16.4 21.21L16.4 21.39Q16.4 22.4 15.42 22.13L13.3 21.56Q12 21.2 10.7 21.56L8.58 22.13Q7.6 22.4 7.6 21.39L7.6 21.21Q7.6 20.2 8.45 19.65L9.26 19.13Q10.4 18.4 10.33 17.05L10.27 15.75Q10.2 14.4 8.89 14.74L3.05 16.27Q1.8 16.6 1.8 15.31L1.8 15.09Q1.8 13.8 2.91 13.14L9.04 9.49Q10.2 8.8 10.2 7.45L10.2 2.75Q10.2 1.4 11.55 1.4Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Alarm.
pub const ALARM: Icon = Icon::line("Alarm", "M4.5 13A7.5 7.5 0 1 0 19.5 13A7.5 7.5 0 1 0 4.5 13ZM12 9V13L14.5 14.5M3 6.5L6 3.5M21 6.5L18 3.5");
/// Alarm, filled.
pub const ALARM_SOLID: Icon = Icon::layers("Alarm, filled", &[Layer::solid("M4.5 13A7.5 7.5 0 1 0 19.5 13A7.5 7.5 0 1 0 4.5 13Z"), Layer::line("M4.5 13A7.5 7.5 0 1 0 19.5 13A7.5 7.5 0 1 0 4.5 13Z"), Layer::line("M12 9V13L14.5 14.5").width(1.8).cut(), Layer::line("M3 6.5L6 3.5M21 6.5L18 3.5")]);
/// Align in the middle.
pub const ALIGN_CENTER: Icon = Icon::line("Align in the middle", "M4 5.5H20M7 10H17M4 14.5H20M7 19H17");
/// Justify.
pub const ALIGN_JUSTIFY: Icon = Icon::line("Justify", "M4 5.5H20M4 10H20M4 14.5H20M4 19H20");
/// Align left.
pub const ALIGN_LEFT: Icon = Icon::line("Align left", "M4 5.5H20M4 10H14M4 14.5H20M4 19H14");
/// Align right.
pub const ALIGN_RIGHT: Icon = Icon::line("Align right", "M4 5.5H20M10 10H20M4 14.5H20M10 19H20");
/// Anchor.
pub const ANCHOR: Icon = Icon::line("Anchor", "M10 5A2 2 0 1 0 14 5A2 2 0 1 0 10 5ZM12 7V21M8.5 10.5H15.5M4 13.5Q4.5 21 12 21T20 13.5");
/// Angry.
pub const ANGRY: Icon = Icon::line("Angry", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8.5 16.3Q12 13.3 15.5 16.3M7.8 8.5L10.2 10M16.2 8.5L13.8 10");
/// Angry, filled.
pub const ANGRY_SOLID: Icon = Icon::layers("Angry, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.5 16.3Q12 13.3 15.5 16.3M7.8 8.5L10.2 10M16.2 8.5L13.8 10").width(1.8).cut()]);
/// Fruit.
pub const APPLE: Icon = Icon::line("Fruit", "M12 7.5Q9 5.5 6.5 7Q3.5 9 4.5 14Q6 20.5 9.5 20.5Q11 20.5 12 19.8Q13 20.5 14.5 20.5Q18 20.5 19.5 14Q20.5 9 17.5 7Q15 5.5 12 7.5ZM12 7.5Q12 4.5 14.5 3");
/// Fruit, filled.
pub const APPLE_SOLID: Icon = Icon::layers("Fruit, filled", &[Layer::solid("M12 7.5Q9 5.5 6.5 7Q3.5 9 4.5 14Q6 20.5 9.5 20.5Q11 20.5 12 19.8Q13 20.5 14.5 20.5Q18 20.5 19.5 14Q20.5 9 17.5 7Q15 5.5 12 7.5Z"), Layer::line("M12 7.5Q9 5.5 6.5 7Q3.5 9 4.5 14Q6 20.5 9.5 20.5Q11 20.5 12 19.8Q13 20.5 14.5 20.5Q18 20.5 19.5 14Q20.5 9 17.5 7Q15 5.5 12 7.5Z"), Layer::line("M12 7.5Q12 4.5 14.5 3")]);
/// Apps.
pub const APPS: Icon = Icon::solid("Apps", "M3.5 5.5A2 2 0 1 0 7.5 5.5A2 2 0 1 0 3.5 5.5ZM10 5.5A2 2 0 1 0 14 5.5A2 2 0 1 0 10 5.5ZM16.5 5.5A2 2 0 1 0 20.5 5.5A2 2 0 1 0 16.5 5.5ZM3.5 12A2 2 0 1 0 7.5 12A2 2 0 1 0 3.5 12ZM10 12A2 2 0 1 0 14 12A2 2 0 1 0 10 12ZM16.5 12A2 2 0 1 0 20.5 12A2 2 0 1 0 16.5 12ZM3.5 18.5A2 2 0 1 0 7.5 18.5A2 2 0 1 0 3.5 18.5ZM10 18.5A2 2 0 1 0 14 18.5A2 2 0 1 0 10 18.5ZM16.5 18.5A2 2 0 1 0 20.5 18.5A2 2 0 1 0 16.5 18.5Z");
/// Archive.
pub const ARCHIVE: Icon = Icon::line("Archive", "M4.5 4H19.5Q21 4 21 5.5V7.5Q21 9 19.5 9H4.5Q3 9 3 7.5V5.5Q3 4 4.5 4ZM4.5 9V18Q4.5 20 6.5 20H17.5Q19.5 20 19.5 18V9ZM4.5 9H19.5M10 13H14");
/// Archive, filled.
pub const ARCHIVE_SOLID: Icon = Icon::layers("Archive, filled", &[Layer::solid("M4.5 4H19.5Q21 4 21 5.5V7.5Q21 9 19.5 9H4.5Q3 9 3 7.5V5.5Q3 4 4.5 4ZM4.5 9V18Q4.5 20 6.5 20H17.5Q19.5 20 19.5 18V9Z"), Layer::line("M4.5 4H19.5Q21 4 21 5.5V7.5Q21 9 19.5 9H4.5Q3 9 3 7.5V5.5Q3 4 4.5 4ZM4.5 9V18Q4.5 20 6.5 20H17.5Q19.5 20 19.5 18V9Z"), Layer::line("M4.5 9H19.5M10 13H14").width(1.8).cut()]);
/// Area chart.
pub const AREA_CHART: Icon = Icon::line("Area chart", "M3.5 19L3.5 15Q3.5 14 4.24 13.33L8.26 9.67Q9 9 9.75 9.66L12.25 11.84Q13 12.5 13.73 11.82L19.77 6.18C20.15 5.82 20.5 5.97 20.5 6.5L20.5 19Q20.5 20 19.5 20L4.5 20Q3.5 20 3.5 19Z");
/// Area chart, filled.
pub const AREA_CHART_SOLID: Icon = Icon::layers("Area chart, filled", &[Layer::solid("M3.5 19L3.5 15Q3.5 14 4.24 13.33L8.26 9.67Q9 9 9.75 9.66L12.25 11.84Q13 12.5 13.73 11.82L19.77 6.18C20.15 5.82 20.5 5.97 20.5 6.5L20.5 19Q20.5 20 19.5 20L4.5 20Q3.5 20 3.5 19Z"), Layer::line("M3.5 19L3.5 15Q3.5 14 4.24 13.33L8.26 9.67Q9 9 9.75 9.66L12.25 11.84Q13 12.5 13.73 11.82L19.77 6.18C20.15 5.82 20.5 5.97 20.5 6.5L20.5 19Q20.5 20 19.5 20L4.5 20Q3.5 20 3.5 19Z")]);
/// Down.
pub const ARROW_DOWN: Icon = Icon::line("Down", "M12 5V19M6 13L12 19L18 13");
/// Down left.
pub const ARROW_DOWN_LEFT: Icon = Icon::line("Down left", "M18 6L6 18M15 18H6V9");
/// Down right.
pub const ARROW_DOWN_RIGHT: Icon = Icon::line("Down right", "M6 6L18 18M18 9V18H9");
/// Left.
pub const ARROW_LEFT: Icon = Icon::line("Left", "M19 12H5M11 6L5 12L11 18");
/// Right.
pub const ARROW_RIGHT: Icon = Icon::line("Right", "M5 12H19M13 6L19 12L13 18");
/// Up.
pub const ARROW_UP: Icon = Icon::line("Up", "M12 19V5M6 11L12 5L18 11");
/// Up left.
pub const ARROW_UP_LEFT: Icon = Icon::line("Up left", "M18 18L6 6M6 15V6H15");
/// Up right.
pub const ARROW_UP_RIGHT: Icon = Icon::line("Up right", "M6 18L18 6M9 6H18V15");
/// Left and right.
pub const ARROWS_HORIZONTAL: Icon = Icon::line("Left and right", "M3.5 12H20.5M7.5 8L3.5 12L7.5 16M16.5 8L20.5 12L16.5 16");
/// Up and down.
pub const ARROWS_VERTICAL: Icon = Icon::line("Up and down", "M12 3.5V20.5M8 7.5L12 3.5L16 7.5M8 16.5L12 20.5L16 16.5");
/// Asterisk.
pub const ASTERISK: Icon = Icon::line("Asterisk", "M12 4V20M5 8L19 16M19 8L5 16");
/// At.
pub const AT: Icon = Icon::line("At", "M8.2 12A3.8 3.8 0 1 0 15.8 12A3.8 3.8 0 1 0 8.2 12ZM15.8 8.2V13Q15.8 15.8 18.3 15.8Q21 15.8 21 12A9 9 0 1 0 17 19.5");
/// Science.
pub const ATOM: Icon = Icon::line("Science", "M12 12H12.1M3 12A9 3.6 0 1 0 21 12A9 3.6 0 1 0 3 12ZM7.5 4.2A9 3.6 60 1 0 16.5 19.8A9 3.6 60 1 0 7.5 4.2ZM16.5 4.2A9 3.6 -60 1 0 7.5 19.8A9 3.6 -60 1 0 16.5 4.2Z");
/// Attach.
pub const ATTACH: Icon = Icon::line("Attach", "M18.83 12.63L14.15 17.84A5.5 5.5 0 0 1 5.97 10.47L11.33 4.53A3.75 3.75 0 0 1 16.9 9.55L11.88 15.12A2 2 0 0 1 8.91 12.45L13.26 7.61");
/// Award.
pub const AWARD: Icon = Icon::line("Award", "M6 9A6 6 0 1 0 18 9A6 6 0 1 0 6 9ZM8.5 14L7 21L12 18.3L17 21L15.5 14M10 9A2 2 0 1 0 14 9A2 2 0 1 0 10 9Z");
/// Award, filled.
pub const AWARD_SOLID: Icon = Icon::layers("Award, filled", &[Layer::solid("M6 9A6 6 0 1 0 18 9A6 6 0 1 0 6 9Z"), Layer::line("M6 9A6 6 0 1 0 18 9A6 6 0 1 0 6 9Z"), Layer::line("M10 9A2 2 0 1 0 14 9A2 2 0 1 0 10 9Z").width(1.8).cut(), Layer::line("M8.5 14L7 21L12 18.3L17 21L15.5 14")]);
/// Delete backwards.
pub const BACKSPACE: Icon = Icon::line("Delete backwards", "M9.2 5L19.5 5Q21.5 5 21.5 7L21.5 17Q21.5 19 19.5 19L9.2 19Q8 19 7.24 18.07L3.06 12.93Q2.3 12 3.06 11.07L7.24 5.93Q8 5 9.2 5ZM11.5 9.5L16.5 14.5M16.5 9.5L11.5 14.5");
/// Delete backwards, filled.
pub const BACKSPACE_SOLID: Icon = Icon::layers("Delete backwards, filled", &[Layer::solid("M9.2 5L19.5 5Q21.5 5 21.5 7L21.5 17Q21.5 19 19.5 19L9.2 19Q8 19 7.24 18.07L3.06 12.93Q2.3 12 3.06 11.07L7.24 5.93Q8 5 9.2 5Z"), Layer::line("M9.2 5L19.5 5Q21.5 5 21.5 7L21.5 17Q21.5 19 19.5 19L9.2 19Q8 19 7.24 18.07L3.06 12.93Q2.3 12 3.06 11.07L7.24 5.93Q8 5 9.2 5Z"), Layer::line("M11.5 9.5L16.5 14.5M16.5 9.5L11.5 14.5").width(1.8).cut()]);
/// Backward.
pub const BACKWARD: Icon = Icon::solid("Backward", "M19.8 5.4L13.4 10.2Q11 12 13.4 13.8L19.8 18.6C21.22 19.66 22.2 19.17 22.2 17.4L22.2 6.6C22.2 4.83 21.22 4.34 19.8 5.4ZM10 5.4L3.6 10.2Q1.2 12 3.6 13.8L10 18.6C11.42 19.66 12.4 19.17 12.4 17.4L12.4 6.6C12.4 4.83 11.42 4.34 10 5.4Z");
/// Shopping bag.
pub const BAG: Icon = Icon::line("Shopping bag", "M6.4 8L17.6 8Q18.5 8 18.58 8.9L19.5 19Q19.5 20.8 17.7 20.8L6.3 20.8Q4.5 20.8 4.5 19L5.42 8.9Q5.5 8 6.4 8ZM8.5 11V7A3.5 3.5 0 0 1 15.5 7V11");
/// Shopping bag, filled.
pub const BAG_SOLID: Icon = Icon::layers("Shopping bag, filled", &[Layer::solid("M6.4 8L17.6 8Q18.5 8 18.58 8.9L19.5 19Q19.5 20.8 17.7 20.8L6.3 20.8Q4.5 20.8 4.5 19L5.42 8.9Q5.5 8 6.4 8Z"), Layer::line("M6.4 8L17.6 8Q18.5 8 18.58 8.9L19.5 19Q19.5 20.8 17.7 20.8L6.3 20.8Q4.5 20.8 4.5 19L5.42 8.9Q5.5 8 6.4 8Z"), Layer::line("M8.5 11V7A3.5 3.5 0 0 1 15.5 7V11").width(4.6).cut(), Layer::line("M8.5 11V7A3.5 3.5 0 0 1 15.5 7V11")]);
/// Baht.
pub const BAHT: Icon = Icon::line("Baht", "M8 5H12.5A3.4 3.4 0 0 1 12.5 11.8H8ZM8 11.8H13.3A3.6 3.6 0 0 1 13.3 19H8ZM11 2.8V5M11 19V21.2");
/// Balance.
pub const BALANCE: Icon = Icon::line("Balance", "M12 4V20M8 20H16M5 7H19M5 7L2.5 13.5A2.7 2.7 0 0 0 7.5 13.5ZM19 7L16.5 13.5A2.7 2.7 0 0 0 21.5 13.5Z");
/// Balloon.
pub const BALLOON: Icon = Icon::line("Balloon", "M12 16.5Q6 13 6 8.5A6 6 0 0 1 18 8.5Q18 13 12 16.5ZM12 16.5Q14 18.7 12 21.3");
/// Balloon, filled.
pub const BALLOON_SOLID: Icon = Icon::layers("Balloon, filled", &[Layer::solid("M12 16.5Q6 13 6 8.5A6 6 0 0 1 18 8.5Q18 13 12 16.5Z"), Layer::line("M12 16.5Q6 13 6 8.5A6 6 0 0 1 18 8.5Q18 13 12 16.5Z"), Layer::line("M12 16.5Q14 18.7 12 21.3")]);
/// Forbidden.
pub const BAN: Icon = Icon::line("Forbidden", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM5.7 5.7L18.3 18.3");
/// Bandage.
pub const BANDAGE: Icon = Icon::line("Bandage", "M4.2 13.8L13.8 4.2A4.2 4.2 0 0 1 19.8 10.2L10.2 19.8A4.2 4.2 0 0 1 4.2 13.8ZM9.8 12H9.9M14.2 12H14.3M12 9.8H12.1M12 14.2H12.1");
/// Bandage, filled.
pub const BANDAGE_SOLID: Icon = Icon::layers("Bandage, filled", &[Layer::solid("M4.2 13.8L13.8 4.2A4.2 4.2 0 0 1 19.8 10.2L10.2 19.8A4.2 4.2 0 0 1 4.2 13.8Z"), Layer::line("M4.2 13.8L13.8 4.2A4.2 4.2 0 0 1 19.8 10.2L10.2 19.8A4.2 4.2 0 0 1 4.2 13.8Z"), Layer::line("M9.8 12H9.9M14.2 12H14.3M12 9.8H12.1M12 14.2H12.1").width(1.8).cut()]);
/// Bank.
pub const BANK: Icon = Icon::line("Bank", "M12.94 3.57L20.06 7.93C20.4 8.13 20.29 8.5 19.9 8.5L4.1 8.5C3.71 8.5 3.6 8.13 3.94 7.93L11.06 3.57Q12 3 12.94 3.57ZM5.5 11V17M10 11V17M14 11V17M18.5 11V17M3.5 20H20.5");
/// Bank, filled.
pub const BANK_SOLID: Icon = Icon::layers("Bank, filled", &[Layer::solid("M12.94 3.57L20.06 7.93C20.4 8.13 20.29 8.5 19.9 8.5L4.1 8.5C3.71 8.5 3.6 8.13 3.94 7.93L11.06 3.57Q12 3 12.94 3.57Z"), Layer::line("M12.94 3.57L20.06 7.93C20.4 8.13 20.29 8.5 19.9 8.5L4.1 8.5C3.71 8.5 3.6 8.13 3.94 7.93L11.06 3.57Q12 3 12.94 3.57Z"), Layer::line("M5.5 11V17M10 11V17M14 11V17M18.5 11V17M3.5 20H20.5")]);
/// Cash.
pub const BANKNOTE: Icon = Icon::line("Cash", "M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6ZM9.5 12A2.5 2.5 0 1 0 14.5 12A2.5 2.5 0 1 0 9.5 12ZM6 12H6.1M18 12H18.1");
/// Cash, filled.
pub const BANKNOTE_SOLID: Icon = Icon::layers("Cash, filled", &[Layer::solid("M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6Z"), Layer::line("M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6Z"), Layer::line("M9.5 12A2.5 2.5 0 1 0 14.5 12A2.5 2.5 0 1 0 9.5 12ZM6 12H6.1M18 12H18.1").width(1.8).cut()]);
/// Bar chart.
pub const BAR_CHART: Icon = Icon::line("Bar chart", "M4 20H20M7 16V11.5M12 16V4.5M17 16V8");
/// Barcode.
pub const BARCODE: Icon = Icon::line("Barcode", "M4 5V19M8 5V19M11.5 5V19M16 5V19M20 5V19");
/// Basket.
pub const BASKET: Icon = Icon::line("Basket", "M3.9 10L20.1 10Q21 10 20.79 10.88L19 18.5Q18.6 20 17 20L7 20Q5.4 20 5 18.5L3.21 10.88Q3 10 3.9 10ZM7.5 10L10.5 4M16.5 10L13.5 4M9.5 13.5V16.5M14.5 13.5V16.5");
/// Basket, filled.
pub const BASKET_SOLID: Icon = Icon::layers("Basket, filled", &[Layer::solid("M3.9 10L20.1 10Q21 10 20.79 10.88L19 18.5Q18.6 20 17 20L7 20Q5.4 20 5 18.5L3.21 10.88Q3 10 3.9 10Z"), Layer::line("M3.9 10L20.1 10Q21 10 20.79 10.88L19 18.5Q18.6 20 17 20L7 20Q5.4 20 5 18.5L3.21 10.88Q3 10 3.9 10Z"), Layer::line("M9.5 13.5V16.5M14.5 13.5V16.5").width(1.8).cut(), Layer::line("M7.5 10L10.5 4M16.5 10L13.5 4")]);
/// Basketball.
pub const BASKETBALL: Icon = Icon::line("Basketball", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3V21M5.8 5.8Q9.5 12 5.8 18.2M18.2 5.8Q14.5 12 18.2 18.2");
/// Basketball, filled.
pub const BASKETBALL_SOLID: Icon = Icon::layers("Basketball, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12H21M12 3V21M5.8 5.8Q9.5 12 5.8 18.2M18.2 5.8Q14.5 12 18.2 18.2").width(1.8).cut()]);
/// Bath.
pub const BATH: Icon = Icon::line("Bath", "M3.7 12L20.3 12Q21 12 21 12.7L21 14.5Q21 19 16.5 19L7.5 19Q3 19 3 14.5L3 12.7Q3 12 3.7 12ZM6 12V6A2.5 2.5 0 0 1 11 6M7 19V21M17 19V21");
/// Bath, filled.
pub const BATH_SOLID: Icon = Icon::layers("Bath, filled", &[Layer::solid("M3.7 12L20.3 12Q21 12 21 12.7L21 14.5Q21 19 16.5 19L7.5 19Q3 19 3 14.5L3 12.7Q3 12 3.7 12Z"), Layer::line("M3.7 12L20.3 12Q21 12 21 12.7L21 14.5Q21 19 16.5 19L7.5 19Q3 19 3 14.5L3 12.7Q3 12 3.7 12Z"), Layer::line("M6 12V6A2.5 2.5 0 0 1 11 6M7 19V21M17 19V21")]);
/// Battery.
pub const BATTERY: Icon = Icon::line("Battery", "M5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7ZM21.8 10.5V13.5");
/// Battery charges.
pub const BATTERY_CHARGING: Icon = Icon::line("Battery charges", "M7 7H5Q2.5 7 2.5 9.5V14.5Q2.5 17 5 17H6M14.5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H14M21.8 10.5V13.5M11.7 6L7.8 12.3H13L9.3 18.3");
/// Battery full.
pub const BATTERY_FULL: Icon = Icon::line("Battery full", "M5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7ZM21.8 10.5V13.5M6.2 10.7V13.3M9.2 10.7V13.3M12.2 10.7V13.3M15.2 10.7V13.3");
/// Battery half full.
pub const BATTERY_HALF: Icon = Icon::line("Battery half full", "M5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7ZM21.8 10.5V13.5M6.2 10.7V13.3M9.2 10.7V13.3");
/// Battery low.
pub const BATTERY_LOW: Icon = Icon::line("Battery low", "M5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7ZM21.8 10.5V13.5M6.2 10.7V13.3");
/// Battery, off.
pub const BATTERY_OFF: Icon = Icon::layers("Battery, off", &[Layer::line("M5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7ZM21.8 10.5V13.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Battery, filled.
pub const BATTERY_SOLID: Icon = Icon::layers("Battery, filled", &[Layer::solid("M5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7Z"), Layer::line("M5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7Z"), Layer::line("M21.8 10.5V13.5")]);
/// Bed.
pub const BED: Icon = Icon::line("Bed", "M3 5V19M3 16H21M21 19V13Q21 10.5 18.5 10.5H11V16M5.3 11.7A1.7 1.7 0 1 0 8.7 11.7A1.7 1.7 0 1 0 5.3 11.7Z");
/// Beer.
pub const BEER: Icon = Icon::line("Beer", "M5 7.5Q4.5 4.3 8 4.3Q10 2.5 12.5 4.2Q16.3 4 16 7.5V18.5Q16 20.5 14 20.5H7Q5 20.5 5 18.5ZM8.8 11V17M12.3 11V17M5 7.5H16M16 10H18Q20 10 20 12V15Q20 17 18 17H16");
/// Beer, filled.
pub const BEER_SOLID: Icon = Icon::layers("Beer, filled", &[Layer::solid("M5 7.5Q4.5 4.3 8 4.3Q10 2.5 12.5 4.2Q16.3 4 16 7.5V18.5Q16 20.5 14 20.5H7Q5 20.5 5 18.5Z"), Layer::line("M5 7.5Q4.5 4.3 8 4.3Q10 2.5 12.5 4.2Q16.3 4 16 7.5V18.5Q16 20.5 14 20.5H7Q5 20.5 5 18.5Z"), Layer::line("M8.8 11V17M12.3 11V17M5 7.5H16").width(1.8).cut(), Layer::line("M16 10H18Q20 10 20 12V15Q20 17 18 17H16")]);
/// Notifications.
pub const BELL: Icon = Icon::line("Notifications", "M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2");
/// Notifications, problem.
pub const BELL_ALERT: Icon = Icon::layers("Notifications, problem", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Notifications, done.
pub const BELL_CHECK: Icon = Icon::layers("Notifications, done", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Notifications, later.
pub const BELL_CLOCK: Icon = Icon::layers("Notifications, later", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Notifications, discard.
pub const BELL_CLOSE: Icon = Icon::layers("Notifications, discard", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Notifications, download.
pub const BELL_DOWNLOAD: Icon = Icon::layers("Notifications, download", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Notifications, favorite.
pub const BELL_HEART: Icon = Icon::layers("Notifications, favorite", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Notifications, remove.
pub const BELL_MINUS: Icon = Icon::layers("Notifications, remove", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Notifications, off.
pub const BELL_OFF: Icon = Icon::layers("Notifications, off", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Notifications, add.
pub const BELL_PLUS: Icon = Icon::layers("Notifications, add", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Notifications, search.
pub const BELL_SEARCH: Icon = Icon::layers("Notifications, search", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Notifications, share.
pub const BELL_SHARE: Icon = Icon::layers("Notifications, share", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Notifications, filled.
pub const BELL_SOLID: Icon = Icon::layers("Notifications, filled", &[Layer::solid("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5Z"), Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5Z"), Layer::line("M9.8 20.2Q12 21.8 14.2 20.2")]);
/// Notifications, with a star.
pub const BELL_STAR: Icon = Icon::layers("Notifications, with a star", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Notifications, upload.
pub const BELL_UPLOAD: Icon = Icon::layers("Notifications, upload", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Bicycle.
pub const BICYCLE: Icon = Icon::line("Bicycle", "M2.3 16A3.7 3.7 0 1 0 9.7 16A3.7 3.7 0 1 0 2.3 16ZM14.3 16A3.7 3.7 0 1 0 21.7 16A3.7 3.7 0 1 0 14.3 16ZM6 16L9 9.5H15L11.5 16H6M13.2 6H15L18 16M7.3 7H10.2");
/// Bluetooth.
pub const BLUETOOTH: Icon = Icon::line("Bluetooth", "M7 7.5L17 16.5L12 21V3L17 7.5L7 16.5");
/// Bluetooth, off.
pub const BLUETOOTH_OFF: Icon = Icon::layers("Bluetooth, off", &[Layer::line("M7 7.5L17 16.5L12 21V3L17 7.5L7 16.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Board.
pub const BOARD: Icon = Icon::line("Board", "M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM8 8V15.5M12 8V12M16 8V14");
/// Board, filled.
pub const BOARD_SOLID: Icon = Icon::layers("Board, filled", &[Layer::solid("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M8 8V15.5M12 8V12M16 8V14").width(1.8).cut()]);
/// Bold.
pub const BOLD: Icon = Icon::line("Bold", "M7 4.5H12.8A3.7 3.7 0 0 1 12.8 12H7ZM7 12H13.7A3.8 3.8 0 0 1 13.7 19.5H7Z");
/// Power.
pub const BOLT: Icon = Icon::solid("Power", "M12.17 3.43L5.99 11.27C4.84 12.73 5.36 13.8 7.22 13.8L7.78 13.8Q11 13.8 10.54 16.99L10.12 19.84C9.94 21.05 11.07 21.54 11.83 20.57L18.01 12.73C19.16 11.27 18.64 10.2 16.78 10.2L16.22 10.2Q13 10.2 13.46 7.01L13.88 4.16C14.06 2.95 12.93 2.46 12.17 3.43Z");
/// Power, outline.
pub const BOLT_LINE: Icon = Icon::line("Power, outline", "M12.15 4.29L6.59 11.34C5.56 12.66 6.02 13.62 7.7 13.62L8.2 13.62Q11.1 13.62 10.69 16.49L10.31 19.06C10.15 20.15 11.16 20.59 11.85 19.71L17.41 12.66C18.44 11.34 17.98 10.38 16.3 10.38L15.8 10.38Q12.9 10.38 13.31 7.51L13.69 4.94C13.85 3.85 12.84 3.41 12.15 4.29Z");
/// Power, off.
pub const BOLT_OFF: Icon = Icon::layers("Power, off", &[Layer::solid("M12.17 3.43L5.99 11.27C4.84 12.73 5.36 13.8 7.22 13.8L7.78 13.8Q11 13.8 10.54 16.99L10.12 19.84C9.94 21.05 11.07 21.54 11.83 20.57L18.01 12.73C19.16 11.27 18.64 10.2 16.78 10.2L16.22 10.2Q13 10.2 13.46 7.01L13.88 4.16C14.06 2.95 12.93 2.46 12.17 3.43Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Book.
pub const BOOK: Icon = Icon::line("Book", "M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19");
/// Book, problem.
pub const BOOK_ALERT: Icon = Icon::layers("Book, problem", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Book, done.
pub const BOOK_CHECK: Icon = Icon::layers("Book, done", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Book, later.
pub const BOOK_CLOCK: Icon = Icon::layers("Book, later", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Book, discard.
pub const BOOK_CLOSE: Icon = Icon::layers("Book, discard", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Book, download.
pub const BOOK_DOWNLOAD: Icon = Icon::layers("Book, download", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Book, favorite.
pub const BOOK_HEART: Icon = Icon::layers("Book, favorite", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Book, remove.
pub const BOOK_MINUS: Icon = Icon::layers("Book, remove", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Open book.
pub const BOOK_OPEN: Icon = Icon::line("Open book", "M12 6.5Q9 4.5 3.5 4.5Q2.5 4.5 2.5 5.5V17Q2.5 18 3.5 18Q9 18 12 20Q15 18 20.5 18Q21.5 18 21.5 17V5.5Q21.5 4.5 20.5 4.5Q15 4.5 12 6.5ZM12 7V19.5");
/// Open book, filled.
pub const BOOK_OPEN_SOLID: Icon = Icon::layers("Open book, filled", &[Layer::solid("M12 6.5Q9 4.5 3.5 4.5Q2.5 4.5 2.5 5.5V17Q2.5 18 3.5 18Q9 18 12 20Q15 18 20.5 18Q21.5 18 21.5 17V5.5Q21.5 4.5 20.5 4.5Q15 4.5 12 6.5Z"), Layer::line("M12 6.5Q9 4.5 3.5 4.5Q2.5 4.5 2.5 5.5V17Q2.5 18 3.5 18Q9 18 12 20Q15 18 20.5 18Q21.5 18 21.5 17V5.5Q21.5 4.5 20.5 4.5Q15 4.5 12 6.5Z"), Layer::line("M12 7V19.5").width(1.8).cut()]);
/// Book, add.
pub const BOOK_PLUS: Icon = Icon::layers("Book, add", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Book, search.
pub const BOOK_SEARCH: Icon = Icon::layers("Book, search", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Book, share.
pub const BOOK_SHARE: Icon = Icon::layers("Book, share", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Book, filled.
pub const BOOK_SOLID: Icon = Icon::layers("Book, filled", &[Layer::solid("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5Z"), Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5Z"), Layer::line("M5 18.5Q5 16.5 7 16.5H19").width(1.8).cut()]);
/// Book, with a star.
pub const BOOK_STAR: Icon = Icon::layers("Book, with a star", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Book, upload.
pub const BOOK_UPLOAD: Icon = Icon::layers("Book, upload", &[Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Bookmark.
pub const BOOKMARK: Icon = Icon::line("Bookmark", "M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z");
/// Bookmark, problem.
pub const BOOKMARK_ALERT: Icon = Icon::layers("Bookmark, problem", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Bookmark, done.
pub const BOOKMARK_CHECK: Icon = Icon::layers("Bookmark, done", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Bookmark, later.
pub const BOOKMARK_CLOCK: Icon = Icon::layers("Bookmark, later", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Bookmark, discard.
pub const BOOKMARK_CLOSE: Icon = Icon::layers("Bookmark, discard", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Bookmark, download.
pub const BOOKMARK_DOWNLOAD: Icon = Icon::layers("Bookmark, download", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Bookmark, favorite.
pub const BOOKMARK_HEART: Icon = Icon::layers("Bookmark, favorite", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Bookmark, remove.
pub const BOOKMARK_MINUS: Icon = Icon::layers("Bookmark, remove", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Bookmark, off.
pub const BOOKMARK_OFF: Icon = Icon::layers("Bookmark, off", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Bookmark, add.
pub const BOOKMARK_PLUS: Icon = Icon::layers("Bookmark, add", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Bookmark, search.
pub const BOOKMARK_SEARCH: Icon = Icon::layers("Bookmark, search", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Bookmark, share.
pub const BOOKMARK_SHARE: Icon = Icon::layers("Bookmark, share", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Bookmark, filled.
pub const BOOKMARK_SOLID: Icon = Icon::layers("Bookmark, filled", &[Layer::solid("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z")]);
/// Bookmark, with a star.
pub const BOOKMARK_STAR: Icon = Icon::layers("Bookmark, with a star", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Bookmark, upload.
pub const BOOKMARK_UPLOAD: Icon = Icon::layers("Bookmark, upload", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Bottle.
pub const BOTTLE: Icon = Icon::line("Bottle", "M10.8 3L13.2 3Q14 3 14 3.8L14 6.7Q14 7.5 14.46 8.15L16.04 10.35Q16.5 11 16.5 11.8L16.5 19.5Q16.5 21 15 21L9 21Q7.5 21 7.5 19.5L7.5 11.8Q7.5 11 7.96 10.35L9.54 8.15Q10 7.5 10 6.7L10 3.8Q10 3 10.8 3ZM7.5 14H16.5");
/// Bottle, filled.
pub const BOTTLE_SOLID: Icon = Icon::layers("Bottle, filled", &[Layer::solid("M10.8 3L13.2 3Q14 3 14 3.8L14 6.7Q14 7.5 14.46 8.15L16.04 10.35Q16.5 11 16.5 11.8L16.5 19.5Q16.5 21 15 21L9 21Q7.5 21 7.5 19.5L7.5 11.8Q7.5 11 7.96 10.35L9.54 8.15Q10 7.5 10 6.7L10 3.8Q10 3 10.8 3Z"), Layer::line("M10.8 3L13.2 3Q14 3 14 3.8L14 6.7Q14 7.5 14.46 8.15L16.04 10.35Q16.5 11 16.5 11.8L16.5 19.5Q16.5 21 15 21L9 21Q7.5 21 7.5 19.5L7.5 11.8Q7.5 11 7.96 10.35L9.54 8.15Q10 7.5 10 6.7L10 3.8Q10 3 10.8 3Z"), Layer::line("M7.5 14H16.5").width(1.8).cut()]);
/// Braces.
pub const BRACES: Icon = Icon::line("Braces", "M9 3.5Q6 3.5 6 6.5V9.5Q6 12 3.5 12Q6 12 6 14.5V17.5Q6 20.5 9 20.5M15 3.5Q18 3.5 18 6.5V9.5Q18 12 20.5 12Q18 12 18 14.5V17.5Q18 20.5 15 20.5");
/// Brackets.
pub const BRACKETS: Icon = Icon::line("Brackets", "M8.5 4H5V20H8.5M15.5 4H19V20H15.5");
/// Work.
pub const BRIEFCASE: Icon = Icon::line("Work", "M5 7.5H19Q21 7.5 21 9.5V18Q21 20 19 20H5Q3 20 3 18V9.5Q3 7.5 5 7.5ZM8.5 7.5V5.5Q8.5 4 10 4H14Q15.5 4 15.5 5.5V7.5M3 13H21");
/// Work, filled.
pub const BRIEFCASE_SOLID: Icon = Icon::layers("Work, filled", &[Layer::solid("M5 7.5H19Q21 7.5 21 9.5V18Q21 20 19 20H5Q3 20 3 18V9.5Q3 7.5 5 7.5Z"), Layer::line("M5 7.5H19Q21 7.5 21 9.5V18Q21 20 19 20H5Q3 20 3 18V9.5Q3 7.5 5 7.5Z"), Layer::line("M3 13H21").width(1.8).cut(), Layer::line("M8.5 7.5V5.5Q8.5 4 10 4H14Q15.5 4 15.5 5.5V7.5")]);
/// Broadcast.
pub const BROADCAST: Icon = Icon::line("Broadcast", "M10.3 12A1.7 1.7 0 1 0 13.7 12A1.7 1.7 0 1 0 10.3 12ZM8.2 15.8A5.4 5.4 0 0 1 8.2 8.2M15.8 8.2A5.4 5.4 0 0 1 15.8 15.8M5.3 18.7A9.5 9.5 0 0 1 5.3 5.3M18.7 5.3A9.5 9.5 0 0 1 18.7 18.7");
/// Broadcast, filled.
pub const BROADCAST_SOLID: Icon = Icon::layers("Broadcast, filled", &[Layer::solid("M10.3 12A1.7 1.7 0 1 0 13.7 12A1.7 1.7 0 1 0 10.3 12Z"), Layer::line("M10.3 12A1.7 1.7 0 1 0 13.7 12A1.7 1.7 0 1 0 10.3 12Z"), Layer::line("M8.2 15.8A5.4 5.4 0 0 1 8.2 8.2M15.8 8.2A5.4 5.4 0 0 1 15.8 15.8M5.3 18.7A9.5 9.5 0 0 1 5.3 5.3M18.7 5.3A9.5 9.5 0 0 1 18.7 18.7")]);
/// Brush.
pub const BRUSH: Icon = Icon::line("Brush", "M19.38 4.1Q13.68 6.69 9.9 11.5Q9.3 12.3 10.01 13.01L11.29 14.29Q12 15 12.78 14.37Q17.51 10.43 19.93 4.63C20.12 4.16 19.85 3.9 19.38 4.1ZM7.5 13.56Q5 13.95 5 17Q5 18.59 3.86 19.55C3.55 19.76 3.62 20.06 3.99 20.11Q10.22 20.85 10.75 16.8Q10.8 16 10.23 15.43L8.87 14.07Q8.3 13.5 7.5 13.56Z");
/// Brush, filled.
pub const BRUSH_SOLID: Icon = Icon::layers("Brush, filled", &[Layer::solid("M19.38 4.1Q13.68 6.69 9.9 11.5Q9.3 12.3 10.01 13.01L11.29 14.29Q12 15 12.78 14.37Q17.51 10.43 19.93 4.63C20.12 4.16 19.85 3.9 19.38 4.1ZM7.5 13.56Q5 13.95 5 17Q5 18.59 3.86 19.55C3.55 19.76 3.62 20.06 3.99 20.11Q10.22 20.85 10.75 16.8Q10.8 16 10.23 15.43L8.87 14.07Q8.3 13.5 7.5 13.56Z"), Layer::line("M19.38 4.1Q13.68 6.69 9.9 11.5Q9.3 12.3 10.01 13.01L11.29 14.29Q12 15 12.78 14.37Q17.51 10.43 19.93 4.63C20.12 4.16 19.85 3.9 19.38 4.1ZM7.5 13.56Q5 13.95 5 17Q5 18.59 3.86 19.55C3.55 19.76 3.62 20.06 3.99 20.11Q10.22 20.85 10.75 16.8Q10.8 16 10.23 15.43L8.87 14.07Q8.3 13.5 7.5 13.56Z")]);
/// Bug.
pub const BUG: Icon = Icon::line("Bug", "M8.5 8.5A3.5 3.5 0 0 1 15.5 8.5M8 8.5H16Q17.5 8.5 17.5 10V14.5A5.5 5.5 0 0 1 6.5 14.5V10Q6.5 8.5 8 8.5ZM12 12.5V20M6.5 13.5H3M17.5 13.5H21M6.7 10.5L4 7.5M17.3 10.5L20 7.5M7.5 17.5L4.5 20.5M16.5 17.5L19.5 20.5");
/// Bug, filled.
pub const BUG_SOLID: Icon = Icon::layers("Bug, filled", &[Layer::solid("M8 8.5H16Q17.5 8.5 17.5 10V14.5A5.5 5.5 0 0 1 6.5 14.5V10Q6.5 8.5 8 8.5Z"), Layer::line("M8 8.5H16Q17.5 8.5 17.5 10V14.5A5.5 5.5 0 0 1 6.5 14.5V10Q6.5 8.5 8 8.5Z"), Layer::line("M12 12.5V20").width(1.8).cut(), Layer::line("M8.5 8.5A3.5 3.5 0 0 1 15.5 8.5M6.5 13.5H3M17.5 13.5H21M6.7 10.5L4 7.5M17.3 10.5L20 7.5M7.5 17.5L4.5 20.5M16.5 17.5L19.5 20.5")]);
/// Building.
pub const BUILDING: Icon = Icon::line("Building", "M7.3 3H16.7Q18.5 3 18.5 4.8V19.2Q18.5 21 16.7 21H7.3Q5.5 21 5.5 19.2V4.8Q5.5 3 7.3 3ZM9.5 7.3H9.6M14.5 7.3H14.6M9.5 11.3H9.6M14.5 11.3H14.6M10 20.5V16H14V20.5");
/// Building, filled.
pub const BUILDING_SOLID: Icon = Icon::layers("Building, filled", &[Layer::solid("M7.3 3H16.7Q18.5 3 18.5 4.8V19.2Q18.5 21 16.7 21H7.3Q5.5 21 5.5 19.2V4.8Q5.5 3 7.3 3Z"), Layer::line("M7.3 3H16.7Q18.5 3 18.5 4.8V19.2Q18.5 21 16.7 21H7.3Q5.5 21 5.5 19.2V4.8Q5.5 3 7.3 3Z"), Layer::line("M9.5 7.3H9.6M14.5 7.3H14.6M9.5 11.3H9.6M14.5 11.3H14.6M10 20.5V16H14V20.5").width(1.8).cut()]);
/// Bus.
pub const BUS: Icon = Icon::line("Bus", "M7 3.5H17Q19.5 3.5 19.5 6V15.5Q19.5 18 17 18H7Q4.5 18 4.5 15.5V6Q4.5 3.5 7 3.5ZM4.5 11.5H19.5M8 15H8.1M16 15H16.1M7.5 18V20.5M16.5 18V20.5");
/// Bus, filled.
pub const BUS_SOLID: Icon = Icon::layers("Bus, filled", &[Layer::solid("M7 3.5H17Q19.5 3.5 19.5 6V15.5Q19.5 18 17 18H7Q4.5 18 4.5 15.5V6Q4.5 3.5 7 3.5Z"), Layer::line("M7 3.5H17Q19.5 3.5 19.5 6V15.5Q19.5 18 17 18H7Q4.5 18 4.5 15.5V6Q4.5 3.5 7 3.5Z"), Layer::line("M4.5 11.5H19.5M8 15H8.1M16 15H16.1").width(1.8).cut(), Layer::line("M7.5 18V20.5M16.5 18V20.5")]);
/// Birthday.
pub const CAKE: Icon = Icon::line("Birthday", "M4 12.5Q4 10.5 6 10.5L18 10.5Q20 10.5 20 12.5L20 19.8Q20 20.5 19.3 20.5L4.7 20.5Q4 20.5 4 19.8L4 12.5ZM4 15.5Q6.7 17.5 9.3 15.5T14.7 15.5T20 15.5M12 10.5V6.8M12 3.6H12.1");
/// Birthday, filled.
pub const CAKE_SOLID: Icon = Icon::layers("Birthday, filled", &[Layer::solid("M4 12.5Q4 10.5 6 10.5L18 10.5Q20 10.5 20 12.5L20 19.8Q20 20.5 19.3 20.5L4.7 20.5Q4 20.5 4 19.8L4 12.5Z"), Layer::line("M4 12.5Q4 10.5 6 10.5L18 10.5Q20 10.5 20 12.5L20 19.8Q20 20.5 19.3 20.5L4.7 20.5Q4 20.5 4 19.8L4 12.5Z"), Layer::line("M4 15.5Q6.7 17.5 9.3 15.5T14.7 15.5T20 15.5").width(1.8).cut(), Layer::line("M12 10.5V6.8M12 3.6H12.1")]);
/// Calculator.
pub const CALCULATOR: Icon = Icon::line("Calculator", "M7.2 3H16.8Q19 3 19 5.2V18.8Q19 21 16.8 21H7.2Q5 21 5 18.8V5.2Q5 3 7.2 3ZM8.5 7H15.5M8.5 12H8.6M12 12H12.1M15.5 12H15.6M8.5 16.5H8.6M12 16.5H12.1M15.5 16.5H15.6");
/// Calculator, filled.
pub const CALCULATOR_SOLID: Icon = Icon::layers("Calculator, filled", &[Layer::solid("M7.2 3H16.8Q19 3 19 5.2V18.8Q19 21 16.8 21H7.2Q5 21 5 18.8V5.2Q5 3 7.2 3Z"), Layer::line("M7.2 3H16.8Q19 3 19 5.2V18.8Q19 21 16.8 21H7.2Q5 21 5 18.8V5.2Q5 3 7.2 3Z"), Layer::line("M8.5 7H15.5M8.5 12H8.6M12 12H12.1M15.5 12H15.6M8.5 16.5H8.6M12 16.5H12.1M15.5 16.5H15.6").width(1.8).cut()]);
/// Calendar.
pub const CALENDAR: Icon = Icon::line("Calendar", "M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5");
/// Calendar, problem.
pub const CALENDAR_ALERT: Icon = Icon::layers("Calendar, problem", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Calendar, done.
pub const CALENDAR_CHECK: Icon = Icon::layers("Calendar, done", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Calendar, later.
pub const CALENDAR_CLOCK: Icon = Icon::layers("Calendar, later", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Calendar, discard.
pub const CALENDAR_CLOSE: Icon = Icon::layers("Calendar, discard", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Month.
pub const CALENDAR_DAYS: Icon = Icon::line("Month", "M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5M8 13.7H8.1M12 13.7H12.1M16 13.7H16.1M8 17H8.1M12 17H12.1M16 17H16.1");
/// Month, filled.
pub const CALENDAR_DAYS_SOLID: Icon = Icon::layers("Month, filled", &[Layer::solid("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M3 10H21M8 13.7H8.1M12 13.7H12.1M16 13.7H16.1M8 17H8.1M12 17H12.1M16 17H16.1").width(1.8).cut(), Layer::line("M8 3V6.5M16 3V6.5").width(4.6).cut(), Layer::line("M8 3V6.5M16 3V6.5")]);
/// Calendar, download.
pub const CALENDAR_DOWNLOAD: Icon = Icon::layers("Calendar, download", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Calendar, favorite.
pub const CALENDAR_HEART: Icon = Icon::layers("Calendar, favorite", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Calendar, remove.
pub const CALENDAR_MINUS: Icon = Icon::layers("Calendar, remove", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Calendar, off.
pub const CALENDAR_OFF: Icon = Icon::layers("Calendar, off", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Calendar, add.
pub const CALENDAR_PLUS: Icon = Icon::layers("Calendar, add", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Calendar, search.
pub const CALENDAR_SEARCH: Icon = Icon::layers("Calendar, search", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Calendar, share.
pub const CALENDAR_SHARE: Icon = Icon::layers("Calendar, share", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Calendar, filled.
pub const CALENDAR_SOLID: Icon = Icon::layers("Calendar, filled", &[Layer::solid("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M3 10H21").width(1.8).cut(), Layer::line("M8 3V6.5M16 3V6.5").width(4.6).cut(), Layer::line("M8 3V6.5M16 3V6.5")]);
/// Calendar, with a star.
pub const CALENDAR_STAR: Icon = Icon::layers("Calendar, with a star", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Calendar, upload.
pub const CALENDAR_UPLOAD: Icon = Icon::layers("Calendar, upload", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Week.
pub const CALENDAR_WEEK: Icon = Icon::line("Week", "M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M7.5 15.3H16.5M8 3V6.5M16 3V6.5");
/// Week, filled.
pub const CALENDAR_WEEK_SOLID: Icon = Icon::layers("Week, filled", &[Layer::solid("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M3 10H21M7.5 15.3H16.5").width(1.8).cut(), Layer::line("M8 3V6.5M16 3V6.5").width(4.6).cut(), Layer::line("M8 3V6.5M16 3V6.5")]);
/// Camera.
pub const CAMERA: Icon = Icon::line("Camera", "M8.5 5.5L9.7 3.8H14.3L15.5 5.5H19Q21.5 5.5 21.5 8V17Q21.5 19.5 19 19.5H5Q2.5 19.5 2.5 17V8Q2.5 5.5 5 5.5ZM8 12.5A4 4 0 1 0 16 12.5A4 4 0 1 0 8 12.5Z");
/// Camera, off.
pub const CAMERA_OFF: Icon = Icon::layers("Camera, off", &[Layer::line("M8.5 5.5L9.7 3.8H14.3L15.5 5.5H19Q21.5 5.5 21.5 8V17Q21.5 19.5 19 19.5H5Q2.5 19.5 2.5 17V8Q2.5 5.5 5 5.5ZM8 12.5A4 4 0 1 0 16 12.5A4 4 0 1 0 8 12.5Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Camera, filled.
pub const CAMERA_SOLID: Icon = Icon::layers("Camera, filled", &[Layer::solid("M8.5 5.5L9.7 3.8H14.3L15.5 5.5H19Q21.5 5.5 21.5 8V17Q21.5 19.5 19 19.5H5Q2.5 19.5 2.5 17V8Q2.5 5.5 5 5.5Z"), Layer::line("M8.5 5.5L9.7 3.8H14.3L15.5 5.5H19Q21.5 5.5 21.5 8V17Q21.5 19.5 19 19.5H5Q2.5 19.5 2.5 17V8Q2.5 5.5 5 5.5Z"), Layer::line("M8 12.5A4 4 0 1 0 16 12.5A4 4 0 1 0 8 12.5Z").width(1.8).cut()]);
/// Prices.
pub const CANDLES: Icon = Icon::line("Prices", "M6 7H8Q9 7 9 8V13Q9 14 8 14H6Q5 14 5 13V8Q5 7 6 7ZM7 3.5V7M7 14V18M16 9H18Q19 9 19 10V15Q19 16 18 16H16Q15 16 15 15V10Q15 9 16 9ZM17 5.5V9M17 16V20.5");
/// Prices, filled.
pub const CANDLES_SOLID: Icon = Icon::layers("Prices, filled", &[Layer::solid("M6 7H8Q9 7 9 8V13Q9 14 8 14H6Q5 14 5 13V8Q5 7 6 7ZM16 9H18Q19 9 19 10V15Q19 16 18 16H16Q15 16 15 15V10Q15 9 16 9Z"), Layer::line("M6 7H8Q9 7 9 8V13Q9 14 8 14H6Q5 14 5 13V8Q5 7 6 7ZM16 9H18Q19 9 19 10V15Q19 16 18 16H16Q15 16 15 15V10Q15 9 16 9Z"), Layer::line("M7 3.5V7M7 14V18M17 5.5V9M17 16V20.5")]);
/// Capital letters.
pub const CAPS_LOCK: Icon = Icon::line("Capital letters", "M12.85 3.85L20.15 11.15C20.58 11.58 20.41 12 19.8 12L17.2 12Q16 12 16 13.2L16 16.3Q16 17.5 14.8 17.5L9.2 17.5Q8 17.5 8 16.3L8 13.2Q8 12 6.8 12L4.2 12C3.59 12 3.42 11.58 3.85 11.15L11.15 3.85Q12 3 12.85 3.85ZM8 21H16");
/// Capital letters, filled.
pub const CAPS_LOCK_SOLID: Icon = Icon::layers("Capital letters, filled", &[Layer::solid("M12.85 3.85L20.15 11.15C20.58 11.58 20.41 12 19.8 12L17.2 12Q16 12 16 13.2L16 16.3Q16 17.5 14.8 17.5L9.2 17.5Q8 17.5 8 16.3L8 13.2Q8 12 6.8 12L4.2 12C3.59 12 3.42 11.58 3.85 11.15L11.15 3.85Q12 3 12.85 3.85Z"), Layer::line("M12.85 3.85L20.15 11.15C20.58 11.58 20.41 12 19.8 12L17.2 12Q16 12 16 13.2L16 16.3Q16 17.5 14.8 17.5L9.2 17.5Q8 17.5 8 16.3L8 13.2Q8 12 6.8 12L4.2 12C3.59 12 3.42 11.58 3.85 11.15L11.15 3.85Q12 3 12.85 3.85Z"), Layer::line("M8 21H16")]);
/// Car.
pub const CAR: Icon = Icon::line("Car", "M3 13.5Q3 12 4.2 11.3L4.96 10.95Q5.5 10.7 5.72 10.14L7 6.8Q7.6 5.5 9 5.5L15 5.5Q16.4 5.5 17 6.8L18.28 10.14Q18.5 10.7 19.04 10.95L19.8 11.3Q21 12 21 13.5L21 16.4Q21 17 20.4 17L3.6 17Q3 17 3 16.4L3 13.5ZM7 14H7.1M17 14H17.1M6 10.7H18M5.5 17V19.5M18.5 17V19.5");
/// Car, off.
pub const CAR_OFF: Icon = Icon::layers("Car, off", &[Layer::line("M3 13.5Q3 12 4.2 11.3L4.96 10.95Q5.5 10.7 5.72 10.14L7 6.8Q7.6 5.5 9 5.5L15 5.5Q16.4 5.5 17 6.8L18.28 10.14Q18.5 10.7 19.04 10.95L19.8 11.3Q21 12 21 13.5L21 16.4Q21 17 20.4 17L3.6 17Q3 17 3 16.4L3 13.5ZM7 14H7.1M17 14H17.1M6 10.7H18M5.5 17V19.5M18.5 17V19.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Car, filled.
pub const CAR_SOLID: Icon = Icon::layers("Car, filled", &[Layer::solid("M3 13.5Q3 12 4.2 11.3L4.96 10.95Q5.5 10.7 5.72 10.14L7 6.8Q7.6 5.5 9 5.5L15 5.5Q16.4 5.5 17 6.8L18.28 10.14Q18.5 10.7 19.04 10.95L19.8 11.3Q21 12 21 13.5L21 16.4Q21 17 20.4 17L3.6 17Q3 17 3 16.4L3 13.5Z"), Layer::line("M3 13.5Q3 12 4.2 11.3L4.96 10.95Q5.5 10.7 5.72 10.14L7 6.8Q7.6 5.5 9 5.5L15 5.5Q16.4 5.5 17 6.8L18.28 10.14Q18.5 10.7 19.04 10.95L19.8 11.3Q21 12 21 13.5L21 16.4Q21 17 20.4 17L3.6 17Q3 17 3 16.4L3 13.5Z"), Layer::line("M7 14H7.1M17 14H17.1M6 10.7H18").width(1.8).cut(), Layer::line("M5.5 17V19.5M18.5 17V19.5")]);
/// Cart.
pub const CART: Icon = Icon::line("Cart", "M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z");
/// Cart, problem.
pub const CART_ALERT: Icon = Icon::layers("Cart, problem", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Cart, done.
pub const CART_CHECK: Icon = Icon::layers("Cart, done", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Cart, later.
pub const CART_CLOCK: Icon = Icon::layers("Cart, later", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Cart, discard.
pub const CART_CLOSE: Icon = Icon::layers("Cart, discard", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Cart, download.
pub const CART_DOWNLOAD: Icon = Icon::layers("Cart, download", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Cart, remove.
pub const CART_MINUS: Icon = Icon::layers("Cart, remove", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Cart, off.
pub const CART_OFF: Icon = Icon::layers("Cart, off", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Cart, add.
pub const CART_PLUS: Icon = Icon::layers("Cart, add", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Cart, search.
pub const CART_SEARCH: Icon = Icon::layers("Cart, search", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Cart, share.
pub const CART_SHARE: Icon = Icon::layers("Cart, share", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Cart, upload.
pub const CART_UPLOAD: Icon = Icon::layers("Cart, upload", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Cassette.
pub const CASSETTE: Icon = Icon::line("Cassette", "M4.7 5.5H19.3Q21.5 5.5 21.5 7.7V16.3Q21.5 18.5 19.3 18.5H4.7Q2.5 18.5 2.5 16.3V7.7Q2.5 5.5 4.7 5.5ZM6.2 11A1.8 1.8 0 1 0 9.8 11A1.8 1.8 0 1 0 6.2 11ZM14.2 11A1.8 1.8 0 1 0 17.8 11A1.8 1.8 0 1 0 14.2 11ZM8 15.3H16");
/// Cassette, filled.
pub const CASSETTE_SOLID: Icon = Icon::layers("Cassette, filled", &[Layer::solid("M4.7 5.5H19.3Q21.5 5.5 21.5 7.7V16.3Q21.5 18.5 19.3 18.5H4.7Q2.5 18.5 2.5 16.3V7.7Q2.5 5.5 4.7 5.5Z"), Layer::line("M4.7 5.5H19.3Q21.5 5.5 21.5 7.7V16.3Q21.5 18.5 19.3 18.5H4.7Q2.5 18.5 2.5 16.3V7.7Q2.5 5.5 4.7 5.5Z"), Layer::line("M6.2 11A1.8 1.8 0 1 0 9.8 11A1.8 1.8 0 1 0 6.2 11ZM14.2 11A1.8 1.8 0 1 0 17.8 11A1.8 1.8 0 1 0 14.2 11ZM8 15.3H16").width(1.8).cut()]);
/// Cast.
pub const CAST: Icon = Icon::line("Cast", "M3 9V7Q3 5 5 5H19Q21 5 21 7V17Q21 19 19 19H14M3 13A6 6 0 0 1 9 19M3.5 18.6H3.6");
/// Cat.
pub const CAT: Icon = Icon::line("Cat", "M6 4.67L8.2 6.13Q9.2 6.8 10.38 6.6Q12 6.4 13.62 6.6Q14.8 6.8 15.8 6.13L18 4.67C18.62 4.25 19 4.45 19 5.2L19 13C19 16.87 15.87 20 12 20C8.13 20 5 16.87 5 13L5 5.2C5 4.45 5.38 4.25 6 4.67ZM9 12H9.1M15 12H15.1M11.3 15.7H12.7");
/// Cat, filled.
pub const CAT_SOLID: Icon = Icon::layers("Cat, filled", &[Layer::solid("M6 4.67L8.2 6.13Q9.2 6.8 10.38 6.6Q12 6.4 13.62 6.6Q14.8 6.8 15.8 6.13L18 4.67C18.62 4.25 19 4.45 19 5.2L19 13C19 16.87 15.87 20 12 20C8.13 20 5 16.87 5 13L5 5.2C5 4.45 5.38 4.25 6 4.67Z"), Layer::line("M6 4.67L8.2 6.13Q9.2 6.8 10.38 6.6Q12 6.4 13.62 6.6Q14.8 6.8 15.8 6.13L18 4.67C18.62 4.25 19 4.45 19 5.2L19 13C19 16.87 15.87 20 12 20C8.13 20 5 16.87 5 13L5 5.2C5 4.45 5.38 4.25 6 4.67Z"), Layer::line("M9 12H9.1M15 12H15.1M11.3 15.7H12.7").width(1.8).cut()]);
/// Messages.
pub const CHAT: Icon = Icon::line("Messages", "M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z");
/// Messages, problem.
pub const CHAT_ALERT: Icon = Icon::layers("Messages, problem", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Messages, done.
pub const CHAT_CHECK: Icon = Icon::layers("Messages, done", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Messages, later.
pub const CHAT_CLOCK: Icon = Icon::layers("Messages, later", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Messages, discard.
pub const CHAT_CLOSE: Icon = Icon::layers("Messages, discard", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Someone writes.
pub const CHAT_DOTS: Icon = Icon::line("Someone writes", "M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4ZM8 11.5H8.1M12 11.5H12.1M16 11.5H16.1");
/// Someone writes, filled.
pub const CHAT_DOTS_SOLID: Icon = Icon::layers("Someone writes, filled", &[Layer::solid("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M8 11.5H8.1M12 11.5H12.1M16 11.5H16.1").width(1.8).cut()]);
/// Messages, download.
pub const CHAT_DOWNLOAD: Icon = Icon::layers("Messages, download", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Messages, favorite.
pub const CHAT_HEART: Icon = Icon::layers("Messages, favorite", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Messages, remove.
pub const CHAT_MINUS: Icon = Icon::layers("Messages, remove", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Messages, off.
pub const CHAT_OFF: Icon = Icon::layers("Messages, off", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Messages, add.
pub const CHAT_PLUS: Icon = Icon::layers("Messages, add", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Messages, search.
pub const CHAT_SEARCH: Icon = Icon::layers("Messages, search", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Messages, share.
pub const CHAT_SHARE: Icon = Icon::layers("Messages, share", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Messages, filled.
pub const CHAT_SOLID: Icon = Icon::layers("Messages, filled", &[Layer::solid("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z")]);
/// Messages, with a star.
pub const CHAT_STAR: Icon = Icon::layers("Messages, with a star", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Message with text.
pub const CHAT_TEXT: Icon = Icon::line("Message with text", "M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4ZM8 9.8H16M8 13.5H13");
/// Message with text, filled.
pub const CHAT_TEXT_SOLID: Icon = Icon::layers("Message with text, filled", &[Layer::solid("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M8 9.8H16M8 13.5H13").width(1.8).cut()]);
/// Messages, upload.
pub const CHAT_UPLOAD: Icon = Icon::layers("Messages, upload", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Conversation.
pub const CHATS: Icon = Icon::line("Conversation", "M5 3.5L14 3.5Q16 3.5 16 5.5L16 10.5Q16 12.5 14 12.5L9.3 12.5Q8.5 12.5 7.89 13.02L5.61 14.98C5.27 15.27 5 15.14 5 14.7L5 13.3Q5 12.5 4.21 12.4Q3 12.05 3 10.5L3 5.5Q3 3.5 5 3.5ZM19.5 8.5Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5V20.5L15.5 17.5H11");
/// Conversation, filled.
pub const CHATS_SOLID: Icon = Icon::layers("Conversation, filled", &[Layer::solid("M5 3.5L14 3.5Q16 3.5 16 5.5L16 10.5Q16 12.5 14 12.5L9.3 12.5Q8.5 12.5 7.89 13.02L5.61 14.98C5.27 15.27 5 15.14 5 14.7L5 13.3Q5 12.5 4.21 12.4Q3 12.05 3 10.5L3 5.5Q3 3.5 5 3.5Z"), Layer::line("M5 3.5L14 3.5Q16 3.5 16 5.5L16 10.5Q16 12.5 14 12.5L9.3 12.5Q8.5 12.5 7.89 13.02L5.61 14.98C5.27 15.27 5 15.14 5 14.7L5 13.3Q5 12.5 4.21 12.4Q3 12.05 3 10.5L3 5.5Q3 3.5 5 3.5Z"), Layer::line("M19.5 8.5Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5V20.5L15.5 17.5H11")]);
/// Done.
pub const CHECK: Icon = Icon::line("Done", "M5 12.8L10 17.5L19 7");
/// Check list.
pub const CHECK_LIST: Icon = Icon::line("Check list", "M3.5 7L5 8.5L8 5.5M3.5 16.5L5 18L8 15M12 7H20.5M12 17H20.5");
/// Cooking.
pub const CHEF_HAT: Icon = Icon::line("Cooking", "M7 14V20.5H17V14Q21 13 20.5 9.5Q19.5 6.3 16.3 6.8Q15 3.5 12 3.5T7.7 6.8Q4.5 6.3 3.5 9.5Q3 13 7 14ZM7 17H17");
/// Cooking, filled.
pub const CHEF_HAT_SOLID: Icon = Icon::layers("Cooking, filled", &[Layer::solid("M7 14V20.5H17V14Q21 13 20.5 9.5Q19.5 6.3 16.3 6.8Q15 3.5 12 3.5T7.7 6.8Q4.5 6.3 3.5 9.5Q3 13 7 14Z"), Layer::line("M7 14V20.5H17V14Q21 13 20.5 9.5Q19.5 6.3 16.3 6.8Q15 3.5 12 3.5T7.7 6.8Q4.5 6.3 3.5 9.5Q3 13 7 14Z"), Layer::line("M7 17H17").width(1.8).cut()]);
/// Down.
pub const CHEVRON_DOWN: Icon = Icon::line("Down", "M6 9L12 15L18 9");
/// Back.
pub const CHEVRON_LEFT: Icon = Icon::line("Back", "M15 6L9 12L15 18");
/// Next.
pub const CHEVRON_RIGHT: Icon = Icon::line("Next", "M9 6L15 12L9 18");
/// Up.
pub const CHEVRON_UP: Icon = Icon::line("Up", "M6 15L12 9L18 15");
/// Choose.
pub const CHEVRON_UP_DOWN: Icon = Icon::line("Choose", "M8 9.5L12 5.5L16 9.5M8 14.5L12 18.5L16 14.5");
/// To the bottom.
pub const CHEVRONS_DOWN: Icon = Icon::line("To the bottom", "M6 5.5L12 11.5L18 5.5M6 12L12 18L18 12");
/// To the start.
pub const CHEVRONS_LEFT: Icon = Icon::line("To the start", "M18.5 6L12.5 12L18.5 18M12 6L6 12L12 18");
/// To the end.
pub const CHEVRONS_RIGHT: Icon = Icon::line("To the end", "M5.5 6L11.5 12L5.5 18M12 6L18 12L12 18");
/// To the top.
pub const CHEVRONS_UP: Icon = Icon::line("To the top", "M6 12L12 6L18 12M6 18.5L12 12.5L18 18.5");
/// Circle.
pub const CIRCLE: Icon = Icon::line("Circle", "M3.5 12A8.5 8.5 0 1 0 20.5 12A8.5 8.5 0 1 0 3.5 12Z");
/// Down in a circle.
pub const CIRCLE_ARROW_DOWN: Icon = Icon::layers("Down in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 8.08L12 15.92M8.64 12.56L12 15.92L15.36 12.56")]);
/// Down left in a circle.
pub const CIRCLE_ARROW_DOWN_LEFT: Icon = Icon::layers("Down left in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15.36 8.64L8.64 15.36M13.68 15.36L8.64 15.36L8.64 10.32")]);
/// Down left in a full circle.
pub const CIRCLE_ARROW_DOWN_LEFT_SOLID: Icon = Icon::layers("Down left in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M15.36 8.64L8.64 15.36M13.68 15.36L8.64 15.36L8.64 10.32").cut()]);
/// Down right in a circle.
pub const CIRCLE_ARROW_DOWN_RIGHT: Icon = Icon::layers("Down right in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.64 8.64L15.36 15.36M15.36 10.32L15.36 15.36L10.32 15.36")]);
/// Down right in a full circle.
pub const CIRCLE_ARROW_DOWN_RIGHT_SOLID: Icon = Icon::layers("Down right in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.64 8.64L15.36 15.36M15.36 10.32L15.36 15.36L10.32 15.36").cut()]);
/// Down in a full circle.
pub const CIRCLE_ARROW_DOWN_SOLID: Icon = Icon::layers("Down in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M12 8.08L12 15.92M8.64 12.56L12 15.92L15.36 12.56").cut()]);
/// Left in a circle.
pub const CIRCLE_ARROW_LEFT: Icon = Icon::layers("Left in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15.92 12L8.08 12M11.44 8.64L8.08 12L11.44 15.36")]);
/// Left in a full circle.
pub const CIRCLE_ARROW_LEFT_SOLID: Icon = Icon::layers("Left in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M15.92 12L8.08 12M11.44 8.64L8.08 12L11.44 15.36").cut()]);
/// Right in a circle.
pub const CIRCLE_ARROW_RIGHT: Icon = Icon::layers("Right in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.08 12L15.92 12M12.56 8.64L15.92 12L12.56 15.36")]);
/// Right in a full circle.
pub const CIRCLE_ARROW_RIGHT_SOLID: Icon = Icon::layers("Right in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.08 12L15.92 12M12.56 8.64L15.92 12L12.56 15.36").cut()]);
/// Up in a circle.
pub const CIRCLE_ARROW_UP: Icon = Icon::layers("Up in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 15.92L12 8.08M8.64 11.44L12 8.08L15.36 11.44")]);
/// Up left in a circle.
pub const CIRCLE_ARROW_UP_LEFT: Icon = Icon::layers("Up left in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15.36 15.36L8.64 8.64M8.64 13.68L8.64 8.64L13.68 8.64")]);
/// Up left in a full circle.
pub const CIRCLE_ARROW_UP_LEFT_SOLID: Icon = Icon::layers("Up left in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M15.36 15.36L8.64 8.64M8.64 13.68L8.64 8.64L13.68 8.64").cut()]);
/// Up right in a circle.
pub const CIRCLE_ARROW_UP_RIGHT: Icon = Icon::layers("Up right in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.64 15.36L15.36 8.64M10.32 8.64L15.36 8.64L15.36 13.68")]);
/// Up right in a full circle.
pub const CIRCLE_ARROW_UP_RIGHT_SOLID: Icon = Icon::layers("Up right in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.64 15.36L15.36 8.64M10.32 8.64L15.36 8.64L15.36 13.68").cut()]);
/// Up in a full circle.
pub const CIRCLE_ARROW_UP_SOLID: Icon = Icon::layers("Up in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M12 15.92L12 8.08M8.64 11.44L12 8.08L15.36 11.44").cut()]);
/// Asterisk in a circle.
pub const CIRCLE_ASTERISK: Icon = Icon::layers("Asterisk in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 7.52L12 16.48M8.08 9.76L15.92 14.24M15.92 9.76L8.08 14.24")]);
/// Asterisk in a full circle.
pub const CIRCLE_ASTERISK_SOLID: Icon = Icon::layers("Asterisk in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M12 7.52L12 16.48M8.08 9.76L15.92 14.24M15.92 9.76L8.08 14.24").cut()]);
/// Backward in a circle.
pub const CIRCLE_BACKWARD: Icon = Icon::layers("Backward in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M16.37 8.3L12.78 10.99Q11.44 12 12.78 13.01L16.37 15.7C17.16 16.29 17.71 16.02 17.71 15.02L17.71 8.98C17.71 7.98 17.16 7.71 16.37 8.3ZM10.88 8.3L7.3 10.99Q5.95 12 7.3 13.01L10.88 15.7C11.68 16.29 12.22 16.02 12.22 15.02L12.22 8.98C12.22 7.98 11.68 7.71 10.88 8.3Z")]);
/// Backward in a full circle.
pub const CIRCLE_BACKWARD_SOLID: Icon = Icon::layers("Backward in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M16.37 8.3L12.78 10.99Q11.44 12 12.78 13.01L16.37 15.7C17.16 16.29 17.71 16.02 17.71 15.02L17.71 8.98C17.71 7.98 17.16 7.71 16.37 8.3ZM10.88 8.3L7.3 10.99Q5.95 12 7.3 13.01L10.88 15.7C11.68 16.29 12.22 16.02 12.22 15.02L12.22 8.98C12.22 7.98 11.68 7.71 10.88 8.3Z").cut()]);
/// Baht in a circle.
pub const CIRCLE_BAHT: Icon = Icon::layers("Baht in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M9.52 7.66L12.31 7.66C13.47 7.66 14.42 8.6 14.42 9.77C14.42 10.93 13.47 11.88 12.31 11.88L9.52 11.88L9.52 7.66ZM9.52 11.88L12.81 11.88C14.04 11.88 15.04 12.88 15.04 14.11C15.04 15.34 14.04 16.34 12.81 16.34L9.52 16.34L9.52 11.88ZM11.38 6.3L11.38 7.66M11.38 16.34L11.38 17.7")]);
/// Baht in a full circle.
pub const CIRCLE_BAHT_SOLID: Icon = Icon::layers("Baht in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M9.52 7.66L12.31 7.66C13.47 7.66 14.42 8.6 14.42 9.77C14.42 10.93 13.47 11.88 12.31 11.88L9.52 11.88L9.52 7.66ZM9.52 11.88L12.81 11.88C14.04 11.88 15.04 12.88 15.04 14.11C15.04 15.34 14.04 16.34 12.81 16.34L9.52 16.34L9.52 11.88ZM11.38 6.3L11.38 7.66M11.38 16.34L11.38 17.7").cut()]);
/// Power in a circle.
pub const CIRCLE_BOLT: Icon = Icon::layers("Power in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M12.1 7.2L8.63 11.59C7.99 12.41 8.28 13.01 9.32 13.01L9.64 13.01Q11.44 13.01 11.18 14.79L10.95 16.39C10.85 17.07 11.48 17.34 11.9 16.8L15.37 12.41C16.01 11.59 15.72 10.99 14.68 10.99L14.36 10.99Q12.56 10.99 12.82 9.21L13.05 7.61C13.15 6.93 12.52 6.66 12.1 7.2Z")]);
/// Power in a full circle.
pub const CIRCLE_BOLT_SOLID: Icon = Icon::layers("Power in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M12.1 7.2L8.63 11.59C7.99 12.41 8.28 13.01 9.32 13.01L9.64 13.01Q11.44 13.01 11.18 14.79L10.95 16.39C10.85 17.07 11.48 17.34 11.9 16.8L15.37 12.41C16.01 11.59 15.72 10.99 14.68 10.99L14.36 10.99Q12.56 10.99 12.82 9.21L13.05 7.61C13.15 6.93 12.52 6.66 12.1 7.2Z").cut()]);
/// Bookmark in a circle.
pub const CIRCLE_BOOKMARK: Icon = Icon::layers("Bookmark in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M9.48 7.24L14.52 7.24Q15.36 7.24 15.36 8.08L15.36 16.09C15.36 16.49 15.14 16.6 14.82 16.36L12.54 14.64Q12 14.24 11.46 14.64L9.18 16.36C8.86 16.6 8.64 16.49 8.64 16.09L8.64 8.08Q8.64 7.24 9.48 7.24Z")]);
/// Bookmark in a full circle.
pub const CIRCLE_BOOKMARK_SOLID: Icon = Icon::layers("Bookmark in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M9.48 7.24L14.52 7.24Q15.36 7.24 15.36 8.08L15.36 16.09C15.36 16.49 15.14 16.6 14.82 16.36L12.54 14.64Q12 14.24 11.46 14.64L9.18 16.36C8.86 16.6 8.64 16.49 8.64 16.09L8.64 8.08Q8.64 7.24 9.48 7.24Z").cut()]);
/// Done in a circle.
pub const CIRCLE_CHECK: Icon = Icon::layers("Done in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M7.66 12.5L10.76 15.41L16.34 8.9")]);
/// Done in a full circle.
pub const CIRCLE_CHECK_SOLID: Icon = Icon::layers("Done in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M7.66 12.5L10.76 15.41L16.34 8.9").cut()]);
/// Down in a circle.
pub const CIRCLE_CHEVRON_DOWN: Icon = Icon::layers("Down in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.64 10.32L12 13.68L15.36 10.32")]);
/// Down in a full circle.
pub const CIRCLE_CHEVRON_DOWN_SOLID: Icon = Icon::layers("Down in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.64 10.32L12 13.68L15.36 10.32").cut()]);
/// Back in a circle.
pub const CIRCLE_CHEVRON_LEFT: Icon = Icon::layers("Back in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M13.68 8.64L10.32 12L13.68 15.36")]);
/// Back in a full circle.
pub const CIRCLE_CHEVRON_LEFT_SOLID: Icon = Icon::layers("Back in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M13.68 8.64L10.32 12L13.68 15.36").cut()]);
/// Next in a circle.
pub const CIRCLE_CHEVRON_RIGHT: Icon = Icon::layers("Next in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M10.32 8.64L13.68 12L10.32 15.36")]);
/// Next in a full circle.
pub const CIRCLE_CHEVRON_RIGHT_SOLID: Icon = Icon::layers("Next in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M10.32 8.64L13.68 12L10.32 15.36").cut()]);
/// Up in a circle.
pub const CIRCLE_CHEVRON_UP: Icon = Icon::layers("Up in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.64 13.68L12 10.32L15.36 13.68")]);
/// Up in a full circle.
pub const CIRCLE_CHEVRON_UP_SOLID: Icon = Icon::layers("Up in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.64 13.68L12 10.32L15.36 13.68").cut()]);
/// Close in a circle.
pub const CIRCLE_CLOSE: Icon = Icon::layers("Close in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.59 8.59L15.41 15.41M15.41 8.59L8.59 15.41")]);
/// Close in a full circle.
pub const CIRCLE_CLOSE_SOLID: Icon = Icon::layers("Close in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.59 8.59L15.41 15.41M15.41 8.59L8.59 15.41").cut()]);
/// Code in a circle.
pub const CIRCLE_CODE: Icon = Icon::layers("Code in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M9.76 9.2L6.96 12L9.76 14.8M14.24 9.2L17.04 12L14.24 14.8M12.95 7.8L11.05 16.2")]);
/// Code in a full circle.
pub const CIRCLE_CODE_SOLID: Icon = Icon::layers("Code in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M9.76 9.2L6.96 12L9.76 14.8M14.24 9.2L17.04 12L14.24 14.8M12.95 7.8L11.05 16.2").cut()]);
/// Dollar in a circle.
pub const CIRCLE_DOLLAR: Icon = Icon::layers("Dollar in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 6.48L12 17.52M14.7 9.6Q14.1 7.8 12 7.8Q9.3 7.8 9.3 9.78Q9.3 11.58 12 12Q14.88 12.42 14.88 14.28Q14.88 16.2 12 16.2Q9.6 16.2 9 14.4")]);
/// Dollar in a full circle.
pub const CIRCLE_DOLLAR_SOLID: Icon = Icon::layers("Dollar in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M12 6.48L12 17.52M14.7 9.6Q14.1 7.8 12 7.8Q9.3 7.8 9.3 9.78Q9.3 11.58 12 12Q14.88 12.42 14.88 14.28Q14.88 16.2 12 16.2Q9.6 16.2 9 14.4").cut()]);
/// Equal in a circle.
pub const CIRCLE_EQUAL: Icon = Icon::layers("Equal in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.08 10.32L15.92 10.32M8.08 13.68L15.92 13.68")]);
/// Equal in a full circle.
pub const CIRCLE_EQUAL_SOLID: Icon = Icon::layers("Equal in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.08 10.32L15.92 10.32M8.08 13.68L15.92 13.68").cut()]);
/// Euro in a circle.
pub const CIRCLE_EURO: Icon = Icon::layers("Euro in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15.6 8.7C13.81 7.04 11.02 7.11 9.32 8.86C7.61 10.61 7.61 13.39 9.32 15.14C11.02 16.89 13.81 16.96 15.6 15.3M6.9 10.98L12.9 10.98M6.9 13.02L12.9 13.02")]);
/// Euro in a full circle.
pub const CIRCLE_EURO_SOLID: Icon = Icon::layers("Euro in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M15.6 8.7C13.81 7.04 11.02 7.11 9.32 8.86C7.61 10.61 7.61 13.39 9.32 15.14C11.02 16.89 13.81 16.96 15.6 15.3M6.9 10.98L12.9 10.98M6.9 13.02L12.9 13.02").cut()]);
/// Flag in a circle.
pub const CIRCLE_FLAG: Icon = Icon::layers("Flag in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.36 17.04L8.36 7.52M8.36 7.8Q10.32 6.68 12 7.8Q13.68 8.92 15.92 7.8L15.92 12.84Q13.96 13.96 12 12.84Q10.04 11.72 8.36 12.84")]);
/// Flag in a full circle.
pub const CIRCLE_FLAG_SOLID: Icon = Icon::layers("Flag in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.36 17.04L8.36 7.52M8.36 7.8Q10.32 6.68 12 7.8Q13.68 8.92 15.92 7.8L15.92 12.84Q13.96 13.96 12 12.84Q10.04 11.72 8.36 12.84").cut()]);
/// Forward in a circle.
pub const CIRCLE_FORWARD: Icon = Icon::layers("Forward in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M7.63 8.3L11.22 10.99Q12.56 12 11.22 13.01L7.63 15.7C6.84 16.29 6.29 16.02 6.29 15.02L6.29 8.98C6.29 7.98 6.84 7.71 7.63 8.3ZM13.12 8.3L16.7 10.99Q18.05 12 16.7 13.01L13.12 15.7C12.32 16.29 11.78 16.02 11.78 15.02L11.78 8.98C11.78 7.98 12.32 7.71 13.12 8.3Z")]);
/// Forward in a full circle.
pub const CIRCLE_FORWARD_SOLID: Icon = Icon::layers("Forward in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M7.63 8.3L11.22 10.99Q12.56 12 11.22 13.01L7.63 15.7C6.84 16.29 6.29 16.02 6.29 15.02L6.29 8.98C6.29 7.98 6.84 7.71 7.63 8.3ZM13.12 8.3L16.7 10.99Q18.05 12 16.7 13.01L13.12 15.7C12.32 16.29 11.78 16.02 11.78 15.02L11.78 8.98C11.78 7.98 12.32 7.71 13.12 8.3Z").cut()]);
/// Number in a circle.
pub const CIRCLE_HASH: Icon = Icon::layers("Number in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M10.65 7.41L9.57 16.59M14.43 7.41L13.35 16.59M7.95 10.11L16.59 10.11M7.41 13.89L16.05 13.89").width(1.8)]);
/// Number in a full circle.
pub const CIRCLE_HASH_SOLID: Icon = Icon::layers("Number in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M10.65 7.41L9.57 16.59M14.43 7.41L13.35 16.59M7.95 10.11L16.59 10.11M7.41 13.89L16.05 13.89").width(1.8).cut()]);
/// Favorite in a circle.
pub const CIRCLE_HEART: Icon = Icon::layers("Favorite in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M10.92 16.58C8.01 14.35 6.62 12.43 6.62 10.32C6.62 8.64 7.91 7.41 9.42 7.41C10.08 7.41 10.66 7.6 11.14 7.96Q12 8.98 12.86 7.96C13.34 7.6 13.92 7.41 14.58 7.41C16.09 7.41 17.38 8.64 17.38 10.32C17.38 12.43 15.99 14.35 13.08 16.58Q12 17.38 10.92 16.58Z")]);
/// Favorite in a full circle.
pub const CIRCLE_HEART_SOLID: Icon = Icon::layers("Favorite in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M10.92 16.58C8.01 14.35 6.62 12.43 6.62 10.32C6.62 8.64 7.91 7.41 9.42 7.41C10.08 7.41 10.66 7.6 11.14 7.96Q12 8.98 12.86 7.96C13.34 7.6 13.92 7.41 14.58 7.41C16.09 7.41 17.38 8.64 17.38 10.32C17.38 12.43 15.99 14.35 13.08 16.58Q12 17.38 10.92 16.58Z").cut()]);
/// Home in a circle.
pub const CIRCLE_HOME: Icon = Icon::layers("Home in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M11.5 7.7Q12 7.3 12.5 7.7L16.3 10.9Q16.7 11.25 16.7 11.75L16.7 15.5Q16.7 16.5 15.7 16.5L13.7 16.5L13.7 13.8Q13.7 13.2 13.1 13.2L10.9 13.2Q10.3 13.2 10.3 13.8L10.3 16.5L8.3 16.5Q7.3 16.5 7.3 15.5L7.3 11.75Q7.3 11.25 7.7 10.9L11.5 7.7Z")]);
/// Home in a full circle.
pub const CIRCLE_HOME_SOLID: Icon = Icon::layers("Home in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M11.5 7.7Q12 7.3 12.5 7.7L16.3 10.9Q16.7 11.25 16.7 11.75L16.7 15.5Q16.7 16.5 15.7 16.5L13.7 16.5L13.7 13.8Q13.7 13.2 13.1 13.2L10.9 13.2Q10.3 13.2 10.3 13.8L10.3 16.5L8.3 16.5Q7.3 16.5 7.3 15.5L7.3 11.75Q7.3 11.25 7.7 10.9L11.5 7.7Z").cut()]);
/// Menu in a circle.
pub const CIRCLE_MENU: Icon = Icon::layers("Menu in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M7.6 9.25L16.4 9.25M7.6 12L16.4 12M7.6 14.75L16.4 14.75")]);
/// Menu in a full circle.
pub const CIRCLE_MENU_SOLID: Icon = Icon::layers("Menu in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M7.6 9.25L16.4 9.25M7.6 12L16.4 12M7.6 14.75L16.4 14.75").cut()]);
/// Remove in a circle.
pub const CIRCLE_MINUS: Icon = Icon::layers("Remove in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M7.66 12L16.34 12")]);
/// Remove in a full circle.
pub const CIRCLE_MINUS_SOLID: Icon = Icon::layers("Remove in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M7.66 12L16.34 12").cut()]);
/// More in a circle.
pub const CIRCLE_MORE: Icon = Icon::layers("More in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M6.96 12C6.96 12.6 7.44 13.08 8.04 13.08C8.64 13.08 9.12 12.6 9.12 12C9.12 11.4 8.64 10.92 8.04 10.92C7.44 10.92 6.96 11.4 6.96 12ZM10.92 12C10.92 12.6 11.4 13.08 12 13.08C12.6 13.08 13.08 12.6 13.08 12C13.08 11.4 12.6 10.92 12 10.92C11.4 10.92 10.92 11.4 10.92 12ZM14.88 12C14.88 12.6 15.36 13.08 15.96 13.08C16.56 13.08 17.04 12.6 17.04 12C17.04 11.4 16.56 10.92 15.96 10.92C15.36 10.92 14.88 11.4 14.88 12Z")]);
/// More in a full circle.
pub const CIRCLE_MORE_SOLID: Icon = Icon::layers("More in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M6.96 12C6.96 12.6 7.44 13.08 8.04 13.08C8.64 13.08 9.12 12.6 9.12 12C9.12 11.4 8.64 10.92 8.04 10.92C7.44 10.92 6.96 11.4 6.96 12ZM10.92 12C10.92 12.6 11.4 13.08 12 13.08C12.6 13.08 13.08 12.6 13.08 12C13.08 11.4 12.6 10.92 12 10.92C11.4 10.92 10.92 11.4 10.92 12ZM14.88 12C14.88 12.6 15.36 13.08 15.96 13.08C16.56 13.08 17.04 12.6 17.04 12C17.04 11.4 16.56 10.92 15.96 10.92C15.36 10.92 14.88 11.4 14.88 12Z").cut()]);
/// Music in a circle.
pub const CIRCLE_MUSIC: Icon = Icon::layers("Music in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M10.32 15.08L10.32 8.36L16.2 7.24L16.2 13.96M7.52 15.08C7.52 15.85 8.15 16.48 8.92 16.48C9.69 16.48 10.32 15.85 10.32 15.08C10.32 14.31 9.69 13.68 8.92 13.68C8.15 13.68 7.52 14.31 7.52 15.08ZM13.4 13.96C13.4 14.73 14.03 15.36 14.8 15.36C15.57 15.36 16.2 14.73 16.2 13.96C16.2 13.19 15.57 12.56 14.8 12.56C14.03 12.56 13.4 13.19 13.4 13.96Z")]);
/// Music in a full circle.
pub const CIRCLE_MUSIC_SOLID: Icon = Icon::layers("Music in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M10.32 15.08L10.32 8.36L16.2 7.24L16.2 13.96M7.52 15.08C7.52 15.85 8.15 16.48 8.92 16.48C9.69 16.48 10.32 15.85 10.32 15.08C10.32 14.31 9.69 13.68 8.92 13.68C8.15 13.68 7.52 14.31 7.52 15.08ZM13.4 13.96C13.4 14.73 14.03 15.36 14.8 15.36C15.57 15.36 16.2 14.73 16.2 13.96C16.2 13.19 15.57 12.56 14.8 12.56C14.03 12.56 13.4 13.19 13.4 13.96Z").cut()]);
/// Pause in a circle.
pub const CIRCLE_PAUSE: Icon = Icon::layers("Pause in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M9.2 7.52L10.1 7.52Q10.88 7.52 10.88 8.3L10.88 15.7Q10.88 16.48 10.1 16.48L9.2 16.48Q8.42 16.48 8.42 15.7L8.42 8.3Q8.42 7.52 9.2 7.52ZM13.9 7.52L14.8 7.52Q15.58 7.52 15.58 8.3L15.58 15.7Q15.58 16.48 14.8 16.48L13.9 16.48Q13.12 16.48 13.12 15.7L13.12 8.3Q13.12 7.52 13.9 7.52Z")]);
/// Pause in a full circle.
pub const CIRCLE_PAUSE_SOLID: Icon = Icon::layers("Pause in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M9.2 7.52L10.1 7.52Q10.88 7.52 10.88 8.3L10.88 15.7Q10.88 16.48 10.1 16.48L9.2 16.48Q8.42 16.48 8.42 15.7L8.42 8.3Q8.42 7.52 9.2 7.52ZM13.9 7.52L14.8 7.52Q15.58 7.52 15.58 8.3L15.58 15.7Q15.58 16.48 14.8 16.48L13.9 16.48Q13.12 16.48 13.12 15.7L13.12 8.3Q13.12 7.52 13.9 7.52Z").cut()]);
/// Percent in a circle.
pub const CIRCLE_PERCENT: Icon = Icon::layers("Percent in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15.64 8.36L8.36 15.64M7.8 9.2C7.8 9.97 8.43 10.6 9.2 10.6C9.97 10.6 10.6 9.97 10.6 9.2C10.6 8.43 9.97 7.8 9.2 7.8C8.43 7.8 7.8 8.43 7.8 9.2ZM13.4 14.8C13.4 15.57 14.03 16.2 14.8 16.2C15.57 16.2 16.2 15.57 16.2 14.8C16.2 14.03 15.57 13.4 14.8 13.4C14.03 13.4 13.4 14.03 13.4 14.8Z")]);
/// Percent in a full circle.
pub const CIRCLE_PERCENT_SOLID: Icon = Icon::layers("Percent in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M15.64 8.36L8.36 15.64M7.8 9.2C7.8 9.97 8.43 10.6 9.2 10.6C9.97 10.6 10.6 9.97 10.6 9.2C10.6 8.43 9.97 7.8 9.2 7.8C8.43 7.8 7.8 8.43 7.8 9.2ZM13.4 14.8C13.4 15.57 14.03 16.2 14.8 16.2C15.57 16.2 16.2 15.57 16.2 14.8C16.2 14.03 15.57 13.4 14.8 13.4C14.03 13.4 13.4 14.03 13.4 14.8Z").cut()]);
/// Play in a circle.
pub const CIRCLE_PLAY: Icon = Icon::layers("Play in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M10.75 7.45L16.16 10.72C17.61 11.6 17.61 12.4 16.16 13.28L10.75 16.55C9.38 17.38 8.64 16.96 8.64 15.36L8.64 8.64C8.64 7.04 9.38 6.62 10.75 7.45Z")]);
/// Play in a full circle.
pub const CIRCLE_PLAY_SOLID: Icon = Icon::layers("Play in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M10.75 7.45L16.16 10.72C17.61 11.6 17.61 12.4 16.16 13.28L10.75 16.55C9.38 17.38 8.64 16.96 8.64 15.36L8.64 8.64C8.64 7.04 9.38 6.62 10.75 7.45Z").cut()]);
/// Add in a circle.
pub const CIRCLE_PLUS: Icon = Icon::layers("Add in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 7.66L12 16.34M7.66 12L16.34 12")]);
/// Add in a full circle.
pub const CIRCLE_PLUS_SOLID: Icon = Icon::layers("Add in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M12 7.66L12 16.34M7.66 12L16.34 12").cut()]);
/// Pound in a circle.
pub const CIRCLE_POUND: Icon = Icon::layers("Pound in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15 9.3Q14.4 7.38 12.48 7.38Q10.2 7.38 10.2 9.9L10.2 13.8Q10.2 15.6 8.7 16.5L15.3 16.5M8.4 12.3L13.2 12.3")]);
/// Pound in a full circle.
pub const CIRCLE_POUND_SOLID: Icon = Icon::layers("Pound in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M15 9.3Q14.4 7.38 12.48 7.38Q10.2 7.38 10.2 9.9L10.2 13.8Q10.2 15.6 8.7 16.5L15.3 16.5M8.4 12.3L13.2 12.3").cut()]);
/// Circle, filled.
pub const CIRCLE_SOLID: Icon = Icon::layers("Circle, filled", &[Layer::solid("M3.5 12A8.5 8.5 0 1 0 20.5 12A8.5 8.5 0 1 0 3.5 12Z"), Layer::line("M3.5 12A8.5 8.5 0 1 0 20.5 12A8.5 8.5 0 1 0 3.5 12Z")]);
/// Star in a circle.
pub const CIRCLE_STAR: Icon = Icon::layers("Star in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M12.74 7.53L13.17 8.39Q13.91 9.89 15.57 10.14L16.51 10.27C17.49 10.42 17.68 11 16.98 11.69L16.29 12.35Q15.09 13.53 15.38 15.18L15.53 16.12C15.7 17.09 15.2 17.45 14.33 16.99L13.49 16.55Q12 15.77 10.51 16.55L9.67 16.99C8.8 17.45 8.3 17.09 8.47 16.12L8.62 15.18Q8.91 13.53 7.71 12.35L7.02 11.69C6.32 11 6.51 10.42 7.49 10.27L8.43 10.14Q10.09 9.89 10.83 8.39L11.26 7.53C11.69 6.65 12.31 6.65 12.74 7.53Z")]);
/// Star in a full circle.
pub const CIRCLE_STAR_SOLID: Icon = Icon::layers("Star in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M12.74 7.53L13.17 8.39Q13.91 9.89 15.57 10.14L16.51 10.27C17.49 10.42 17.68 11 16.98 11.69L16.29 12.35Q15.09 13.53 15.38 15.18L15.53 16.12C15.7 17.09 15.2 17.45 14.33 16.99L13.49 16.55Q12 15.77 10.51 16.55L9.67 16.99C8.8 17.45 8.3 17.09 8.47 16.12L8.62 15.18Q8.91 13.53 7.71 12.35L7.02 11.69C6.32 11 6.51 10.42 7.49 10.27L8.43 10.14Q10.09 9.89 10.83 8.39L11.26 7.53C11.69 6.65 12.31 6.65 12.74 7.53Z").cut()]);
/// Stop in a circle.
pub const CIRCLE_STOP: Icon = Icon::layers("Stop in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M9.2 8.08L14.8 8.08Q15.92 8.08 15.92 9.2L15.92 14.8Q15.92 15.92 14.8 15.92L9.2 15.92Q8.08 15.92 8.08 14.8L8.08 9.2Q8.08 8.08 9.2 8.08Z")]);
/// Stop in a full circle.
pub const CIRCLE_STOP_SOLID: Icon = Icon::layers("Stop in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M9.2 8.08L14.8 8.08Q15.92 8.08 15.92 9.2L15.92 14.8Q15.92 15.92 14.8 15.92L9.2 15.92Q8.08 15.92 8.08 14.8L8.08 9.2Q8.08 8.08 9.2 8.08Z").cut()]);
/// Person in a circle.
pub const CIRCLE_USER: Icon = Icon::layers("Person in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M9.8 9.53C9.8 10.74 10.78 11.72 12 11.72C13.22 11.72 14.2 10.74 14.2 9.53C14.2 8.31 13.22 7.32 12 7.32C10.78 7.32 9.8 8.31 9.8 9.53ZM7.6 15.96C7.6 14.09 9.53 12.82 12 12.82C14.47 12.82 16.4 14.09 16.4 15.96Q16.4 16.84 15.52 16.84L8.48 16.84Q7.6 16.84 7.6 15.96Z")]);
/// Person in a full circle.
pub const CIRCLE_USER_SOLID: Icon = Icon::layers("Person in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M9.8 9.53C9.8 10.74 10.78 11.72 12 11.72C13.22 11.72 14.2 10.74 14.2 9.53C14.2 8.31 13.22 7.32 12 7.32C10.78 7.32 9.8 8.31 9.8 9.53ZM7.6 15.96C7.6 14.09 9.53 12.82 12 12.82C14.47 12.82 16.4 14.09 16.4 15.96Q16.4 16.84 15.52 16.84L8.48 16.84Q7.6 16.84 7.6 15.96Z").cut()]);
/// Yen in a circle.
pub const CIRCLE_YEN: Icon = Icon::layers("Yen in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.4 7.5L12 12L15.6 7.5M12 12L12 16.8M9.3 12.3L14.7 12.3M9.3 14.52L14.7 14.52")]);
/// Yen in a full circle.
pub const CIRCLE_YEN_SOLID: Icon = Icon::layers("Yen in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.4 7.5L12 12L15.6 7.5M12 12L12 16.8M9.3 12.3L14.7 12.3M9.3 14.52L14.7 14.52").cut()]);
/// City.
pub const CITY: Icon = Icon::line("City", "M5.5 3.5H11.5Q13 3.5 13 5V19Q13 20.5 11.5 20.5H5.5Q4 20.5 4 19V5Q4 3.5 5.5 3.5ZM13 9H18.5Q20 9 20 10.5V20.5H13ZM13 9V20.5M8.5 8H8.6M8.5 12H8.6M8.5 16H8.6M16.5 13H16.6M16.5 16.7H16.6");
/// City, filled.
pub const CITY_SOLID: Icon = Icon::layers("City, filled", &[Layer::solid("M5.5 3.5H11.5Q13 3.5 13 5V19Q13 20.5 11.5 20.5H5.5Q4 20.5 4 19V5Q4 3.5 5.5 3.5ZM13 9H18.5Q20 9 20 10.5V20.5H13Z"), Layer::line("M5.5 3.5H11.5Q13 3.5 13 5V19Q13 20.5 11.5 20.5H5.5Q4 20.5 4 19V5Q4 3.5 5.5 3.5ZM13 9H18.5Q20 9 20 10.5V20.5H13Z"), Layer::line("M13 9V20.5M8.5 8H8.6M8.5 12H8.6M8.5 16H8.6M16.5 13H16.6M16.5 16.7H16.6").width(1.8).cut()]);
/// Scene.
pub const CLAPPERBOARD: Icon = Icon::line("Scene", "M3.5 10H20.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5ZM3.5 10L3 6.7L19.3 3.2L20 6.3L3.5 10M8.5 5.8L11 8.2M13.5 4.7L16 7.1");
/// Scene, filled.
pub const CLAPPERBOARD_SOLID: Icon = Icon::layers("Scene, filled", &[Layer::solid("M3.5 10H20.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5Z"), Layer::line("M3.5 10H20.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5Z"), Layer::line("M3.5 10L3 6.7L19.3 3.2L20 6.3L3.5 10M8.5 5.8L11 8.2M13.5 4.7L16 7.1")]);
/// Clipboard.
pub const CLIPBOARD: Icon = Icon::line("Clipboard", "M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z");
/// Clipboard, problem.
pub const CLIPBOARD_ALERT: Icon = Icon::layers("Clipboard, problem", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Clipboard, done.
pub const CLIPBOARD_CHECK: Icon = Icon::layers("Clipboard, done", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Clipboard, later.
pub const CLIPBOARD_CLOCK: Icon = Icon::layers("Clipboard, later", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Clipboard, discard.
pub const CLIPBOARD_CLOSE: Icon = Icon::layers("Clipboard, discard", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Clipboard, download.
pub const CLIPBOARD_DOWNLOAD: Icon = Icon::layers("Clipboard, download", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Clipboard, favorite.
pub const CLIPBOARD_HEART: Icon = Icon::layers("Clipboard, favorite", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Clipboard, remove.
pub const CLIPBOARD_MINUS: Icon = Icon::layers("Clipboard, remove", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Clipboard, add.
pub const CLIPBOARD_PLUS: Icon = Icon::layers("Clipboard, add", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Clipboard, search.
pub const CLIPBOARD_SEARCH: Icon = Icon::layers("Clipboard, search", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Clipboard, share.
pub const CLIPBOARD_SHARE: Icon = Icon::layers("Clipboard, share", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Clipboard, filled.
pub const CLIPBOARD_SOLID: Icon = Icon::layers("Clipboard, filled", &[Layer::solid("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5Z"), Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5Z"), Layer::line("M10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z").width(4.6).cut(), Layer::line("M10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z")]);
/// Clipboard, with a star.
pub const CLIPBOARD_STAR: Icon = Icon::layers("Clipboard, with a star", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Clipboard, upload.
pub const CLIPBOARD_UPLOAD: Icon = Icon::layers("Clipboard, upload", &[Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5ZM10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Time.
pub const CLOCK: Icon = Icon::line("Time", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 7V12L15.5 14");
/// Time, filled.
pub const CLOCK_SOLID: Icon = Icon::layers("Time, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 7V12L15.5 14").width(1.8).cut()]);
/// Close.
pub const CLOSE: Icon = Icon::line("Close", "M6.5 6.5L17.5 17.5M17.5 6.5L6.5 17.5");
/// Cloud.
pub const CLOUD: Icon = Icon::line("Cloud", "M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z");
/// Cloud, problem.
pub const CLOUD_ALERT: Icon = Icon::layers("Cloud, problem", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Cloud, done.
pub const CLOUD_CHECK: Icon = Icon::layers("Cloud, done", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Cloud, later.
pub const CLOUD_CLOCK: Icon = Icon::layers("Cloud, later", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Cloud, discard.
pub const CLOUD_CLOSE: Icon = Icon::layers("Cloud, discard", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Cloud, download.
pub const CLOUD_DOWNLOAD: Icon = Icon::layers("Cloud, download", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Fog.
pub const CLOUD_FOG: Icon = Icon::line("Fog", "M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5ZM5 18H19M8 21.3H16");
/// Fog, filled.
pub const CLOUD_FOG_SOLID: Icon = Icon::layers("Fog, filled", &[Layer::solid("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M5 18H19M8 21.3H16")]);
/// Cloud, favorite.
pub const CLOUD_HEART: Icon = Icon::layers("Cloud, favorite", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Thunderstorm.
pub const CLOUD_LIGHTNING: Icon = Icon::line("Thunderstorm", "M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5ZM13 16.8L11 19.2H13.6L11.8 21.4");
/// Thunderstorm, filled.
pub const CLOUD_LIGHTNING_SOLID: Icon = Icon::layers("Thunderstorm, filled", &[Layer::solid("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M13 16.8L11 19.2H13.6L11.8 21.4")]);
/// Cloud, remove.
pub const CLOUD_MINUS: Icon = Icon::layers("Cloud, remove", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Cloud, off.
pub const CLOUD_OFF: Icon = Icon::layers("Cloud, off", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Cloud, add.
pub const CLOUD_PLUS: Icon = Icon::layers("Cloud, add", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Rain.
pub const CLOUD_RAIN: Icon = Icon::line("Rain", "M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5ZM8 18L7.2 20.7M12 18L11.2 20.7M16 18L15.2 20.7");
/// Rain, filled.
pub const CLOUD_RAIN_SOLID: Icon = Icon::layers("Rain, filled", &[Layer::solid("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M8 18L7.2 20.7M12 18L11.2 20.7M16 18L15.2 20.7")]);
/// Cloud, search.
pub const CLOUD_SEARCH: Icon = Icon::layers("Cloud, search", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Cloud, share.
pub const CLOUD_SHARE: Icon = Icon::layers("Cloud, share", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Snow.
pub const CLOUD_SNOW: Icon = Icon::line("Snow", "M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5ZM8 18H8.1M12 20.5H12.1M16 18H16.1");
/// Snow, filled.
pub const CLOUD_SNOW_SOLID: Icon = Icon::layers("Snow, filled", &[Layer::solid("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M8 18H8.1M12 20.5H12.1M16 18H16.1")]);
/// Cloud, filled.
pub const CLOUD_SOLID: Icon = Icon::layers("Cloud, filled", &[Layer::solid("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z")]);
/// Cloud, with a star.
pub const CLOUD_STAR: Icon = Icon::layers("Cloud, with a star", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Partly cloudy.
pub const CLOUD_SUN: Icon = Icon::line("Partly cloudy", "M9.5 19.5A3.8 3.8 0 0 1 9.3 12A5 5 0 0 1 18.7 13A3.3 3.3 0 0 1 18.5 19.5ZM5.3 11A3.7 3.7 0 1 1 11.5 7.5M8 2.2H8.1M2.3 8H2.4M3.9 3.9H4M12.3 3.9H12.4");
/// Partly cloudy, filled.
pub const CLOUD_SUN_SOLID: Icon = Icon::layers("Partly cloudy, filled", &[Layer::solid("M9.5 19.5A3.8 3.8 0 0 1 9.3 12A5 5 0 0 1 18.7 13A3.3 3.3 0 0 1 18.5 19.5Z"), Layer::line("M9.5 19.5A3.8 3.8 0 0 1 9.3 12A5 5 0 0 1 18.7 13A3.3 3.3 0 0 1 18.5 19.5Z"), Layer::line("M5.3 11A3.7 3.7 0 1 1 11.5 7.5M8 2.2H8.1M2.3 8H2.4M3.9 3.9H4M12.3 3.9H12.4")]);
/// Cloud, upload.
pub const CLOUD_UPLOAD: Icon = Icon::layers("Cloud, upload", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Code.
pub const CODE: Icon = Icon::line("Code", "M8 7L3 12L8 17M16 7L21 12L16 17M13.7 4.5L10.3 19.5");
/// Code, off.
pub const CODE_OFF: Icon = Icon::layers("Code, off", &[Layer::line("M8 7L3 12L8 17M16 7L21 12L16 17M13.7 4.5L10.3 19.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Coffee.
pub const COFFEE: Icon = Icon::line("Coffee", "M4.7 9L16.3 9Q17 9 17 9.7L17 15.5Q17 19.5 13 19.5L8 19.5Q4 19.5 4 15.5L4 9.7Q4 9 4.7 9ZM17 10.5H18.5A2.7 2.7 0 0 1 18.5 16H17M8 3.5V5.5M12.5 3.5V5.5");
/// Coffee, off.
pub const COFFEE_OFF: Icon = Icon::layers("Coffee, off", &[Layer::line("M4.7 9L16.3 9Q17 9 17 9.7L17 15.5Q17 19.5 13 19.5L8 19.5Q4 19.5 4 15.5L4 9.7Q4 9 4.7 9ZM17 10.5H18.5A2.7 2.7 0 0 1 18.5 16H17M8 3.5V5.5M12.5 3.5V5.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Coffee, filled.
pub const COFFEE_SOLID: Icon = Icon::layers("Coffee, filled", &[Layer::solid("M4.7 9L16.3 9Q17 9 17 9.7L17 15.5Q17 19.5 13 19.5L8 19.5Q4 19.5 4 15.5L4 9.7Q4 9 4.7 9Z"), Layer::line("M4.7 9L16.3 9Q17 9 17 9.7L17 15.5Q17 19.5 13 19.5L8 19.5Q4 19.5 4 15.5L4 9.7Q4 9 4.7 9Z"), Layer::line("M17 10.5H18.5A2.7 2.7 0 0 1 18.5 16H17M8 3.5V5.5M12.5 3.5V5.5")]);
/// Coins.
pub const COINS: Icon = Icon::line("Coins", "M3.3 9A5.7 5.7 0 1 0 14.7 9A5.7 5.7 0 1 0 3.3 9ZM9 7V11M16.9 9.8A5.5 5.5 0 1 1 9.8 16.9");
/// Coins, filled.
pub const COINS_SOLID: Icon = Icon::layers("Coins, filled", &[Layer::solid("M3.3 9A5.7 5.7 0 1 0 14.7 9A5.7 5.7 0 1 0 3.3 9Z"), Layer::line("M3.3 9A5.7 5.7 0 1 0 14.7 9A5.7 5.7 0 1 0 3.3 9Z"), Layer::line("M9 7V11").width(1.8).cut(), Layer::line("M16.9 9.8A5.5 5.5 0 1 1 9.8 16.9")]);
/// Collapse.
pub const COLLAPSE: Icon = Icon::line("Collapse", "M20 10H14V4M14 10L20.5 3.5M4 14H10V20M10 14L3.5 20.5");
/// Columns.
pub const COLUMNS: Icon = Icon::line("Columns", "M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM12 4V20");
/// Columns, filled.
pub const COLUMNS_SOLID: Icon = Icon::layers("Columns, filled", &[Layer::solid("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M12 4V20").width(1.8).cut()]);
/// Command.
pub const COMMAND: Icon = Icon::line("Command", "M9 9V6.3A2.7 2.7 0 1 0 6.3 9H17.7A2.7 2.7 0 1 0 15 6.3V17.7A2.7 2.7 0 1 0 17.7 15H6.3A2.7 2.7 0 1 0 9 17.7Z");
/// Compass.
pub const COMPASS: Icon = Icon::line("Compass", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM15.8 8.2L13.5 13.5L8.2 15.8L10.5 10.5Z");
/// Compass, filled.
pub const COMPASS_SOLID: Icon = Icon::layers("Compass, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15.8 8.2L13.5 13.5L8.2 15.8L10.5 10.5Z").width(1.8).cut()]);
/// Copy.
pub const COPY: Icon = Icon::line("Copy", "M10.5 8.5H18Q20.5 8.5 20.5 11V18Q20.5 20.5 18 20.5H11Q8.5 20.5 8.5 18V11Q8.5 8.5 11 8.5M5.5 15.5Q3.5 15.5 3.5 13.5V6Q3.5 3.5 6 3.5H13.5Q15.5 3.5 15.5 5.5");
/// Copy, filled.
pub const COPY_SOLID: Icon = Icon::layers("Copy, filled", &[Layer::solid("M10.5 8.5H18Q20.5 8.5 20.5 11V18Q20.5 20.5 18 20.5H11Q8.5 20.5 8.5 18V11Q8.5 8.5 11 8.5"), Layer::line("M10.5 8.5H18Q20.5 8.5 20.5 11V18Q20.5 20.5 18 20.5H11Q8.5 20.5 8.5 18V11Q8.5 8.5 11 8.5"), Layer::line("M5.5 15.5Q3.5 15.5 3.5 13.5V6Q3.5 3.5 6 3.5H13.5Q15.5 3.5 15.5 5.5")]);
/// Card.
pub const CREDIT_CARD: Icon = Icon::line("Card", "M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9");
/// Card, problem.
pub const CREDIT_CARD_ALERT: Icon = Icon::layers("Card, problem", &[Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Card, done.
pub const CREDIT_CARD_CHECK: Icon = Icon::layers("Card, done", &[Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Card, later.
pub const CREDIT_CARD_CLOCK: Icon = Icon::layers("Card, later", &[Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Card, discard.
pub const CREDIT_CARD_CLOSE: Icon = Icon::layers("Card, discard", &[Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Card, download.
pub const CREDIT_CARD_DOWNLOAD: Icon = Icon::layers("Card, download", &[Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Card, remove.
pub const CREDIT_CARD_MINUS: Icon = Icon::layers("Card, remove", &[Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Card, add.
pub const CREDIT_CARD_PLUS: Icon = Icon::layers("Card, add", &[Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Card, search.
pub const CREDIT_CARD_SEARCH: Icon = Icon::layers("Card, search", &[Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Card, share.
pub const CREDIT_CARD_SHARE: Icon = Icon::layers("Card, share", &[Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Card, filled.
pub const CREDIT_CARD_SOLID: Icon = Icon::layers("Card, filled", &[Layer::solid("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5Z"), Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5Z"), Layer::line("M2.5 9.7H21.5M6 15H9").width(1.8).cut()]);
/// Card, upload.
pub const CREDIT_CARD_UPLOAD: Icon = Icon::layers("Card, upload", &[Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Crop.
pub const CROP: Icon = Icon::line("Crop", "M6.5 2.5V15.5Q6.5 17.5 8.5 17.5H21.5M2.5 6.5H15.5Q17.5 6.5 17.5 8.5V21.5");
/// Crown.
pub const CROWN: Icon = Icon::line("Crown", "M3.97 7.37L7.03 10.13Q8 11 8.64 9.87L11.36 5.13C11.78 4.39 12.22 4.39 12.64 5.13L15.36 9.87Q16 11 16.97 10.13L20.03 7.37C20.45 7 20.87 7.23 20.77 7.78L19.03 17.22Q18.8 18.5 17.5 18.5L6.5 18.5Q5.2 18.5 4.97 17.22L3.23 7.78C3.13 7.23 3.55 7 3.97 7.37Z");
/// Crown, filled.
pub const CROWN_SOLID: Icon = Icon::layers("Crown, filled", &[Layer::solid("M3.97 7.37L7.03 10.13Q8 11 8.64 9.87L11.36 5.13C11.78 4.39 12.22 4.39 12.64 5.13L15.36 9.87Q16 11 16.97 10.13L20.03 7.37C20.45 7 20.87 7.23 20.77 7.78L19.03 17.22Q18.8 18.5 17.5 18.5L6.5 18.5Q5.2 18.5 4.97 17.22L3.23 7.78C3.13 7.23 3.55 7 3.97 7.37Z"), Layer::line("M3.97 7.37L7.03 10.13Q8 11 8.64 9.87L11.36 5.13C11.78 4.39 12.22 4.39 12.64 5.13L15.36 9.87Q16 11 16.97 10.13L20.03 7.37C20.45 7 20.87 7.23 20.77 7.78L19.03 17.22Q18.8 18.5 17.5 18.5L6.5 18.5Q5.2 18.5 4.97 17.22L3.23 7.78C3.13 7.23 3.55 7 3.97 7.37Z")]);
/// Cube.
pub const CUBE: Icon = Icon::line("Cube", "M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6");
/// Cube, filled.
pub const CUBE_SOLID: Icon = Icon::layers("Cube, filled", &[Layer::solid("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57Z"), Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57Z"), Layer::line("M4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6").width(1.8).cut()]);
/// Pointer.
pub const CURSOR: Icon = Icon::line("Pointer", "M5.49 4.09L19.01 9.41C19.78 9.72 19.8 10.32 19.05 10.67L14.75 12.63Q13.3 13.3 12.63 14.75L10.67 19.05C10.34 19.77 9.73 19.74 9.47 18.99L4.53 5.01C4.24 4.18 4.67 3.77 5.49 4.09Z");
/// Pointer, filled.
pub const CURSOR_SOLID: Icon = Icon::layers("Pointer, filled", &[Layer::solid("M5.49 4.09L19.01 9.41C19.78 9.72 19.8 10.32 19.05 10.67L14.75 12.63Q13.3 13.3 12.63 14.75L10.67 19.05C10.34 19.77 9.73 19.74 9.47 18.99L4.53 5.01C4.24 4.18 4.67 3.77 5.49 4.09Z"), Layer::line("M5.49 4.09L19.01 9.41C19.78 9.72 19.8 10.32 19.05 10.67L14.75 12.63Q13.3 13.3 12.63 14.75L10.67 19.05C10.34 19.77 9.73 19.74 9.47 18.99L4.53 5.01C4.24 4.18 4.67 3.77 5.49 4.09Z")]);
/// Cut.
pub const CUT: Icon = Icon::line("Cut", "M3.5 6.5A3 3 0 1 0 9.5 6.5A3 3 0 1 0 3.5 6.5ZM3.5 17.5A3 3 0 1 0 9.5 17.5A3 3 0 1 0 3.5 17.5ZM8.9 8.4L20 17.5M8.9 15.6L20 6.5");
/// Dashboard.
pub const DASHBOARD: Icon = Icon::line("Dashboard", "M5.3 3.5H8.2Q10 3.5 10 5.3V10.2Q10 12 8.2 12H5.3Q3.5 12 3.5 10.2V5.3Q3.5 3.5 5.3 3.5ZM15.5 3.5H19Q20.5 3.5 20.5 5V7Q20.5 8.5 19 8.5H15.5Q14 8.5 14 7V5Q14 3.5 15.5 3.5ZM5 16H8.5Q10 16 10 17.5V19Q10 20.5 8.5 20.5H5Q3.5 20.5 3.5 19V17.5Q3.5 16 5 16ZM15.8 12H18.7Q20.5 12 20.5 13.8V18.7Q20.5 20.5 18.7 20.5H15.8Q14 20.5 14 18.7V13.8Q14 12 15.8 12Z");
/// Dashboard, filled.
pub const DASHBOARD_SOLID: Icon = Icon::layers("Dashboard, filled", &[Layer::solid("M5.3 3.5H8.2Q10 3.5 10 5.3V10.2Q10 12 8.2 12H5.3Q3.5 12 3.5 10.2V5.3Q3.5 3.5 5.3 3.5ZM15.5 3.5H19Q20.5 3.5 20.5 5V7Q20.5 8.5 19 8.5H15.5Q14 8.5 14 7V5Q14 3.5 15.5 3.5ZM5 16H8.5Q10 16 10 17.5V19Q10 20.5 8.5 20.5H5Q3.5 20.5 3.5 19V17.5Q3.5 16 5 16ZM15.8 12H18.7Q20.5 12 20.5 13.8V18.7Q20.5 20.5 18.7 20.5H15.8Q14 20.5 14 18.7V13.8Q14 12 15.8 12Z"), Layer::line("M5.3 3.5H8.2Q10 3.5 10 5.3V10.2Q10 12 8.2 12H5.3Q3.5 12 3.5 10.2V5.3Q3.5 3.5 5.3 3.5ZM15.5 3.5H19Q20.5 3.5 20.5 5V7Q20.5 8.5 19 8.5H15.5Q14 8.5 14 7V5Q14 3.5 15.5 3.5ZM5 16H8.5Q10 16 10 17.5V19Q10 20.5 8.5 20.5H5Q3.5 20.5 3.5 19V17.5Q3.5 16 5 16ZM15.8 12H18.7Q20.5 12 20.5 13.8V18.7Q20.5 20.5 18.7 20.5H15.8Q14 20.5 14 18.7V13.8Q14 12 15.8 12Z")]);
/// Database.
pub const DATABASE: Icon = Icon::line("Database", "M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12");
/// Database, problem.
pub const DATABASE_ALERT: Icon = Icon::layers("Database, problem", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Database, done.
pub const DATABASE_CHECK: Icon = Icon::layers("Database, done", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Database, later.
pub const DATABASE_CLOCK: Icon = Icon::layers("Database, later", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Database, discard.
pub const DATABASE_CLOSE: Icon = Icon::layers("Database, discard", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Database, download.
pub const DATABASE_DOWNLOAD: Icon = Icon::layers("Database, download", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Database, remove.
pub const DATABASE_MINUS: Icon = Icon::layers("Database, remove", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Database, off.
pub const DATABASE_OFF: Icon = Icon::layers("Database, off", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Database, add.
pub const DATABASE_PLUS: Icon = Icon::layers("Database, add", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Database, search.
pub const DATABASE_SEARCH: Icon = Icon::layers("Database, search", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Database, share.
pub const DATABASE_SHARE: Icon = Icon::layers("Database, share", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Database, filled.
pub const DATABASE_SOLID: Icon = Icon::layers("Database, filled", &[Layer::solid("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18Z"), Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18Z"), Layer::line("M4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12").width(1.8).cut()]);
/// Database, upload.
pub const DATABASE_UPLOAD: Icon = Icon::layers("Database, upload", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Diamond.
pub const DIAMOND: Icon = Icon::line("Diamond", "M13.56 4.06L19.94 10.44Q21.5 12 19.94 13.56L13.56 19.94Q12 21.5 10.44 19.94L4.06 13.56Q2.5 12 4.06 10.44L10.44 4.06Q12 2.5 13.56 4.06Z");
/// Diamond, filled.
pub const DIAMOND_SOLID: Icon = Icon::layers("Diamond, filled", &[Layer::solid("M13.56 4.06L19.94 10.44Q21.5 12 19.94 13.56L13.56 19.94Q12 21.5 10.44 19.94L4.06 13.56Q2.5 12 4.06 10.44L10.44 4.06Q12 2.5 13.56 4.06Z"), Layer::line("M13.56 4.06L19.94 10.44Q21.5 12 19.94 13.56L13.56 19.94Q12 21.5 10.44 19.94L4.06 13.56Q2.5 12 4.06 10.44L10.44 4.06Q12 2.5 13.56 4.06Z")]);
/// Games.
pub const DICE: Icon = Icon::line("Games", "M7 4H17Q20 4 20 7V17Q20 20 17 20H7Q4 20 4 17V7Q4 4 7 4ZM8.5 8.5H8.6M15.5 8.5H15.6M12 12H12.1M8.5 15.5H8.6M15.5 15.5H15.6");
/// Games, filled.
pub const DICE_SOLID: Icon = Icon::layers("Games, filled", &[Layer::solid("M7 4H17Q20 4 20 7V17Q20 20 17 20H7Q4 20 4 17V7Q4 4 7 4Z"), Layer::line("M7 4H17Q20 4 20 7V17Q20 20 17 20H7Q4 20 4 17V7Q4 4 7 4Z"), Layer::line("M8.5 8.5H8.6M15.5 8.5H15.6M12 12H12.1M8.5 15.5H8.6M15.5 15.5H15.6").width(1.8).cut()]);
/// Disc.
pub const DISC: Icon = Icon::line("Disc", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM9.5 12A2.5 2.5 0 1 0 14.5 12A2.5 2.5 0 1 0 9.5 12Z");
/// Disc, filled.
pub const DISC_SOLID: Icon = Icon::layers("Disc, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M9.5 12A2.5 2.5 0 1 0 14.5 12A2.5 2.5 0 1 0 9.5 12Z").width(1.8).cut()]);
/// Discount.
pub const DISCOUNT: Icon = Icon::line("Discount", "M10.2 3L13.8 3Q15.8 3 17.21 4.41L19.59 6.79Q21 8.2 21 10.2L21 13.8Q21 15.8 19.59 17.21L17.21 19.59Q15.8 21 13.8 21L10.2 21Q8.2 21 6.79 19.59L4.41 17.21Q3 15.8 3 13.8L3 10.2Q3 8.2 4.41 6.79L6.79 4.41Q8.2 3 10.2 3ZM15 9L9 15M9 9H9.1M15 15H15.1");
/// Discount, filled.
pub const DISCOUNT_SOLID: Icon = Icon::layers("Discount, filled", &[Layer::solid("M10.2 3L13.8 3Q15.8 3 17.21 4.41L19.59 6.79Q21 8.2 21 10.2L21 13.8Q21 15.8 19.59 17.21L17.21 19.59Q15.8 21 13.8 21L10.2 21Q8.2 21 6.79 19.59L4.41 17.21Q3 15.8 3 13.8L3 10.2Q3 8.2 4.41 6.79L6.79 4.41Q8.2 3 10.2 3Z"), Layer::line("M10.2 3L13.8 3Q15.8 3 17.21 4.41L19.59 6.79Q21 8.2 21 10.2L21 13.8Q21 15.8 19.59 17.21L17.21 19.59Q15.8 21 13.8 21L10.2 21Q8.2 21 6.79 19.59L4.41 17.21Q3 15.8 3 13.8L3 10.2Q3 8.2 4.41 6.79L6.79 4.41Q8.2 3 10.2 3Z"), Layer::line("M15 9L9 15M9 9H9.1M15 15H15.1").width(1.8).cut()]);
/// Display.
pub const DISPLAY: Icon = Icon::line("Display", "M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16");
/// Display, problem.
pub const DISPLAY_ALERT: Icon = Icon::layers("Display, problem", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Display, done.
pub const DISPLAY_CHECK: Icon = Icon::layers("Display, done", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Display, later.
pub const DISPLAY_CLOCK: Icon = Icon::layers("Display, later", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Display, discard.
pub const DISPLAY_CLOSE: Icon = Icon::layers("Display, discard", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Display, download.
pub const DISPLAY_DOWNLOAD: Icon = Icon::layers("Display, download", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Display, remove.
pub const DISPLAY_MINUS: Icon = Icon::layers("Display, remove", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Display, off.
pub const DISPLAY_OFF: Icon = Icon::layers("Display, off", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Display, add.
pub const DISPLAY_PLUS: Icon = Icon::layers("Display, add", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Display, search.
pub const DISPLAY_SEARCH: Icon = Icon::layers("Display, search", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Display, share.
pub const DISPLAY_SHARE: Icon = Icon::layers("Display, share", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Display, filled.
pub const DISPLAY_SOLID: Icon = Icon::layers("Display, filled", &[Layer::solid("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4Z"), Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4Z"), Layer::line("M12 16.5V20.5M8 20.5H16")]);
/// Display, upload.
pub const DISPLAY_UPLOAD: Icon = Icon::layers("Display, upload", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Divide.
pub const DIVIDE: Icon = Icon::line("Divide", "M5 12H19M12 6.5H12.1M12 17.5H12.1");
/// DNA.
pub const DNA: Icon = Icon::line("DNA", "M7 3Q7 8 12 12T17 21M17 3Q17 8 12 12T7 21M8.5 6.3H15.5M8.5 17.7H15.5");
/// Document.
pub const DOCUMENT: Icon = Icon::line("Document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5");
/// Document, problem.
pub const DOCUMENT_ALERT: Icon = Icon::layers("Document, problem", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Report.
pub const DOCUMENT_CHART: Icon = Icon::line("Report", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M9 17V14.5M12 17V11M15 17V13");
/// Report, filled.
pub const DOCUMENT_CHART_SOLID: Icon = Icon::layers("Report, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M9 17V14.5M12 17V11M15 17V13").width(1.8).cut()]);
/// Document, done.
pub const DOCUMENT_CHECK: Icon = Icon::layers("Document, done", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Document, later.
pub const DOCUMENT_CLOCK: Icon = Icon::layers("Document, later", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Document, discard.
pub const DOCUMENT_CLOSE: Icon = Icon::layers("Document, discard", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Code document.
pub const DOCUMENT_CODE: Icon = Icon::line("Code document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M10 11.5L7.8 14L10 16.5M14 11.5L16.2 14L14 16.5");
/// Code document, filled.
pub const DOCUMENT_CODE_SOLID: Icon = Icon::layers("Code document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M10 11.5L7.8 14L10 16.5M14 11.5L16.2 14L14 16.5").width(1.8).cut()]);
/// Document, download.
pub const DOCUMENT_DOWNLOAD: Icon = Icon::layers("Document, download", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Document, favorite.
pub const DOCUMENT_HEART: Icon = Icon::layers("Document, favorite", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Locked document.
pub const DOCUMENT_LOCK: Icon = Icon::line("Locked document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M9.7 13H14.3Q15.3 13 15.3 14V16.7Q15.3 17.7 14.3 17.7H9.7Q8.7 17.7 8.7 16.7V14Q8.7 13 9.7 13ZM10.2 13V11.8A1.8 1.8 0 0 1 13.8 11.8V13");
/// Locked document, filled.
pub const DOCUMENT_LOCK_SOLID: Icon = Icon::layers("Locked document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M9.7 13H14.3Q15.3 13 15.3 14V16.7Q15.3 17.7 14.3 17.7H9.7Q8.7 17.7 8.7 16.7V14Q8.7 13 9.7 13ZM10.2 13V11.8A1.8 1.8 0 0 1 13.8 11.8V13").width(1.8).cut()]);
/// Document, remove.
pub const DOCUMENT_MINUS: Icon = Icon::layers("Document, remove", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Music document.
pub const DOCUMENT_MUSIC: Icon = Icon::line("Music document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M8.3 16A1.3 1.3 0 1 0 10.9 16A1.3 1.3 0 1 0 8.3 16ZM10.9 16V11.5L14.5 10.7");
/// Music document, filled.
pub const DOCUMENT_MUSIC_SOLID: Icon = Icon::layers("Music document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M8.3 16A1.3 1.3 0 1 0 10.9 16A1.3 1.3 0 1 0 8.3 16ZM10.9 16V11.5L14.5 10.7").width(1.8).cut()]);
/// Document, off.
pub const DOCUMENT_OFF: Icon = Icon::layers("Document, off", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Document, add.
pub const DOCUMENT_PLUS: Icon = Icon::layers("Document, add", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Document, search.
pub const DOCUMENT_SEARCH: Icon = Icon::layers("Document, search", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Document, share.
pub const DOCUMENT_SHARE: Icon = Icon::layers("Document, share", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Document, filled.
pub const DOCUMENT_SOLID: Icon = Icon::layers("Document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3Z"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3Z"), Layer::line("M13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5").width(1.8).cut()]);
/// Document, with a star.
pub const DOCUMENT_STAR: Icon = Icon::layers("Document, with a star", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Text document.
pub const DOCUMENT_TEXT: Icon = Icon::line("Text document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M8.5 12.5H15.5M8.5 16.5H13");
/// Text document, filled.
pub const DOCUMENT_TEXT_SOLID: Icon = Icon::layers("Text document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M8.5 12.5H15.5M8.5 16.5H13").width(1.8).cut()]);
/// Document, upload.
pub const DOCUMENT_UPLOAD: Icon = Icon::layers("Document, upload", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Packed document.
pub const DOCUMENT_ZIP: Icon = Icon::line("Packed document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M9.5 6.5H9.6M11.5 9H11.6M9.5 11.5H9.6M9.1 15.8A1.4 1.4 0 1 0 11.9 15.8A1.4 1.4 0 1 0 9.1 15.8Z");
/// Packed document, filled.
pub const DOCUMENT_ZIP_SOLID: Icon = Icon::layers("Packed document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M9.5 6.5H9.6M11.5 9H11.6M9.5 11.5H9.6M9.1 15.8A1.4 1.4 0 1 0 11.9 15.8A1.4 1.4 0 1 0 9.1 15.8Z").width(1.8).cut()]);
/// Documents.
pub const DOCUMENTS: Icon = Icon::line("Documents", "M9 3L13.8 3Q14.5 3 14.99 3.49L19.01 7.51Q19.5 8 19.5 8.7L19.5 15.5Q19.5 17 18 17L9 17Q7.5 17 7.5 15.5L7.5 4.5Q7.5 3 9 3ZM4.5 7.5V18.5Q4.5 20.5 6.5 20.5H15.5M14 3.2V8.3H19.3");
/// Documents, filled.
pub const DOCUMENTS_SOLID: Icon = Icon::layers("Documents, filled", &[Layer::solid("M9 3L13.8 3Q14.5 3 14.99 3.49L19.01 7.51Q19.5 8 19.5 8.7L19.5 15.5Q19.5 17 18 17L9 17Q7.5 17 7.5 15.5L7.5 4.5Q7.5 3 9 3Z"), Layer::line("M9 3L13.8 3Q14.5 3 14.99 3.49L19.01 7.51Q19.5 8 19.5 8.7L19.5 15.5Q19.5 17 18 17L9 17Q7.5 17 7.5 15.5L7.5 4.5Q7.5 3 9 3Z"), Layer::line("M14 3.2V8.3H19.3").width(1.8).cut(), Layer::line("M4.5 7.5V18.5Q4.5 20.5 6.5 20.5H15.5")]);
/// Dollar.
pub const DOLLAR: Icon = Icon::line("Dollar", "M12 2.8V21.2M16.5 8Q15.5 5 12 5Q7.5 5 7.5 8.3Q7.5 11.3 12 12Q16.8 12.7 16.8 15.8Q16.8 19 12 19Q8 19 7 16");
/// Ring chart.
pub const DONUT_CHART: Icon = Icon::line("Ring chart", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8.5 12A3.5 3.5 0 1 0 15.5 12A3.5 3.5 0 1 0 8.5 12ZM12 3V8.5M15.2 13.5L20.3 15.7");
/// Door.
pub const DOOR: Icon = Icon::line("Door", "M6.5 20.5V5.5Q6.5 3.5 8.5 3.5H15.5Q17.5 3.5 17.5 5.5V20.5ZM14 12.5H14.1M3.5 20.5H20.5");
/// Door, filled.
pub const DOOR_SOLID: Icon = Icon::layers("Door, filled", &[Layer::solid("M6.5 20.5V5.5Q6.5 3.5 8.5 3.5H15.5Q17.5 3.5 17.5 5.5V20.5Z"), Layer::line("M6.5 20.5V5.5Q6.5 3.5 8.5 3.5H15.5Q17.5 3.5 17.5 5.5V20.5Z"), Layer::line("M14 12.5H14.1").width(1.8).cut(), Layer::line("M3.5 20.5H20.5")]);
/// Download.
pub const DOWNLOAD: Icon = Icon::line("Download", "M12 3.5V15M7.5 10.8L12 15.2L16.5 10.8M4.5 20H19.5");
/// Drag.
pub const DRAG: Icon = Icon::line("Drag", "M9 6H9.1M9 12H9.1M9 18H9.1M15 6H15.1M15 12H15.1M15 18H15.1");
/// Drive.
pub const DRIVE: Icon = Icon::line("Drive", "M3 13.5L6 5.8Q6.5 4.5 7.9 4.5H16.1Q17.5 4.5 18 5.8L21 13.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5ZM3 13.5H21M7 16.5H7.1M11 16.5H17");
/// Drive, filled.
pub const DRIVE_SOLID: Icon = Icon::layers("Drive, filled", &[Layer::solid("M3 13.5L6 5.8Q6.5 4.5 7.9 4.5H16.1Q17.5 4.5 18 5.8L21 13.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5Z"), Layer::line("M3 13.5L6 5.8Q6.5 4.5 7.9 4.5H16.1Q17.5 4.5 18 5.8L21 13.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5Z"), Layer::line("M3 13.5H21M7 16.5H7.1M11 16.5H17").width(1.8).cut()]);
/// Drop.
pub const DROP: Icon = Icon::solid("Drop", "M10.38 3.63C8.09 6.65 5 11.32 5 14.7C5 18.57 8.13 21.7 12 21.7C15.87 21.7 19 18.57 19 14.7C19 11.32 15.91 6.65 13.62 3.63Q12 1.6 10.38 3.63Z");
/// Drop, outline.
pub const DROP_LINE: Icon = Icon::line("Drop, outline", "M10.54 4.47C8.48 7.19 5.7 11.39 5.7 14.43C5.7 17.91 8.52 20.73 12 20.73C15.48 20.73 18.3 17.91 18.3 14.43C18.3 11.39 15.52 7.19 13.46 4.47Q12 2.64 10.54 4.47Z");
/// Drop, off.
pub const DROP_OFF: Icon = Icon::layers("Drop, off", &[Layer::solid("M10.38 3.63C8.09 6.65 5 11.32 5 14.7C5 18.57 8.13 21.7 12 21.7C15.87 21.7 19 18.57 19 14.7C19 11.32 15.91 6.65 13.62 3.63Q12 1.6 10.38 3.63Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Fitness.
pub const DUMBBELL: Icon = Icon::line("Fitness", "M6.3 6H7.2Q8.5 6 8.5 7.3V16.7Q8.5 18 7.2 18H6.3Q5 18 5 16.7V7.3Q5 6 6.3 6ZM16.8 6H17.7Q19 6 19 7.3V16.7Q19 18 17.7 18H16.8Q15.5 18 15.5 16.7V7.3Q15.5 6 16.8 6ZM8.5 12H15.5M2.3 10V14M21.7 10V14");
/// Fitness, filled.
pub const DUMBBELL_SOLID: Icon = Icon::layers("Fitness, filled", &[Layer::solid("M6.3 6H7.2Q8.5 6 8.5 7.3V16.7Q8.5 18 7.2 18H6.3Q5 18 5 16.7V7.3Q5 6 6.3 6ZM16.8 6H17.7Q19 6 19 7.3V16.7Q19 18 17.7 18H16.8Q15.5 18 15.5 16.7V7.3Q15.5 6 16.8 6Z"), Layer::line("M6.3 6H7.2Q8.5 6 8.5 7.3V16.7Q8.5 18 7.2 18H6.3Q5 18 5 16.7V7.3Q5 6 6.3 6ZM16.8 6H17.7Q19 6 19 7.3V16.7Q19 18 17.7 18H16.8Q15.5 18 15.5 16.7V7.3Q15.5 6 16.8 6Z"), Layer::line("M8.5 12H15.5M2.3 10V14M21.7 10V14")]);
/// Eject.
pub const EJECT: Icon = Icon::solid("Eject", "M13.85 4.86L19.95 12.64C21.02 14 20.53 15 18.8 15L5.2 15C3.47 15 2.98 14 4.05 12.64L10.15 4.86Q12 2.5 13.85 4.86ZM5.3 17.5H18.7Q20.2 17.5 20.2 19V19Q20.2 20.5 18.7 20.5H5.3Q3.8 20.5 3.8 19V19Q3.8 17.5 5.3 17.5Z");
/// Enter.
pub const ENTER: Icon = Icon::line("Enter", "M20 5V11Q20 14 17 14H4.5M9 9.5L4.5 14L9 18.5");
/// Equal.
pub const EQUAL: Icon = Icon::line("Equal", "M5 9H19M5 15H19");
/// Eraser.
pub const ERASER: Icon = Icon::line("Eraser", "M9.3 19.5L4 14.2Q3 13.2 4 12.2L12.2 4Q13.2 3 14.2 4L19.8 9.6Q20.8 10.6 19.8 11.6L12 19.5ZM8.2 8.2L15.8 15.8M9 19.5H20.5");
/// Eraser, off.
pub const ERASER_OFF: Icon = Icon::layers("Eraser, off", &[Layer::line("M9.3 19.5L4 14.2Q3 13.2 4 12.2L12.2 4Q13.2 3 14.2 4L19.8 9.6Q20.8 10.6 19.8 11.6L12 19.5ZM8.2 8.2L15.8 15.8M9 19.5H20.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Eraser, filled.
pub const ERASER_SOLID: Icon = Icon::layers("Eraser, filled", &[Layer::solid("M9.3 19.5L4 14.2Q3 13.2 4 12.2L12.2 4Q13.2 3 14.2 4L19.8 9.6Q20.8 10.6 19.8 11.6L12 19.5Z"), Layer::line("M9.3 19.5L4 14.2Q3 13.2 4 12.2L12.2 4Q13.2 3 14.2 4L19.8 9.6Q20.8 10.6 19.8 11.6L12 19.5Z"), Layer::line("M8.2 8.2L15.8 15.8").width(1.8).cut(), Layer::line("M9 19.5H20.5")]);
/// Euro.
pub const EURO: Icon = Icon::line("Euro", "M18 6.5A7.5 7.5 0 1 0 18 17.5M3.5 10.3H13.5M3.5 13.7H13.5");
/// Expand.
pub const EXPAND: Icon = Icon::line("Expand", "M14 4H20V10M20 4L14 10M10 20H4V14M4 20L10 14");
/// Extension.
pub const EXTENSION: Icon = Icon::line("Extension", "M4 7.5Q4 6.5 5 6.5H8.7V5A2.3 2.3 0 0 1 13.3 5V6.5H17Q18 6.5 18 7.5V11.2H19.3A2.3 2.3 0 0 1 19.3 15.8H18V19.5Q18 20.5 17 20.5H5Q4 20.5 4 19.5V15.8H5.2A2.3 2.3 0 0 0 5.2 11.2H4Z");
/// Extension, filled.
pub const EXTENSION_SOLID: Icon = Icon::layers("Extension, filled", &[Layer::solid("M4 7.5Q4 6.5 5 6.5H8.7V5A2.3 2.3 0 0 1 13.3 5V6.5H17Q18 6.5 18 7.5V11.2H19.3A2.3 2.3 0 0 1 19.3 15.8H18V19.5Q18 20.5 17 20.5H5Q4 20.5 4 19.5V15.8H5.2A2.3 2.3 0 0 0 5.2 11.2H4Z"), Layer::line("M4 7.5Q4 6.5 5 6.5H8.7V5A2.3 2.3 0 0 1 13.3 5V6.5H17Q18 6.5 18 7.5V11.2H19.3A2.3 2.3 0 0 1 19.3 15.8H18V19.5Q18 20.5 17 20.5H5Q4 20.5 4 19.5V15.8H5.2A2.3 2.3 0 0 0 5.2 11.2H4Z")]);
/// Visible.
pub const EYE: Icon = Icon::line("Visible", "M3.5 10.51Q7.17 5.5 12 5.5Q16.83 5.5 20.5 10.51Q21.5 12 20.5 13.49Q16.83 18.5 12 18.5Q7.17 18.5 3.5 13.49Q2.5 12 3.5 10.51ZM9.2 12C9.2 13.55 10.45 14.8 12 14.8C13.55 14.8 14.8 13.55 14.8 12C14.8 10.45 13.55 9.2 12 9.2C10.45 9.2 9.2 10.45 9.2 12Z");
/// Hidden.
pub const EYE_OFF: Icon = Icon::line("Hidden", "M4 4L20 20M9.8 5.8Q10.9 5.5 12 5.5Q17.5 5.5 21.5 12Q20.3 13.9 18.8 15.3M6 7.6Q4 9.3 2.5 12Q6.5 18.5 12 18.5Q14 18.5 15.7 17.6M10 10A2.8 2.8 0 0 0 14 14");
/// Visible, filled.
pub const EYE_SOLID: Icon = Icon::layers("Visible, filled", &[Layer::solid("M3.5 10.51Q7.17 5.5 12 5.5Q16.83 5.5 20.5 10.51Q21.5 12 20.5 13.49Q16.83 18.5 12 18.5Q7.17 18.5 3.5 13.49Q2.5 12 3.5 10.51Z"), Layer::line("M3.5 10.51Q7.17 5.5 12 5.5Q16.83 5.5 20.5 10.51Q21.5 12 20.5 13.49Q16.83 18.5 12 18.5Q7.17 18.5 3.5 13.49Q2.5 12 3.5 10.51Z"), Layer::line("M9.2 12C9.2 13.55 10.45 14.8 12 14.8C13.55 14.8 14.8 13.55 14.8 12C14.8 10.45 13.55 9.2 12 9.2C10.45 9.2 9.2 10.45 9.2 12Z").width(1.8).cut()]);
/// Scan a face.
pub const FACE_SCAN: Icon = Icon::line("Scan a face", "M4 8V6Q4 4 6 4H8M16 4H18Q20 4 20 6V8M20 16V18Q20 20 18 20H16M8 20H6Q4 20 4 18V16M9 9V10.5M15 9V10.5M9 15Q12 17 15 15");
/// Factory.
pub const FACTORY: Icon = Icon::line("Factory", "M3 19.1L3 9.9C3 9.31 3.27 9.16 3.78 9.45L8.22 12.05C8.73 12.34 9 12.19 9 11.6L9 9.9C9 9.31 9.27 9.16 9.78 9.45L14.22 12.05C14.73 12.34 15 12.19 15 11.6L15 5.4Q15 4.5 15.9 4.5L19.6 4.5Q20.5 4.5 20.5 5.4L20.5 19.1Q20.5 20 19.6 20L3.9 20Q3 20 3 19.1ZM8 16.3H8.1M12 16.3H12.1M16 16.3H16.1");
/// Factory, filled.
pub const FACTORY_SOLID: Icon = Icon::layers("Factory, filled", &[Layer::solid("M3 19.1L3 9.9C3 9.31 3.27 9.16 3.78 9.45L8.22 12.05C8.73 12.34 9 12.19 9 11.6L9 9.9C9 9.31 9.27 9.16 9.78 9.45L14.22 12.05C14.73 12.34 15 12.19 15 11.6L15 5.4Q15 4.5 15.9 4.5L19.6 4.5Q20.5 4.5 20.5 5.4L20.5 19.1Q20.5 20 19.6 20L3.9 20Q3 20 3 19.1Z"), Layer::line("M3 19.1L3 9.9C3 9.31 3.27 9.16 3.78 9.45L8.22 12.05C8.73 12.34 9 12.19 9 11.6L9 9.9C9 9.31 9.27 9.16 9.78 9.45L14.22 12.05C14.73 12.34 15 12.19 15 11.6L15 5.4Q15 4.5 15.9 4.5L19.6 4.5Q20.5 4.5 20.5 5.4L20.5 19.1Q20.5 20 19.6 20L3.9 20Q3 20 3 19.1Z"), Layer::line("M8 16.3H8.1M12 16.3H12.1M16 16.3H16.1").width(1.8).cut()]);
/// Feather.
pub const FEATHER: Icon = Icon::line("Feather", "M19.01 3.9Q11.75 3.35 8 8.5Q5.71 11.7 5.94 17Q6 18 7 18.05Q13.29 18.17 17 14Q20.2 10.34 20.06 5Q20 4 19.01 3.9ZM4 20.3L14.5 9.5");
/// Feather, filled.
pub const FEATHER_SOLID: Icon = Icon::layers("Feather, filled", &[Layer::solid("M19.01 3.9Q11.75 3.35 8 8.5Q5.71 11.7 5.94 17Q6 18 7 18.05Q13.29 18.17 17 14Q20.2 10.34 20.06 5Q20 4 19.01 3.9Z"), Layer::line("M19.01 3.9Q11.75 3.35 8 8.5Q5.71 11.7 5.94 17Q6 18 7 18.05Q13.29 18.17 17 14Q20.2 10.34 20.06 5Q20 4 19.01 3.9Z"), Layer::line("M4 20.3L14.5 9.5").width(4.6).cut(), Layer::line("M4 20.3L14.5 9.5")]);
/// Film.
pub const FILM: Icon = Icon::line("Film", "M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM7.5 4V20M16.5 4V20M3 9.3H7.5M3 14.7H7.5M16.5 9.3H21M16.5 14.7H21");
/// Film, filled.
pub const FILM_SOLID: Icon = Icon::layers("Film, filled", &[Layer::solid("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M7.5 4V20M16.5 4V20M3 9.3H7.5M3 14.7H7.5M16.5 9.3H21M16.5 14.7H21").width(1.8).cut()]);
/// Filter.
pub const FILTER: Icon = Icon::line("Filter", "M5.1 4.5L18.9 4.5C19.81 4.5 20.06 5.04 19.49 5.74L15.01 11.26Q14 12.5 14 14.1L14 15.9Q14 17.5 12.72 18.46L11.28 19.54C10.52 20.11 10 19.84 10 18.9L10 14.1Q10 12.5 8.99 11.26L4.51 5.74C3.94 5.04 4.19 4.5 5.1 4.5Z");
/// Filter, off.
pub const FILTER_OFF: Icon = Icon::layers("Filter, off", &[Layer::line("M5.1 4.5L18.9 4.5C19.81 4.5 20.06 5.04 19.49 5.74L15.01 11.26Q14 12.5 14 14.1L14 15.9Q14 17.5 12.72 18.46L11.28 19.54C10.52 20.11 10 19.84 10 18.9L10 14.1Q10 12.5 8.99 11.26L4.51 5.74C3.94 5.04 4.19 4.5 5.1 4.5Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Filter, filled.
pub const FILTER_SOLID: Icon = Icon::layers("Filter, filled", &[Layer::solid("M5.1 4.5L18.9 4.5C19.81 4.5 20.06 5.04 19.49 5.74L15.01 11.26Q14 12.5 14 14.1L14 15.9Q14 17.5 12.72 18.46L11.28 19.54C10.52 20.11 10 19.84 10 18.9L10 14.1Q10 12.5 8.99 11.26L4.51 5.74C3.94 5.04 4.19 4.5 5.1 4.5Z"), Layer::line("M5.1 4.5L18.9 4.5C19.81 4.5 20.06 5.04 19.49 5.74L15.01 11.26Q14 12.5 14 14.1L14 15.9Q14 17.5 12.72 18.46L11.28 19.54C10.52 20.11 10 19.84 10 18.9L10 14.1Q10 12.5 8.99 11.26L4.51 5.74C3.94 5.04 4.19 4.5 5.1 4.5Z")]);
/// Fingerprint.
pub const FINGERPRINT: Icon = Icon::line("Fingerprint", "M6 18.5Q7.7 15 7.7 11.7A4.3 4.3 0 0 1 16.3 11.7Q16.3 15 15.3 18.5M12 11.7Q12 16.5 10.2 20.5M4 14.8V11.5A8 8 0 0 1 18 6.3M20 10.5Q20.3 14 19.4 17");
/// Fingerprint, off.
pub const FINGERPRINT_OFF: Icon = Icon::layers("Fingerprint, off", &[Layer::line("M6 18.5Q7.7 15 7.7 11.7A4.3 4.3 0 0 1 16.3 11.7Q16.3 15 15.3 18.5M12 11.7Q12 16.5 10.2 20.5M4 14.8V11.5A8 8 0 0 1 18 6.3M20 10.5Q20.3 14 19.4 17"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// First aid.
pub const FIRST_AID: Icon = Icon::line("First aid", "M5 7H19Q21 7 21 9V18Q21 20 19 20H5Q3 20 3 18V9Q3 7 5 7ZM8.5 7V5Q8.5 3.5 10 3.5H14Q15.5 3.5 15.5 5V7M12 10.5V16.5M9 13.5H15");
/// First aid, filled.
pub const FIRST_AID_SOLID: Icon = Icon::layers("First aid, filled", &[Layer::solid("M5 7H19Q21 7 21 9V18Q21 20 19 20H5Q3 20 3 18V9Q3 7 5 7Z"), Layer::line("M5 7H19Q21 7 21 9V18Q21 20 19 20H5Q3 20 3 18V9Q3 7 5 7Z"), Layer::line("M12 10.5V16.5M9 13.5H15").width(1.8).cut(), Layer::line("M8.5 7V5Q8.5 3.5 10 3.5H14Q15.5 3.5 15.5 5V7")]);
/// Fish.
pub const FISH: Icon = Icon::line("Fish", "M3.67 11.26Q9.5 5.24 15.33 11.26Q16 12 16.74 11.33L20.06 8.37C20.46 8.01 20.8 8.16 20.8 8.7L20.8 15.3C20.8 15.84 20.46 15.99 20.06 15.63L16.74 12.67Q16 12 15.33 12.74Q9.5 18.76 3.67 12.74Q3 12 3.67 11.26ZM8 11.3H8.1");
/// Fish, filled.
pub const FISH_SOLID: Icon = Icon::layers("Fish, filled", &[Layer::solid("M3.67 11.26Q9.5 5.24 15.33 11.26Q16 12 16.74 11.33L20.06 8.37C20.46 8.01 20.8 8.16 20.8 8.7L20.8 15.3C20.8 15.84 20.46 15.99 20.06 15.63L16.74 12.67Q16 12 15.33 12.74Q9.5 18.76 3.67 12.74Q3 12 3.67 11.26Z"), Layer::line("M3.67 11.26Q9.5 5.24 15.33 11.26Q16 12 16.74 11.33L20.06 8.37C20.46 8.01 20.8 8.16 20.8 8.7L20.8 15.3C20.8 15.84 20.46 15.99 20.06 15.63L16.74 12.67Q16 12 15.33 12.74Q9.5 18.76 3.67 12.74Q3 12 3.67 11.26Z"), Layer::line("M8 11.3H8.1").width(1.8).cut()]);
/// Flag.
pub const FLAG: Icon = Icon::line("Flag", "M5.5 21V4M5.5 4.5Q9 2.5 12 4.5T19 4.5V13.5Q15.5 15.5 12 13.5T5.5 13.5");
/// Flag, off.
pub const FLAG_OFF: Icon = Icon::layers("Flag, off", &[Layer::line("M5.5 21V4M5.5 4.5Q9 2.5 12 4.5T19 4.5V13.5Q15.5 15.5 12 13.5T5.5 13.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Flag, filled.
pub const FLAG_SOLID: Icon = Icon::layers("Flag, filled", &[Layer::solid("M5.5 4.5Q9 2.5 12 4.5T19 4.5V13.5Q15.5 15.5 12 13.5T5.5 13.5"), Layer::line("M5.5 4.5Q9 2.5 12 4.5T19 4.5V13.5Q15.5 15.5 12 13.5T5.5 13.5"), Layer::line("M5.5 21V4")]);
/// Popular.
pub const FLAME: Icon = Icon::line("Popular", "M12.18 3.48C13.36 7.36 19 9.88 19 15C19 18.87 15.87 22 12 22C8.13 22 5 18.87 5 15Q5 11.95 6.89 9.66C7.31 9.21 7.6 9.27 7.8 9.85Q8.21 10.7 8.97 11.15C9.55 11.39 9.78 11.22 9.74 10.6C9.61 7.82 10.06 5.37 11.46 3.32C11.75 2.93 12.08 3 12.18 3.48Z");
/// Popular, off.
pub const FLAME_OFF: Icon = Icon::layers("Popular, off", &[Layer::line("M12.18 3.48C13.36 7.36 19 9.88 19 15C19 18.87 15.87 22 12 22C8.13 22 5 18.87 5 15Q5 11.95 6.89 9.66C7.31 9.21 7.6 9.27 7.8 9.85Q8.21 10.7 8.97 11.15C9.55 11.39 9.78 11.22 9.74 10.6C9.61 7.82 10.06 5.37 11.46 3.32C11.75 2.93 12.08 3 12.18 3.48Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Popular, filled.
pub const FLAME_SOLID: Icon = Icon::layers("Popular, filled", &[Layer::solid("M12.18 3.48C13.36 7.36 19 9.88 19 15C19 18.87 15.87 22 12 22C8.13 22 5 18.87 5 15Q5 11.95 6.89 9.66C7.31 9.21 7.6 9.27 7.8 9.85Q8.21 10.7 8.97 11.15C9.55 11.39 9.78 11.22 9.74 10.6C9.61 7.82 10.06 5.37 11.46 3.32C11.75 2.93 12.08 3 12.18 3.48Z"), Layer::line("M12.18 3.48C13.36 7.36 19 9.88 19 15C19 18.87 15.87 22 12 22C8.13 22 5 18.87 5 15Q5 11.95 6.89 9.66C7.31 9.21 7.6 9.27 7.8 9.85Q8.21 10.7 8.97 11.15C9.55 11.39 9.78 11.22 9.74 10.6C9.61 7.82 10.06 5.37 11.46 3.32C11.75 2.93 12.08 3 12.18 3.48Z")]);
/// Experiment.
pub const FLASK: Icon = Icon::line("Experiment", "M9.5 3H14.5V9L20 18.3Q21 20.8 18.5 20.8H5.5Q3 20.8 4 18.3L9.5 9ZM8 3H16M7.3 15H16.7");
/// Experiment, filled.
pub const FLASK_SOLID: Icon = Icon::layers("Experiment, filled", &[Layer::solid("M9.5 3H14.5V9L20 18.3Q21 20.8 18.5 20.8H5.5Q3 20.8 4 18.3L9.5 9Z"), Layer::line("M9.5 3H14.5V9L20 18.3Q21 20.8 18.5 20.8H5.5Q3 20.8 4 18.3L9.5 9Z"), Layer::line("M7.3 15H16.7").width(1.8).cut(), Layer::line("M8 3H16")]);
/// Folder.
pub const FOLDER: Icon = Icon::line("Folder", "M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z");
/// Folder, problem.
pub const FOLDER_ALERT: Icon = Icon::layers("Folder, problem", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Folder, done.
pub const FOLDER_CHECK: Icon = Icon::layers("Folder, done", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Folder, later.
pub const FOLDER_CLOCK: Icon = Icon::layers("Folder, later", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Folder, discard.
pub const FOLDER_CLOSE: Icon = Icon::layers("Folder, discard", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Folder, download.
pub const FOLDER_DOWNLOAD: Icon = Icon::layers("Folder, download", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Folder, favorite.
pub const FOLDER_HEART: Icon = Icon::layers("Folder, favorite", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Folder, remove.
pub const FOLDER_MINUS: Icon = Icon::layers("Folder, remove", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Folder, off.
pub const FOLDER_OFF: Icon = Icon::layers("Folder, off", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Open folder.
pub const FOLDER_OPEN: Icon = Icon::line("Open folder", "M5.3 19L7.3 12Q7.7 10.5 9.2 10.5H19.8Q21.8 10.5 21.3 12.4L20 17.5Q19.6 19 18 19ZM5.3 19Q3 19 3 17V7Q3 5 5 5H8.8L11 7.5H16.5Q18.5 7.5 18.5 9.5V10.5");
/// Open folder, filled.
pub const FOLDER_OPEN_SOLID: Icon = Icon::layers("Open folder, filled", &[Layer::solid("M5.3 19L7.3 12Q7.7 10.5 9.2 10.5H19.8Q21.8 10.5 21.3 12.4L20 17.5Q19.6 19 18 19Z"), Layer::line("M5.3 19L7.3 12Q7.7 10.5 9.2 10.5H19.8Q21.8 10.5 21.3 12.4L20 17.5Q19.6 19 18 19Z"), Layer::line("M5.3 19Q3 19 3 17V7Q3 5 5 5H8.8L11 7.5H16.5Q18.5 7.5 18.5 9.5V10.5")]);
/// Folder, add.
pub const FOLDER_PLUS: Icon = Icon::layers("Folder, add", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Folder, search.
pub const FOLDER_SEARCH: Icon = Icon::layers("Folder, search", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Folder, share.
pub const FOLDER_SHARE: Icon = Icon::layers("Folder, share", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Folder, filled.
pub const FOLDER_SOLID: Icon = Icon::layers("Folder, filled", &[Layer::solid("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z")]);
/// Folder, with a star.
pub const FOLDER_STAR: Icon = Icon::layers("Folder, with a star", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Folder, upload.
pub const FOLDER_UPLOAD: Icon = Icon::layers("Folder, upload", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Folders.
pub const FOLDERS: Icon = Icon::line("Folders", "M8.5 4H10.8L12.8 6H19Q20.5 6 20.5 7.5V14.5Q20.5 16 19 16H8.5Q7 16 7 14.5V5.5Q7 4 8.5 4ZM3.5 8V17.5Q3.5 19.5 5.5 19.5H17");
/// Folders, filled.
pub const FOLDERS_SOLID: Icon = Icon::layers("Folders, filled", &[Layer::solid("M8.5 4H10.8L12.8 6H19Q20.5 6 20.5 7.5V14.5Q20.5 16 19 16H8.5Q7 16 7 14.5V5.5Q7 4 8.5 4Z"), Layer::line("M8.5 4H10.8L12.8 6H19Q20.5 6 20.5 7.5V14.5Q20.5 16 19 16H8.5Q7 16 7 14.5V5.5Q7 4 8.5 4Z"), Layer::line("M3.5 8V17.5Q3.5 19.5 5.5 19.5H17")]);
/// Football.
pub const FOOTBALL: Icon = Icon::line("Football", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 8.2L15.7 10.8L14.3 15.2H9.7L8.3 10.8ZM12 8.2V3.5M15.7 10.8L20 9.5M14.3 15.2L17 18.8M9.7 15.2L7 18.8M8.3 10.8L4 9.5");
/// Football, filled.
pub const FOOTBALL_SOLID: Icon = Icon::layers("Football, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 8.2L15.7 10.8L14.3 15.2H9.7L8.3 10.8ZM12 8.2V3.5M15.7 10.8L20 9.5M14.3 15.2L17 18.8M9.7 15.2L7 18.8M8.3 10.8L4 9.5").width(1.8).cut()]);
/// Forward.
pub const FORWARD: Icon = Icon::solid("Forward", "M4.2 5.4L10.6 10.2Q13 12 10.6 13.8L4.2 18.6C2.78 19.66 1.8 19.17 1.8 17.4L1.8 6.6C1.8 4.83 2.78 4.34 4.2 5.4ZM14 5.4L20.4 10.2Q22.8 12 20.4 13.8L14 18.6C12.58 19.66 11.6 19.17 11.6 17.4L11.6 6.6C11.6 4.83 12.58 4.34 14 5.4Z");
/// Forward the message.
pub const FORWARD_MESSAGE: Icon = Icon::line("Forward the message", "M15 6L20 11L15 16M20 11H10Q4 11 4 18");
/// Frame.
pub const FRAME: Icon = Icon::line("Frame", "M7 2.5V21.5M17 2.5V21.5M2.5 7H21.5M2.5 17H21.5");
/// Fridge.
pub const FRIDGE: Icon = Icon::line("Fridge", "M8 2.8H16Q18 2.8 18 4.8V19.2Q18 21.2 16 21.2H8Q6 21.2 6 19.2V4.8Q6 2.8 8 2.8ZM6 10H18M9.3 6V7.3M9.3 13V15.5");
/// Fridge, filled.
pub const FRIDGE_SOLID: Icon = Icon::layers("Fridge, filled", &[Layer::solid("M8 2.8H16Q18 2.8 18 4.8V19.2Q18 21.2 16 21.2H8Q6 21.2 6 19.2V4.8Q6 2.8 8 2.8Z"), Layer::line("M8 2.8H16Q18 2.8 18 4.8V19.2Q18 21.2 16 21.2H8Q6 21.2 6 19.2V4.8Q6 2.8 8 2.8Z"), Layer::line("M6 10H18M9.3 6V7.3M9.3 13V15.5").width(1.8).cut()]);
/// Fuel.
pub const FUEL: Icon = Icon::line("Fuel", "M5 20.5V5.5Q5 3.5 7 3.5H12Q14 3.5 14 5.5V20.5ZM8 7.8H11M3.5 20.5H15.5M14 12H15.5Q17 12 17 13.5V16.5A1.8 1.8 0 0 0 20.5 16.5V9L17.5 6");
/// Fuel, off.
pub const FUEL_OFF: Icon = Icon::layers("Fuel, off", &[Layer::line("M5 20.5V5.5Q5 3.5 7 3.5H12Q14 3.5 14 5.5V20.5ZM8 7.8H11M3.5 20.5H15.5M14 12H15.5Q17 12 17 13.5V16.5A1.8 1.8 0 0 0 20.5 16.5V9L17.5 6"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Fuel, filled.
pub const FUEL_SOLID: Icon = Icon::layers("Fuel, filled", &[Layer::solid("M5 20.5V5.5Q5 3.5 7 3.5H12Q14 3.5 14 5.5V20.5Z"), Layer::line("M5 20.5V5.5Q5 3.5 7 3.5H12Q14 3.5 14 5.5V20.5Z"), Layer::line("M8 7.8H11").width(1.8).cut(), Layer::line("M3.5 20.5H15.5M14 12H15.5Q17 12 17 13.5V16.5A1.8 1.8 0 0 0 20.5 16.5V9L17.5 6")]);
/// Full screen.
pub const FULL_SCREEN: Icon = Icon::line("Full screen", "M4 9V6Q4 4 6 4H9M15 4H18Q20 4 20 6V9M20 15V18Q20 20 18 20H15M9 20H6Q4 20 4 18V15");
/// Leave full screen.
pub const FULL_SCREEN_EXIT: Icon = Icon::line("Leave full screen", "M9 4V7Q9 9 7 9H4M20 9H17Q15 9 15 7V4M15 20V17Q15 15 17 15H20M4 15H7Q9 15 9 17V20");
/// Function.
pub const FUNCTION: Icon = Icon::line("Function", "M16.5 5Q12.8 3 12.2 7.5L10.8 16.5Q10.2 21 6.5 19M8 10.5H15.5");
/// Game controller.
pub const GAMEPAD: Icon = Icon::line("Game controller", "M7.5 7H16.5Q20.5 7 21.3 12.5T19 18.5Q17 19 15.5 15.5H8.5Q7 19 5 18.5T2.7 12.5Q3.5 7 7.5 7ZM8 9.7V12.7M6.5 11.2H9.5M15 10H15.1M17.3 12.3H17.4");
/// Game controller, off.
pub const GAMEPAD_OFF: Icon = Icon::layers("Game controller, off", &[Layer::line("M7.5 7H16.5Q20.5 7 21.3 12.5T19 18.5Q17 19 15.5 15.5H8.5Q7 19 5 18.5T2.7 12.5Q3.5 7 7.5 7ZM8 9.7V12.7M6.5 11.2H9.5M15 10H15.1M17.3 12.3H17.4"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Game controller, filled.
pub const GAMEPAD_SOLID: Icon = Icon::layers("Game controller, filled", &[Layer::solid("M7.5 7H16.5Q20.5 7 21.3 12.5T19 18.5Q17 19 15.5 15.5H8.5Q7 19 5 18.5T2.7 12.5Q3.5 7 7.5 7Z"), Layer::line("M7.5 7H16.5Q20.5 7 21.3 12.5T19 18.5Q17 19 15.5 15.5H8.5Q7 19 5 18.5T2.7 12.5Q3.5 7 7.5 7Z"), Layer::line("M8 9.7V12.7M6.5 11.2H9.5M15 10H15.1M17.3 12.3H17.4").width(1.8).cut()]);
/// Gauge.
pub const GAUGE: Icon = Icon::line("Gauge", "M4.47 18.27C2.09 14.65 2.63 9.77 5.86 6.76C9.32 3.54 14.68 3.54 18.14 6.76C21.37 9.77 21.91 14.65 19.53 18.27Q19 19 18.1 19L5.9 19Q5 19 4.47 18.27ZM12 14.5L16 9.5");
/// Gauge, filled.
pub const GAUGE_SOLID: Icon = Icon::layers("Gauge, filled", &[Layer::solid("M4.47 18.27C2.09 14.65 2.63 9.77 5.86 6.76C9.32 3.54 14.68 3.54 18.14 6.76C21.37 9.77 21.91 14.65 19.53 18.27Q19 19 18.1 19L5.9 19Q5 19 4.47 18.27Z"), Layer::line("M4.47 18.27C2.09 14.65 2.63 9.77 5.86 6.76C9.32 3.54 14.68 3.54 18.14 6.76C21.37 9.77 21.91 14.65 19.53 18.27Q19 19 18.1 19L5.9 19Q5 19 4.47 18.27Z"), Layer::line("M12 14.5L16 9.5").width(1.8).cut()]);
/// Settings.
pub const GEAR: Icon = Icon::line("Settings", "M10.5 3H13.5L14.1 5.7L16 6.5L18.4 5L20.4 7.1L18.9 9.4L19.6 11.2L22 12V13.8L19.6 14.3L18.8 16.2L20.2 18.5L18.1 20.4L15.9 18.9L14 19.7L13.5 22H10.5L9.9 19.7L8 18.9L5.8 20.3L3.7 18.3L5.1 16.1L4.3 14.2L2 13.7V10.8L4.3 10.2L5.1 8.4L3.7 6.2L5.7 4.2L8 5.6L9.8 4.8ZM9 12.4A3 3 0 1 0 15 12.4A3 3 0 1 0 9 12.4Z");
/// Settings, off.
pub const GEAR_OFF: Icon = Icon::layers("Settings, off", &[Layer::line("M10.5 3H13.5L14.1 5.7L16 6.5L18.4 5L20.4 7.1L18.9 9.4L19.6 11.2L22 12V13.8L19.6 14.3L18.8 16.2L20.2 18.5L18.1 20.4L15.9 18.9L14 19.7L13.5 22H10.5L9.9 19.7L8 18.9L5.8 20.3L3.7 18.3L5.1 16.1L4.3 14.2L2 13.7V10.8L4.3 10.2L5.1 8.4L3.7 6.2L5.7 4.2L8 5.6L9.8 4.8ZM9 12.4A3 3 0 1 0 15 12.4A3 3 0 1 0 9 12.4Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Settings, filled.
pub const GEAR_SOLID: Icon = Icon::layers("Settings, filled", &[Layer::solid("M10.5 3H13.5L14.1 5.7L16 6.5L18.4 5L20.4 7.1L18.9 9.4L19.6 11.2L22 12V13.8L19.6 14.3L18.8 16.2L20.2 18.5L18.1 20.4L15.9 18.9L14 19.7L13.5 22H10.5L9.9 19.7L8 18.9L5.8 20.3L3.7 18.3L5.1 16.1L4.3 14.2L2 13.7V10.8L4.3 10.2L5.1 8.4L3.7 6.2L5.7 4.2L8 5.6L9.8 4.8Z"), Layer::line("M10.5 3H13.5L14.1 5.7L16 6.5L18.4 5L20.4 7.1L18.9 9.4L19.6 11.2L22 12V13.8L19.6 14.3L18.8 16.2L20.2 18.5L18.1 20.4L15.9 18.9L14 19.7L13.5 22H10.5L9.9 19.7L8 18.9L5.8 20.3L3.7 18.3L5.1 16.1L4.3 14.2L2 13.7V10.8L4.3 10.2L5.1 8.4L3.7 6.2L5.7 4.2L8 5.6L9.8 4.8Z"), Layer::line("M9 12.4A3 3 0 1 0 15 12.4A3 3 0 1 0 9 12.4Z").width(1.8).cut()]);
/// Precious.
pub const GEM: Icon = Icon::line("Precious", "M8.3 4L15.7 4Q17 4 17.85 4.98L20.95 8.52Q21.8 9.5 20.96 10.49L12.84 20.01Q12 21 11.16 20.01L3.04 10.49Q2.2 9.5 3.05 8.52L6.15 4.98Q7 4 8.3 4ZM3 9.5H21M8.8 9.5L12 19M15.2 9.5L12 19");
/// Precious, filled.
pub const GEM_SOLID: Icon = Icon::layers("Precious, filled", &[Layer::solid("M8.3 4L15.7 4Q17 4 17.85 4.98L20.95 8.52Q21.8 9.5 20.96 10.49L12.84 20.01Q12 21 11.16 20.01L3.04 10.49Q2.2 9.5 3.05 8.52L6.15 4.98Q7 4 8.3 4Z"), Layer::line("M8.3 4L15.7 4Q17 4 17.85 4.98L20.95 8.52Q21.8 9.5 20.96 10.49L12.84 20.01Q12 21 11.16 20.01L3.04 10.49Q2.2 9.5 3.05 8.52L6.15 4.98Q7 4 8.3 4Z"), Layer::line("M3 9.5H21M8.8 9.5L12 19M15.2 9.5L12 19").width(1.8).cut()]);
/// Ghost.
pub const GHOST: Icon = Icon::line("Ghost", "M5 19.9L5 11C5 7.13 8.13 4 12 4C15.87 4 19 7.13 19 11L19 19.9C19 20.35 18.69 20.49 18.36 20.16L17.34 19.14Q16.7 18.5 16.05 19.12L14.95 20.18Q14.3 20.8 13.66 20.16L12.64 19.14Q12 18.5 11.36 19.14L10.34 20.16Q9.7 20.8 9.05 20.18L7.95 19.12Q7.3 18.5 6.66 19.14L5.64 20.16C5.31 20.49 5 20.35 5 19.9ZM9.5 11H9.6M14.5 11H14.6");
/// Ghost, filled.
pub const GHOST_SOLID: Icon = Icon::layers("Ghost, filled", &[Layer::solid("M5 19.9L5 11C5 7.13 8.13 4 12 4C15.87 4 19 7.13 19 11L19 19.9C19 20.35 18.69 20.49 18.36 20.16L17.34 19.14Q16.7 18.5 16.05 19.12L14.95 20.18Q14.3 20.8 13.66 20.16L12.64 19.14Q12 18.5 11.36 19.14L10.34 20.16Q9.7 20.8 9.05 20.18L7.95 19.12Q7.3 18.5 6.66 19.14L5.64 20.16C5.31 20.49 5 20.35 5 19.9Z"), Layer::line("M5 19.9L5 11C5 7.13 8.13 4 12 4C15.87 4 19 7.13 19 11L19 19.9C19 20.35 18.69 20.49 18.36 20.16L17.34 19.14Q16.7 18.5 16.05 19.12L14.95 20.18Q14.3 20.8 13.66 20.16L12.64 19.14Q12 18.5 11.36 19.14L10.34 20.16Q9.7 20.8 9.05 20.18L7.95 19.12Q7.3 18.5 6.66 19.14L5.64 20.16C5.31 20.49 5 20.35 5 19.9Z"), Layer::line("M9.5 11H9.6M14.5 11H14.6").width(1.8).cut()]);
/// Gift.
pub const GIFT: Icon = Icon::line("Gift", "M4.5 8H19.5Q20.5 8 20.5 9V11.5Q20.5 12.5 19.5 12.5H4.5Q3.5 12.5 3.5 11.5V9Q3.5 8 4.5 8ZM5 12.5H19V19Q19 20.5 17.5 20.5H6.5Q5 20.5 5 19ZM12 8V20.5M4.5 12.5H19.5M12 8Q11 3.5 8.3 3.5A2.2 2.2 0 0 0 8.3 8H15.7A2.2 2.2 0 0 0 15.7 3.5Q13 3.5 12 8");
/// Gift, filled.
pub const GIFT_SOLID: Icon = Icon::layers("Gift, filled", &[Layer::solid("M4.5 8H19.5Q20.5 8 20.5 9V11.5Q20.5 12.5 19.5 12.5H4.5Q3.5 12.5 3.5 11.5V9Q3.5 8 4.5 8ZM5 12.5H19V19Q19 20.5 17.5 20.5H6.5Q5 20.5 5 19Z"), Layer::line("M4.5 8H19.5Q20.5 8 20.5 9V11.5Q20.5 12.5 19.5 12.5H4.5Q3.5 12.5 3.5 11.5V9Q3.5 8 4.5 8ZM5 12.5H19V19Q19 20.5 17.5 20.5H6.5Q5 20.5 5 19Z"), Layer::line("M12 8V20.5M4.5 12.5H19.5").width(1.8).cut(), Layer::line("M12 8Q11 3.5 8.3 3.5A2.2 2.2 0 0 0 8.3 8H15.7A2.2 2.2 0 0 0 15.7 3.5Q13 3.5 12 8")]);
/// Branch.
pub const GIT_BRANCH: Icon = Icon::line("Branch", "M4.1 5.5A2.4 2.4 0 1 0 8.9 5.5A2.4 2.4 0 1 0 4.1 5.5ZM4.1 18.5A2.4 2.4 0 1 0 8.9 18.5A2.4 2.4 0 1 0 4.1 18.5ZM15.1 7.5A2.4 2.4 0 1 0 19.9 7.5A2.4 2.4 0 1 0 15.1 7.5ZM6.5 8V16M17.5 10Q17.5 13.5 12 13.5H9Q6.5 13.5 6.5 16");
/// Branch, filled.
pub const GIT_BRANCH_SOLID: Icon = Icon::layers("Branch, filled", &[Layer::solid("M4.1 5.5A2.4 2.4 0 1 0 8.9 5.5A2.4 2.4 0 1 0 4.1 5.5ZM4.1 18.5A2.4 2.4 0 1 0 8.9 18.5A2.4 2.4 0 1 0 4.1 18.5ZM15.1 7.5A2.4 2.4 0 1 0 19.9 7.5A2.4 2.4 0 1 0 15.1 7.5Z"), Layer::line("M4.1 5.5A2.4 2.4 0 1 0 8.9 5.5A2.4 2.4 0 1 0 4.1 5.5ZM4.1 18.5A2.4 2.4 0 1 0 8.9 18.5A2.4 2.4 0 1 0 4.1 18.5ZM15.1 7.5A2.4 2.4 0 1 0 19.9 7.5A2.4 2.4 0 1 0 15.1 7.5Z"), Layer::line("M6.5 8V16M17.5 10Q17.5 13.5 12 13.5H9Q6.5 13.5 6.5 16")]);
/// Commit.
pub const GIT_COMMIT: Icon = Icon::line("Commit", "M8.5 12A3.5 3.5 0 1 0 15.5 12A3.5 3.5 0 1 0 8.5 12ZM2.5 12H8.5M15.5 12H21.5");
/// Commit, filled.
pub const GIT_COMMIT_SOLID: Icon = Icon::layers("Commit, filled", &[Layer::solid("M8.5 12A3.5 3.5 0 1 0 15.5 12A3.5 3.5 0 1 0 8.5 12Z"), Layer::line("M8.5 12A3.5 3.5 0 1 0 15.5 12A3.5 3.5 0 1 0 8.5 12Z"), Layer::line("M2.5 12H8.5M15.5 12H21.5")]);
/// Merge branches.
pub const GIT_MERGE: Icon = Icon::line("Merge branches", "M4.1 5.5A2.4 2.4 0 1 0 8.9 5.5A2.4 2.4 0 1 0 4.1 5.5ZM4.1 18.5A2.4 2.4 0 1 0 8.9 18.5A2.4 2.4 0 1 0 4.1 18.5ZM15.1 14A2.4 2.4 0 1 0 19.9 14A2.4 2.4 0 1 0 15.1 14ZM6.5 8V16M6.5 8Q7 14 15 14");
/// Merge branches, filled.
pub const GIT_MERGE_SOLID: Icon = Icon::layers("Merge branches, filled", &[Layer::solid("M4.1 5.5A2.4 2.4 0 1 0 8.9 5.5A2.4 2.4 0 1 0 4.1 5.5ZM4.1 18.5A2.4 2.4 0 1 0 8.9 18.5A2.4 2.4 0 1 0 4.1 18.5ZM15.1 14A2.4 2.4 0 1 0 19.9 14A2.4 2.4 0 1 0 15.1 14Z"), Layer::line("M4.1 5.5A2.4 2.4 0 1 0 8.9 5.5A2.4 2.4 0 1 0 4.1 5.5ZM4.1 18.5A2.4 2.4 0 1 0 8.9 18.5A2.4 2.4 0 1 0 4.1 18.5ZM15.1 14A2.4 2.4 0 1 0 19.9 14A2.4 2.4 0 1 0 15.1 14Z"), Layer::line("M6.5 8V16M6.5 8Q7 14 15 14")]);
/// Pull request.
pub const GIT_PULL_REQUEST: Icon = Icon::line("Pull request", "M4.1 5.5A2.4 2.4 0 1 0 8.9 5.5A2.4 2.4 0 1 0 4.1 5.5ZM4.1 18.5A2.4 2.4 0 1 0 8.9 18.5A2.4 2.4 0 1 0 4.1 18.5ZM15.1 18.5A2.4 2.4 0 1 0 19.9 18.5A2.4 2.4 0 1 0 15.1 18.5ZM6.5 8V16M17.5 16V9Q17.5 6 14.5 6H12M14.5 3.3L11.8 6L14.5 8.7");
/// Pull request, filled.
pub const GIT_PULL_REQUEST_SOLID: Icon = Icon::layers("Pull request, filled", &[Layer::solid("M4.1 5.5A2.4 2.4 0 1 0 8.9 5.5A2.4 2.4 0 1 0 4.1 5.5ZM4.1 18.5A2.4 2.4 0 1 0 8.9 18.5A2.4 2.4 0 1 0 4.1 18.5ZM15.1 18.5A2.4 2.4 0 1 0 19.9 18.5A2.4 2.4 0 1 0 15.1 18.5Z"), Layer::line("M4.1 5.5A2.4 2.4 0 1 0 8.9 5.5A2.4 2.4 0 1 0 4.1 5.5ZM4.1 18.5A2.4 2.4 0 1 0 8.9 18.5A2.4 2.4 0 1 0 4.1 18.5ZM15.1 18.5A2.4 2.4 0 1 0 19.9 18.5A2.4 2.4 0 1 0 15.1 18.5Z"), Layer::line("M6.5 8V16M17.5 16V9Q17.5 6 14.5 6H12M14.5 3.3L11.8 6L14.5 8.7")]);
/// Glasses.
pub const GLASSES: Icon = Icon::line("Glasses", "M3 14.5A3.5 3.5 0 1 0 10 14.5A3.5 3.5 0 1 0 3 14.5ZM14 14.5A3.5 3.5 0 1 0 21 14.5A3.5 3.5 0 1 0 14 14.5ZM10 14Q12 12.5 14 14M3 14L5 7H7M21 14L19 7H17");
/// World.
pub const GLOBE: Icon = Icon::line("World", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z");
/// World, problem.
pub const GLOBE_ALERT: Icon = Icon::layers("World, problem", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// World, done.
pub const GLOBE_CHECK: Icon = Icon::layers("World, done", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// World, later.
pub const GLOBE_CLOCK: Icon = Icon::layers("World, later", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// World, discard.
pub const GLOBE_CLOSE: Icon = Icon::layers("World, discard", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// World, download.
pub const GLOBE_DOWNLOAD: Icon = Icon::layers("World, download", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// World, favorite.
pub const GLOBE_HEART: Icon = Icon::layers("World, favorite", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// World, remove.
pub const GLOBE_MINUS: Icon = Icon::layers("World, remove", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// World, off.
pub const GLOBE_OFF: Icon = Icon::layers("World, off", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// World, add.
pub const GLOBE_PLUS: Icon = Icon::layers("World, add", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// World, search.
pub const GLOBE_SEARCH: Icon = Icon::layers("World, search", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// World, share.
pub const GLOBE_SHARE: Icon = Icon::layers("World, share", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// World, filled.
pub const GLOBE_SOLID: Icon = Icon::layers("World, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z").width(1.8).cut()]);
/// World, with a star.
pub const GLOBE_STAR: Icon = Icon::layers("World, with a star", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// World, upload.
pub const GLOBE_UPLOAD: Icon = Icon::layers("World, upload", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Virtual reality.
pub const GOGGLES: Icon = Icon::line("Virtual reality", "M5 7H19Q21 7 21 9V15Q21 17 19 17H16L13.5 14.5Q12 13.3 10.5 14.5L8 17H5Q3 17 3 15V9Q3 7 5 7Z");
/// Virtual reality, filled.
pub const GOGGLES_SOLID: Icon = Icon::layers("Virtual reality, filled", &[Layer::solid("M5 7H19Q21 7 21 9V15Q21 17 19 17H16L13.5 14.5Q12 13.3 10.5 14.5L8 17H5Q3 17 3 15V9Q3 7 5 7Z"), Layer::line("M5 7H19Q21 7 21 9V15Q21 17 19 17H16L13.5 14.5Q12 13.3 10.5 14.5L8 17H5Q3 17 3 15V9Q3 7 5 7Z")]);
/// Education.
pub const GRADUATION_CAP: Icon = Icon::line("Education", "M13.16 4.59L20.64 8.41C21.34 8.76 21.34 9.24 20.64 9.59L13.16 13.41Q12 14 10.84 13.41L3.36 9.59C2.66 9.24 2.66 8.76 3.36 8.41L10.84 4.59Q12 4 13.16 4.59ZM6.5 11.5V16.5Q12 20.5 17.5 16.5V11.5M21.3 9.5V15");
/// Education, filled.
pub const GRADUATION_CAP_SOLID: Icon = Icon::layers("Education, filled", &[Layer::solid("M13.16 4.59L20.64 8.41C21.34 8.76 21.34 9.24 20.64 9.59L13.16 13.41Q12 14 10.84 13.41L3.36 9.59C2.66 9.24 2.66 8.76 3.36 8.41L10.84 4.59Q12 4 13.16 4.59Z"), Layer::line("M13.16 4.59L20.64 8.41C21.34 8.76 21.34 9.24 20.64 9.59L13.16 13.41Q12 14 10.84 13.41L3.36 9.59C2.66 9.24 2.66 8.76 3.36 8.41L10.84 4.59Q12 4 13.16 4.59Z"), Layer::line("M6.5 11.5V16.5Q12 20.5 17.5 16.5V11.5M21.3 9.5V15")]);
/// Graphics card.
pub const GRAPHICS_CARD: Icon = Icon::line("Graphics card", "M6.5 6.5H20Q21.5 6.5 21.5 8V15Q21.5 16.5 20 16.5H6.5Q5 16.5 5 15V8Q5 6.5 6.5 6.5ZM2.5 4H3.5Q5 4 5 5.5V20M9 16.5V19.3H16.5V16.5M10.8 11.5A2.5 2.5 0 1 0 15.8 11.5A2.5 2.5 0 1 0 10.8 11.5Z");
/// Graphics card, filled.
pub const GRAPHICS_CARD_SOLID: Icon = Icon::layers("Graphics card, filled", &[Layer::solid("M6.5 6.5H20Q21.5 6.5 21.5 8V15Q21.5 16.5 20 16.5H6.5Q5 16.5 5 15V8Q5 6.5 6.5 6.5Z"), Layer::line("M6.5 6.5H20Q21.5 6.5 21.5 8V15Q21.5 16.5 20 16.5H6.5Q5 16.5 5 15V8Q5 6.5 6.5 6.5Z"), Layer::line("M10.8 11.5A2.5 2.5 0 1 0 15.8 11.5A2.5 2.5 0 1 0 10.8 11.5Z").width(1.8).cut(), Layer::line("M2.5 4H3.5Q5 4 5 5.5V20M9 16.5V19.3H16.5V16.5")]);
/// Grid.
pub const GRID: Icon = Icon::solid("Grid", "M5 3.5H9Q10.8 3.5 10.8 5.3V9Q10.8 10.8 9 10.8H5.3Q3.5 10.8 3.5 9V5.3Q3.5 3.5 5 3.5ZM15 3.5H18.7Q20.5 3.5 20.5 5.3V9Q20.5 10.8 18.7 10.8H15Q13.2 10.8 13.2 9V5.3Q13.2 3.5 15 3.5ZM5.3 13.2H9Q10.8 13.2 10.8 15V18.7Q10.8 20.5 9 20.5H5.3Q3.5 20.5 3.5 18.7V15Q3.5 13.2 5.3 13.2ZM15 13.2H18.7Q20.5 13.2 20.5 15V18.7Q20.5 20.5 18.7 20.5H15Q13.2 20.5 13.2 18.7V15Q13.2 13.2 15 13.2Z");
/// Grid, outline.
pub const GRID_LINE: Icon = Icon::line("Grid, outline", "M5.7 4.35L9.3 4.35Q10.92 4.35 10.92 5.97L10.92 9.3Q10.92 10.92 9.3 10.92L5.97 10.92Q4.35 10.92 4.35 9.3L4.35 5.97Q4.35 4.35 5.7 4.35ZM14.7 4.35L18.03 4.35Q19.65 4.35 19.65 5.97L19.65 9.3Q19.65 10.92 18.03 10.92L14.7 10.92Q13.08 10.92 13.08 9.3L13.08 5.97Q13.08 4.35 14.7 4.35ZM5.97 13.08L9.3 13.08Q10.92 13.08 10.92 14.7L10.92 18.03Q10.92 19.65 9.3 19.65L5.97 19.65Q4.35 19.65 4.35 18.03L4.35 14.7Q4.35 13.08 5.97 13.08ZM14.7 13.08L18.03 13.08Q19.65 13.08 19.65 14.7L19.65 18.03Q19.65 19.65 18.03 19.65L14.7 19.65Q13.08 19.65 13.08 18.03L13.08 14.7Q13.08 13.08 14.7 13.08Z");
/// Build.
pub const HAMMER: Icon = Icon::line("Build", "M8.84 7.07L12 4Q14.5 3 17 5.5L20.16 8.66Q20.8 9.3 20.15 9.93L18.15 11.87Q17.5 12.5 16.79 11.95L15.91 11.25Q15.2 10.7 14.56 11.34L14.34 11.56Q13.7 12.2 13 11.63L8.9 8.27Q8.2 7.7 8.84 7.07ZM10.7 10.2L13.2 12.7L6.2 19.8A1.8 1.8 0 0 1 3.7 17.3Z");
/// Build, filled.
pub const HAMMER_SOLID: Icon = Icon::layers("Build, filled", &[Layer::solid("M8.84 7.07L12 4Q14.5 3 17 5.5L20.16 8.66Q20.8 9.3 20.15 9.93L18.15 11.87Q17.5 12.5 16.79 11.95L15.91 11.25Q15.2 10.7 14.56 11.34L14.34 11.56Q13.7 12.2 13 11.63L8.9 8.27Q8.2 7.7 8.84 7.07ZM10.7 10.2L13.2 12.7L6.2 19.8A1.8 1.8 0 0 1 3.7 17.3Z"), Layer::line("M8.84 7.07L12 4Q14.5 3 17 5.5L20.16 8.66Q20.8 9.3 20.15 9.93L18.15 11.87Q17.5 12.5 16.79 11.95L15.91 11.25Q15.2 10.7 14.56 11.34L14.34 11.56Q13.7 12.2 13 11.63L8.9 8.27Q8.2 7.7 8.84 7.07ZM10.7 10.2L13.2 12.7L6.2 19.8A1.8 1.8 0 0 1 3.7 17.3Z")]);
/// Hand.
pub const HAND: Icon = Icon::line("Hand", "M7.5 12.5V6A1.5 1.5 0 0 1 10.5 6V4.5A1.5 1.5 0 0 1 13.5 4.5V6A1.5 1.5 0 0 1 16.5 6V8A1.5 1.5 0 0 1 19.5 8V14Q19.5 21 13 21Q9.5 21 7.5 18L4.2 13.5A1.6 1.6 0 0 1 6.7 11.5ZM10.5 6V11M13.5 6V11M16.5 8V11");
/// Hand, filled.
pub const HAND_SOLID: Icon = Icon::layers("Hand, filled", &[Layer::solid("M7.5 12.5V6A1.5 1.5 0 0 1 10.5 6V4.5A1.5 1.5 0 0 1 13.5 4.5V6A1.5 1.5 0 0 1 16.5 6V8A1.5 1.5 0 0 1 19.5 8V14Q19.5 21 13 21Q9.5 21 7.5 18L4.2 13.5A1.6 1.6 0 0 1 6.7 11.5Z"), Layer::line("M7.5 12.5V6A1.5 1.5 0 0 1 10.5 6V4.5A1.5 1.5 0 0 1 13.5 4.5V6A1.5 1.5 0 0 1 16.5 6V8A1.5 1.5 0 0 1 19.5 8V14Q19.5 21 13 21Q9.5 21 7.5 18L4.2 13.5A1.6 1.6 0 0 1 6.7 11.5Z"), Layer::line("M10.5 6V11M13.5 6V11M16.5 8V11").width(1.8).cut()]);
/// Number.
pub const HASH: Icon = Icon::line("Number", "M9.5 3.5L7.5 20.5M16.5 3.5L14.5 20.5M4.5 8.5H20.5M3.5 15.5H19.5");
/// Heading.
pub const HEADING: Icon = Icon::line("Heading", "M6 4.5V19.5M18 4.5V19.5M6 12H18");
/// Headphones.
pub const HEADPHONES: Icon = Icon::line("Headphones", "M4 15V12A8 8 0 0 1 20 12V15M5.2 14H5.8Q7.5 14 7.5 15.7V18.8Q7.5 20.5 5.8 20.5H5.2Q3.5 20.5 3.5 18.8V15.7Q3.5 14 5.2 14ZM18.2 14H18.8Q20.5 14 20.5 15.7V18.8Q20.5 20.5 18.8 20.5H18.2Q16.5 20.5 16.5 18.8V15.7Q16.5 14 18.2 14Z");
/// Headphones, off.
pub const HEADPHONES_OFF: Icon = Icon::layers("Headphones, off", &[Layer::line("M4 15V12A8 8 0 0 1 20 12V15M5.2 14H5.8Q7.5 14 7.5 15.7V18.8Q7.5 20.5 5.8 20.5H5.2Q3.5 20.5 3.5 18.8V15.7Q3.5 14 5.2 14ZM18.2 14H18.8Q20.5 14 20.5 15.7V18.8Q20.5 20.5 18.8 20.5H18.2Q16.5 20.5 16.5 18.8V15.7Q16.5 14 18.2 14Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Headphones, filled.
pub const HEADPHONES_SOLID: Icon = Icon::layers("Headphones, filled", &[Layer::solid("M5.2 14H5.8Q7.5 14 7.5 15.7V18.8Q7.5 20.5 5.8 20.5H5.2Q3.5 20.5 3.5 18.8V15.7Q3.5 14 5.2 14ZM18.2 14H18.8Q20.5 14 20.5 15.7V18.8Q20.5 20.5 18.8 20.5H18.2Q16.5 20.5 16.5 18.8V15.7Q16.5 14 18.2 14Z"), Layer::line("M5.2 14H5.8Q7.5 14 7.5 15.7V18.8Q7.5 20.5 5.8 20.5H5.2Q3.5 20.5 3.5 18.8V15.7Q3.5 14 5.2 14ZM18.2 14H18.8Q20.5 14 20.5 15.7V18.8Q20.5 20.5 18.8 20.5H18.2Q16.5 20.5 16.5 18.8V15.7Q16.5 14 18.2 14Z"), Layer::line("M4 15V12A8 8 0 0 1 20 12V15")]);
/// Favorite.
pub const HEART: Icon = Icon::solid("Favorite", "M10.07 20.18C4.88 16.2 2.4 12.76 2.4 9C2.4 6 4.7 3.8 7.4 3.8C8.57 3.8 9.6 4.14 10.46 4.78Q12 6.6 13.54 4.78C14.4 4.14 15.43 3.8 16.6 3.8C19.3 3.8 21.6 6 21.6 9C21.6 12.76 19.12 16.2 13.93 20.18Q12 21.6 10.07 20.18Z");
/// Favorite, outline.
pub const HEART_LINE: Icon = Icon::line("Favorite, outline", "M10.26 19.36C5.59 15.78 3.36 12.68 3.36 9.3C3.36 6.6 5.43 4.62 7.86 4.62C8.91 4.62 9.84 4.93 10.61 5.5Q12 7.14 13.39 5.5C14.16 4.93 15.09 4.62 16.14 4.62C18.57 4.62 20.64 6.6 20.64 9.3C20.64 12.68 18.41 15.78 13.74 19.36Q12 20.64 10.26 19.36Z");
/// Favorite, off.
pub const HEART_OFF: Icon = Icon::layers("Favorite, off", &[Layer::solid("M10.07 20.18C4.88 16.2 2.4 12.76 2.4 9C2.4 6 4.7 3.8 7.4 3.8C8.57 3.8 9.6 4.14 10.46 4.78Q12 6.6 13.54 4.78C14.4 4.14 15.43 3.8 16.6 3.8C19.3 3.8 21.6 6 21.6 9C21.6 12.76 19.12 16.2 13.93 20.18Q12 21.6 10.07 20.18Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Help.
pub const HELP: Icon = Icon::line("Help", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM9.4 9.6A2.6 2.6 0 1 1 13.3 11.8Q12 12.6 12 13.8M12 16.8H12.1");
/// Help, filled.
pub const HELP_SOLID: Icon = Icon::layers("Help, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M9.4 9.6A2.6 2.6 0 1 1 13.3 11.8Q12 12.6 12 13.8M12 16.8H12.1").width(1.8).cut()]);
/// Hexagon.
pub const HEXAGON: Icon = Icon::line("Hexagon", "M13.74 3.49L18.56 6.21Q20.3 7.2 20.3 9.2L20.3 14.8Q20.3 16.8 18.56 17.79L13.74 20.51Q12 21.5 10.26 20.51L5.44 17.79Q3.7 16.8 3.7 14.8L3.7 9.2Q3.7 7.2 5.44 6.21L10.26 3.49Q12 2.5 13.74 3.49Z");
/// Hexagon, filled.
pub const HEXAGON_SOLID: Icon = Icon::layers("Hexagon, filled", &[Layer::solid("M13.74 3.49L18.56 6.21Q20.3 7.2 20.3 9.2L20.3 14.8Q20.3 16.8 18.56 17.79L13.74 20.51Q12 21.5 10.26 20.51L5.44 17.79Q3.7 16.8 3.7 14.8L3.7 9.2Q3.7 7.2 5.44 6.21L10.26 3.49Q12 2.5 13.74 3.49Z"), Layer::line("M13.74 3.49L18.56 6.21Q20.3 7.2 20.3 9.2L20.3 14.8Q20.3 16.8 18.56 17.79L13.74 20.51Q12 21.5 10.26 20.51L5.44 17.79Q3.7 16.8 3.7 14.8L3.7 9.2Q3.7 7.2 5.44 6.21L10.26 3.49Q12 2.5 13.74 3.49Z")]);
/// Highlighter.
pub const HIGHLIGHTER: Icon = Icon::line("Highlighter", "M9 11L15.2 4.4Q16.2 3.4 17.2 4.4L19.6 6.8Q20.6 7.8 19.6 8.8L13 15ZM9 11L7.5 14.5L5 17.5H9.5L13 15M4 21H20");
/// Highlighter, filled.
pub const HIGHLIGHTER_SOLID: Icon = Icon::layers("Highlighter, filled", &[Layer::solid("M9 11L15.2 4.4Q16.2 3.4 17.2 4.4L19.6 6.8Q20.6 7.8 19.6 8.8L13 15Z"), Layer::line("M9 11L15.2 4.4Q16.2 3.4 17.2 4.4L19.6 6.8Q20.6 7.8 19.6 8.8L13 15Z"), Layer::line("M9 11L7.5 14.5L5 17.5H9.5L13 15M4 21H20")]);
/// History.
pub const HISTORY: Icon = Icon::line("History", "M3.8 12A8.2 8.2 0 1 0 6.5 5.9L4 8.3M4 3.8V8.3H8.5M12 7.5V12L15 14");
/// Home.
pub const HOME: Icon = Icon::solid("Home", "M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z");
/// Home, problem.
pub const HOME_ALERT: Icon = Icon::layers("Home, problem", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Home, done.
pub const HOME_CHECK: Icon = Icon::layers("Home, done", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Home, later.
pub const HOME_CLOCK: Icon = Icon::layers("Home, later", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Home, discard.
pub const HOME_CLOSE: Icon = Icon::layers("Home, discard", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Home, download.
pub const HOME_DOWNLOAD: Icon = Icon::layers("Home, download", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Home, favorite.
pub const HOME_HEART: Icon = Icon::layers("Home, favorite", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Home, outline.
pub const HOME_LINE: Icon = Icon::line("Home, outline", "M11.1 4.26Q12 3.54 12.9 4.26L19.74 10.02Q20.46 10.65 20.46 11.55L20.46 18.3Q20.46 20.1 18.66 20.1L15.06 20.1L15.06 15.24Q15.06 14.16 13.98 14.16L10.02 14.16Q8.94 14.16 8.94 15.24L8.94 20.1L5.34 20.1Q3.54 20.1 3.54 18.3L3.54 11.55Q3.54 10.65 4.26 10.02L11.1 4.26Z");
/// Home, remove.
pub const HOME_MINUS: Icon = Icon::layers("Home, remove", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Home, add.
pub const HOME_PLUS: Icon = Icon::layers("Home, add", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Home, search.
pub const HOME_SEARCH: Icon = Icon::layers("Home, search", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Home, share.
pub const HOME_SHARE: Icon = Icon::layers("Home, share", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Home, with a star.
pub const HOME_STAR: Icon = Icon::layers("Home, with a star", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Home, upload.
pub const HOME_UPLOAD: Icon = Icon::layers("Home, upload", &[Layer::solid("M11 3.4Q12 2.6 13 3.4L20.6 9.8Q21.4 10.5 21.4 11.5V19Q21.4 21 19.4 21H15.4V15.6Q15.4 14.4 14.2 14.4H9.8Q8.6 14.4 8.6 15.6V21H4.6Q2.6 21 2.6 19V11.5Q2.6 10.5 3.4 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Hospital.
pub const HOSPITAL: Icon = Icon::line("Hospital", "M6 4H18Q20 4 20 6V18.5Q20 20.5 18 20.5H6Q4 20.5 4 18.5V6Q4 4 6 4ZM12 8.5V16M8.3 12.3H15.7");
/// Hospital, filled.
pub const HOSPITAL_SOLID: Icon = Icon::layers("Hospital, filled", &[Layer::solid("M6 4H18Q20 4 20 6V18.5Q20 20.5 18 20.5H6Q4 20.5 4 18.5V6Q4 4 6 4Z"), Layer::line("M6 4H18Q20 4 20 6V18.5Q20 20.5 18 20.5H6Q4 20.5 4 18.5V6Q4 4 6 4Z"), Layer::line("M12 8.5V16M8.3 12.3H15.7").width(1.8).cut()]);
/// Waiting.
pub const HOURGLASS: Icon = Icon::line("Waiting", "M6.5 3.5H17.5V6.5Q17.5 9 13.5 12Q17.5 15 17.5 17.5V20.5H6.5V17.5Q6.5 15 10.5 12Q6.5 9 6.5 6.5ZM5 3.5H19M5 20.5H19");
/// Waiting, filled.
pub const HOURGLASS_SOLID: Icon = Icon::layers("Waiting, filled", &[Layer::solid("M6.5 3.5H17.5V6.5Q17.5 9 13.5 12Q17.5 15 17.5 17.5V20.5H6.5V17.5Q6.5 15 10.5 12Q6.5 9 6.5 6.5Z"), Layer::line("M6.5 3.5H17.5V6.5Q17.5 9 13.5 12Q17.5 15 17.5 17.5V20.5H6.5V17.5Q6.5 15 10.5 12Q6.5 9 6.5 6.5Z"), Layer::line("M5 3.5H19M5 20.5H19")]);
/// Ice cream.
pub const ICE_CREAM: Icon = Icon::line("Ice cream", "M7.49 11.1L11.51 20.2C11.77 20.79 12.23 20.79 12.49 20.2L16.51 11.1Q17 10 15.8 10L8.2 10Q7 10 7.49 11.1ZM6.54 9.3C6.89 6.59 9.2 4.5 12 4.5C14.8 4.5 17.11 6.59 17.46 9.3Q17.5 10 16.8 10L7.2 10Q6.5 10 6.54 9.3ZM7 10H17");
/// Ice cream, filled.
pub const ICE_CREAM_SOLID: Icon = Icon::layers("Ice cream, filled", &[Layer::solid("M7.49 11.1L11.51 20.2C11.77 20.79 12.23 20.79 12.49 20.2L16.51 11.1Q17 10 15.8 10L8.2 10Q7 10 7.49 11.1ZM6.54 9.3C6.89 6.59 9.2 4.5 12 4.5C14.8 4.5 17.11 6.59 17.46 9.3Q17.5 10 16.8 10L7.2 10Q6.5 10 6.54 9.3Z"), Layer::line("M7.49 11.1L11.51 20.2C11.77 20.79 12.23 20.79 12.49 20.2L16.51 11.1Q17 10 15.8 10L8.2 10Q7 10 7.49 11.1ZM6.54 9.3C6.89 6.59 9.2 4.5 12 4.5C14.8 4.5 17.11 6.59 17.46 9.3Q17.5 10 16.8 10L7.2 10Q6.5 10 6.54 9.3Z"), Layer::line("M7 10H17").width(1.8).cut()]);
/// Identity card.
pub const ID_CARD: Icon = Icon::line("Identity card", "M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM6.2 10A1.8 1.8 0 1 0 9.8 10A1.8 1.8 0 1 0 6.2 10ZM5.3 15.5Q8 13 10.7 15.5M14.5 10H18M14.5 14H18");
/// Identity card, filled.
pub const ID_CARD_SOLID: Icon = Icon::layers("Identity card, filled", &[Layer::solid("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5Z"), Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5Z"), Layer::line("M6.2 10A1.8 1.8 0 1 0 9.8 10A1.8 1.8 0 1 0 6.2 10ZM5.3 15.5Q8 13 10.7 15.5M14.5 10H18M14.5 14H18").width(1.8).cut()]);
/// Inbox.
pub const INBOX: Icon = Icon::line("Inbox", "M3 13.5L5.8 6Q6.3 4.5 7.8 4.5H16.2Q17.7 4.5 18.2 6L21 13.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5ZM3.5 13.5H8L9.5 16H14.5L16 13.5H20.5");
/// Inbox, filled.
pub const INBOX_SOLID: Icon = Icon::layers("Inbox, filled", &[Layer::solid("M3 13.5L5.8 6Q6.3 4.5 7.8 4.5H16.2Q17.7 4.5 18.2 6L21 13.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5Z"), Layer::line("M3 13.5L5.8 6Q6.3 4.5 7.8 4.5H16.2Q17.7 4.5 18.2 6L21 13.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5Z"), Layer::line("M3.5 13.5H8L9.5 16H14.5L16 13.5H20.5").width(1.8).cut()]);
/// Less indent.
pub const INDENT_LESS: Icon = Icon::line("Less indent", "M4 5H20M11 9.7H20M11 14.3H20M4 19H20M7 9L4 12L7 15");
/// More indent.
pub const INDENT_MORE: Icon = Icon::line("More indent", "M4 5H20M11 9.7H20M11 14.3H20M4 19H20M4 9L7 12L4 15");
/// Endless.
pub const INFINITY: Icon = Icon::line("Endless", "M12 12Q9 7.5 6.5 7.5A4.5 4.5 0 0 0 6.5 16.5Q9 16.5 12 12T17.5 7.5A4.5 4.5 0 0 1 17.5 16.5Q15 16.5 12 12");
/// Information.
pub const INFO: Icon = Icon::line("Information", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 11V16.5M12 7.6H12.1");
/// Information, filled.
pub const INFO_SOLID: Icon = Icon::layers("Information, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 11V16.5M12 7.6H12.1").width(1.8).cut()]);
/// Italic.
pub const ITALIC: Icon = Icon::line("Italic", "M10 4.5H18M6 19.5H14M14.5 4.5L9.5 19.5");
/// Joystick.
pub const JOYSTICK: Icon = Icon::line("Joystick", "M5.5 15.5H18.5Q20 15.5 20 17V19Q20 20.5 18.5 20.5H5.5Q4 20.5 4 19V17Q4 15.5 5.5 15.5ZM12 15.5V9M9 6A3 3 0 1 0 15 6A3 3 0 1 0 9 6Z");
/// Joystick, filled.
pub const JOYSTICK_SOLID: Icon = Icon::layers("Joystick, filled", &[Layer::solid("M5.5 15.5H18.5Q20 15.5 20 17V19Q20 20.5 18.5 20.5H5.5Q4 20.5 4 19V17Q4 15.5 5.5 15.5ZM9 6A3 3 0 1 0 15 6A3 3 0 1 0 9 6Z"), Layer::line("M5.5 15.5H18.5Q20 15.5 20 17V19Q20 20.5 18.5 20.5H5.5Q4 20.5 4 19V17Q4 15.5 5.5 15.5ZM9 6A3 3 0 1 0 15 6A3 3 0 1 0 9 6Z"), Layer::line("M12 15.5V9")]);
/// Key.
pub const KEY: Icon = Icon::line("Key", "M3.5 15.5A4.5 4.5 0 1 0 12.5 15.5A4.5 4.5 0 1 0 3.5 15.5ZM11.2 12.3L20 3.5M16 7.5L19 10.5");
/// Key, off.
pub const KEY_OFF: Icon = Icon::layers("Key, off", &[Layer::line("M3.5 15.5A4.5 4.5 0 1 0 12.5 15.5A4.5 4.5 0 1 0 3.5 15.5ZM11.2 12.3L20 3.5M16 7.5L19 10.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Key, filled.
pub const KEY_SOLID: Icon = Icon::layers("Key, filled", &[Layer::solid("M3.5 15.5A4.5 4.5 0 1 0 12.5 15.5A4.5 4.5 0 1 0 3.5 15.5Z"), Layer::line("M3.5 15.5A4.5 4.5 0 1 0 12.5 15.5A4.5 4.5 0 1 0 3.5 15.5Z"), Layer::line("M11.2 12.3L20 3.5M16 7.5L19 10.5")]);
/// Keyboard.
pub const KEYBOARD: Icon = Icon::line("Keyboard", "M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6ZM6.5 10H6.6M10.2 10H10.3M13.8 10H13.9M17.4 10H17.5M8 14.2H16");
/// Keyboard, filled.
pub const KEYBOARD_SOLID: Icon = Icon::layers("Keyboard, filled", &[Layer::solid("M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6Z"), Layer::line("M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6Z"), Layer::line("M6.5 10H6.6M10.2 10H10.3M13.8 10H13.9M17.4 10H17.5M8 14.2H16").width(1.8).cut()]);
/// Lamp.
pub const LAMP: Icon = Icon::line("Lamp", "M9.2 3.5L14.8 3.5Q16 3.5 16.43 4.62L18.87 10.88Q19.3 12 18.1 12L5.9 12Q4.7 12 5.13 10.88L7.57 4.62Q8 3.5 9.2 3.5ZM12 12V20.5M8 20.5H16");
/// Lamp, filled.
pub const LAMP_SOLID: Icon = Icon::layers("Lamp, filled", &[Layer::solid("M9.2 3.5L14.8 3.5Q16 3.5 16.43 4.62L18.87 10.88Q19.3 12 18.1 12L5.9 12Q4.7 12 5.13 10.88L7.57 4.62Q8 3.5 9.2 3.5Z"), Layer::line("M9.2 3.5L14.8 3.5Q16 3.5 16.43 4.62L18.87 10.88Q19.3 12 18.1 12L5.9 12Q4.7 12 5.13 10.88L7.57 4.62Q8 3.5 9.2 3.5Z"), Layer::line("M12 12V20.5M8 20.5H16")]);
/// Laptop.
pub const LAPTOP: Icon = Icon::line("Laptop", "M6.5 5H17.5Q19.5 5 19.5 7V14Q19.5 16 17.5 16H6.5Q4.5 16 4.5 14V7Q4.5 5 6.5 5ZM2.5 19.5H21.5");
/// Laptop, filled.
pub const LAPTOP_SOLID: Icon = Icon::layers("Laptop, filled", &[Layer::solid("M6.5 5H17.5Q19.5 5 19.5 7V14Q19.5 16 17.5 16H6.5Q4.5 16 4.5 14V7Q4.5 5 6.5 5Z"), Layer::line("M6.5 5H17.5Q19.5 5 19.5 7V14Q19.5 16 17.5 16H6.5Q4.5 16 4.5 14V7Q4.5 5 6.5 5Z"), Layer::line("M2.5 19.5H21.5")]);
/// Laughing.
pub const LAUGH: Icon = Icon::line("Laughing", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM7.7 13H16.3Q16 17.3 12 17.3T7.7 13ZM9 9H9.1M15 9H15.1");
/// Laughing, filled.
pub const LAUGH_SOLID: Icon = Icon::layers("Laughing, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M7.7 13H16.3Q16 17.3 12 17.3T7.7 13ZM9 9H9.1M15 9H15.1").width(1.8).cut()]);
/// Layers.
pub const LAYERS: Icon = Icon::line("Layers", "M13.6 4.33L19.4 7.37C20.39 7.88 20.39 8.53 19.41 9.05L13.59 12.15Q12 13 10.41 12.15L4.59 9.05C3.61 8.53 3.61 7.88 4.6 7.37L10.4 4.33Q12 3.5 13.6 4.33ZM3 12.3L10.4 16.17Q12 17 13.6 16.17L21 12.3M3 16.3L10.4 20.17Q12 21 13.6 20.17L21 16.3");
/// Layers, filled.
pub const LAYERS_SOLID: Icon = Icon::layers("Layers, filled", &[Layer::solid("M13.6 4.33L19.4 7.37C20.39 7.88 20.39 8.53 19.41 9.05L13.59 12.15Q12 13 10.41 12.15L4.59 9.05C3.61 8.53 3.61 7.88 4.6 7.37L10.4 4.33Q12 3.5 13.6 4.33Z"), Layer::line("M13.6 4.33L19.4 7.37C20.39 7.88 20.39 8.53 19.41 9.05L13.59 12.15Q12 13 10.41 12.15L4.59 9.05C3.61 8.53 3.61 7.88 4.6 7.37L10.4 4.33Q12 3.5 13.6 4.33Z"), Layer::line("M3 12.3L10.4 16.17Q12 17 13.6 16.17L21 12.3M3 16.3L10.4 20.17Q12 21 13.6 20.17L21 16.3")]);
/// Layout.
pub const LAYOUT: Icon = Icon::line("Layout", "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9.5H21M9.5 9.5V19.5");
/// Layout, filled.
pub const LAYOUT_SOLID: Icon = Icon::layers("Layout, filled", &[Layer::solid("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M3 9.5H21M9.5 9.5V19.5").width(1.8).cut()]);
/// Leaf.
pub const LEAF: Icon = Icon::line("Leaf", "M5 19C4.05 10.48 8.49 5.09 18.3 4.12Q20 4 20.03 5.7C19.91 14.67 15.04 19.85 7.5 17.5M4 21C6 16 9.5 12 14.5 9.5");
/// Leaf, filled.
pub const LEAF_SOLID: Icon = Icon::layers("Leaf, filled", &[Layer::solid("M5 19C4.05 10.48 8.49 5.09 18.3 4.12Q20 4 20.03 5.7C19.91 14.67 15.04 19.85 7.5 17.5"), Layer::line("M5 19C4.05 10.48 8.49 5.09 18.3 4.12Q20 4 20.03 5.7C19.91 14.67 15.04 19.85 7.5 17.5"), Layer::line("M4 21C6 16 9.5 12 14.5 9.5").width(4.6).cut(), Layer::line("M4 21C6 16 9.5 12 14.5 9.5")]);
/// Library.
pub const LIBRARY: Icon = Icon::line("Library", "M4.5 4H6.5Q7.5 4 7.5 5V19Q7.5 20 6.5 20H4.5Q3.5 20 3.5 19V5Q3.5 4 4.5 4ZM8.5 4H10.5Q11.5 4 11.5 5V19Q11.5 20 10.5 20H8.5Q7.5 20 7.5 19V5Q7.5 4 8.5 4ZM14.17 5.19L16.23 4.61Q17 4.4 17.2 5.17L20.6 18.03Q20.8 18.8 20.03 19.01L17.97 19.59Q17.2 19.8 17 19.03L13.6 6.17Q13.4 5.4 14.17 5.19ZM7.5 4.5V19.5");
/// Library, filled.
pub const LIBRARY_SOLID: Icon = Icon::layers("Library, filled", &[Layer::solid("M4.5 4H6.5Q7.5 4 7.5 5V19Q7.5 20 6.5 20H4.5Q3.5 20 3.5 19V5Q3.5 4 4.5 4ZM8.5 4H10.5Q11.5 4 11.5 5V19Q11.5 20 10.5 20H8.5Q7.5 20 7.5 19V5Q7.5 4 8.5 4ZM14.17 5.19L16.23 4.61Q17 4.4 17.2 5.17L20.6 18.03Q20.8 18.8 20.03 19.01L17.97 19.59Q17.2 19.8 17 19.03L13.6 6.17Q13.4 5.4 14.17 5.19Z"), Layer::line("M4.5 4H6.5Q7.5 4 7.5 5V19Q7.5 20 6.5 20H4.5Q3.5 20 3.5 19V5Q3.5 4 4.5 4ZM8.5 4H10.5Q11.5 4 11.5 5V19Q11.5 20 10.5 20H8.5Q7.5 20 7.5 19V5Q7.5 4 8.5 4ZM14.17 5.19L16.23 4.61Q17 4.4 17.2 5.17L20.6 18.03Q20.8 18.8 20.03 19.01L17.97 19.59Q17.2 19.8 17 19.03L13.6 6.17Q13.4 5.4 14.17 5.19Z"), Layer::line("M7.5 4.5V19.5").width(1.8).cut()]);
/// Support.
pub const LIFEBUOY: Icon = Icon::line("Support", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8.3 12A3.7 3.7 0 1 0 15.7 12A3.7 3.7 0 1 0 8.3 12ZM5.7 5.7L9.3 9.3M18.3 5.7L14.7 9.3M5.7 18.3L9.3 14.7M18.3 18.3L14.7 14.7");
/// Support, filled.
pub const LIFEBUOY_SOLID: Icon = Icon::layers("Support, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.3 12A3.7 3.7 0 1 0 15.7 12A3.7 3.7 0 1 0 8.3 12ZM5.7 5.7L9.3 9.3M18.3 5.7L14.7 9.3M5.7 18.3L9.3 14.7M18.3 18.3L14.7 14.7").width(1.8).cut()]);
/// Idea.
pub const LIGHT_BULB: Icon = Icon::line("Idea", "M9 17Q9 15 7.5 13.5A6.3 6.3 0 1 1 16.5 13.5Q15 15 15 17ZM10 20.7H14");
/// Idea, off.
pub const LIGHT_BULB_OFF: Icon = Icon::layers("Idea, off", &[Layer::line("M9 17Q9 15 7.5 13.5A6.3 6.3 0 1 1 16.5 13.5Q15 15 15 17ZM10 20.7H14"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Idea, filled.
pub const LIGHT_BULB_SOLID: Icon = Icon::layers("Idea, filled", &[Layer::solid("M9 17Q9 15 7.5 13.5A6.3 6.3 0 1 1 16.5 13.5Q15 15 15 17Z"), Layer::line("M9 17Q9 15 7.5 13.5A6.3 6.3 0 1 1 16.5 13.5Q15 15 15 17Z"), Layer::line("M10 20.7H14")]);
/// Line chart.
pub const LINE_CHART: Icon = Icon::line("Line chart", "M3.5 3.5L3.5 18.5Q3.5 20.5 5.5 20.5L20.5 20.5M7.5 15L10.88 10.78Q11.5 10 12.21 10.71L13.79 12.29Q14.5 13 15.15 12.24L20 6.5");
/// Link.
pub const LINK: Icon = Icon::line("Link", "M10 14A4.2 4.2 0 0 0 16 14L19.4 10.6A4.2 4.2 0 0 0 13.4 4.6L12 6M14 10A4.2 4.2 0 0 0 8 10L4.6 13.4A4.2 4.2 0 0 0 10.6 19.4L12 18");
/// Link, off.
pub const LINK_OFF: Icon = Icon::layers("Link, off", &[Layer::line("M10 14A4.2 4.2 0 0 0 16 14L19.4 10.6A4.2 4.2 0 0 0 13.4 4.6L12 6M14 10A4.2 4.2 0 0 0 8 10L4.6 13.4A4.2 4.2 0 0 0 10.6 19.4L12 18"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// List.
pub const LIST: Icon = Icon::line("List", "M9 6H20M9 12H20M9 18H20M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6");
/// List, problem.
pub const LIST_ALERT: Icon = Icon::layers("List, problem", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// List, done.
pub const LIST_CHECK: Icon = Icon::layers("List, done", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// List, later.
pub const LIST_CLOCK: Icon = Icon::layers("List, later", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// List, discard.
pub const LIST_CLOSE: Icon = Icon::layers("List, discard", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// List, download.
pub const LIST_DOWNLOAD: Icon = Icon::layers("List, download", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// List, favorite.
pub const LIST_HEART: Icon = Icon::layers("List, favorite", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// List, remove.
pub const LIST_MINUS: Icon = Icon::layers("List, remove", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// List, add.
pub const LIST_PLUS: Icon = Icon::layers("List, add", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// List, search.
pub const LIST_SEARCH: Icon = Icon::layers("List, search", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// List, share.
pub const LIST_SHARE: Icon = Icon::layers("List, share", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// List, with a star.
pub const LIST_STAR: Icon = Icon::layers("List, with a star", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// List, upload.
pub const LIST_UPLOAD: Icon = Icon::layers("List, upload", &[Layer::line("M9 6H20M9 12H10.8M9 18H9.8M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Loading.
pub const LOADING: Icon = Icon::line("Loading", "M12 3V7M12 17V21M3 12H7M17 12H21M5.6 5.6L8.5 8.5M15.5 15.5L18.4 18.4M18.4 5.6L15.5 8.5M8.5 15.5L5.6 18.4");
/// Location.
pub const LOCATION: Icon = Icon::line("Location", "M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z");
/// Location, problem.
pub const LOCATION_ALERT: Icon = Icon::layers("Location, problem", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Location, done.
pub const LOCATION_CHECK: Icon = Icon::layers("Location, done", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Location, later.
pub const LOCATION_CLOCK: Icon = Icon::layers("Location, later", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Location, discard.
pub const LOCATION_CLOSE: Icon = Icon::layers("Location, discard", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Location, download.
pub const LOCATION_DOWNLOAD: Icon = Icon::layers("Location, download", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Location, favorite.
pub const LOCATION_HEART: Icon = Icon::layers("Location, favorite", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Location, remove.
pub const LOCATION_MINUS: Icon = Icon::layers("Location, remove", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Location, off.
pub const LOCATION_OFF: Icon = Icon::layers("Location, off", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Location, add.
pub const LOCATION_PLUS: Icon = Icon::layers("Location, add", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Location, search.
pub const LOCATION_SEARCH: Icon = Icon::layers("Location, search", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Location, share.
pub const LOCATION_SHARE: Icon = Icon::layers("Location, share", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Location, filled.
pub const LOCATION_SOLID: Icon = Icon::layers("Location, filled", &[Layer::solid("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91Z"), Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91Z"), Layer::line("M9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z").width(1.8).cut()]);
/// Location, with a star.
pub const LOCATION_STAR: Icon = Icon::layers("Location, with a star", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Location, upload.
pub const LOCATION_UPLOAD: Icon = Icon::layers("Location, upload", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Locked.
pub const LOCK: Icon = Icon::line("Locked", "M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5ZM8 10.5V7.5A4 4 0 0 1 16 7.5V10.5");
/// Locked, off.
pub const LOCK_OFF: Icon = Icon::layers("Locked, off", &[Layer::line("M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5ZM8 10.5V7.5A4 4 0 0 1 16 7.5V10.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Locked, filled.
pub const LOCK_SOLID: Icon = Icon::layers("Locked, filled", &[Layer::solid("M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5Z"), Layer::line("M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5Z"), Layer::line("M8 10.5V7.5A4 4 0 0 1 16 7.5V10.5")]);
/// Loudspeaker.
pub const LOUDSPEAKER: Icon = Icon::line("Loudspeaker", "M8.2 3H15.8Q18 3 18 5.2V18.8Q18 21 15.8 21H8.2Q6 21 6 18.8V5.2Q6 3 8.2 3ZM9 14.5A3 3 0 1 0 15 14.5A3 3 0 1 0 9 14.5ZM12 7.5H12.1");
/// Loudspeaker, filled.
pub const LOUDSPEAKER_SOLID: Icon = Icon::layers("Loudspeaker, filled", &[Layer::solid("M8.2 3H15.8Q18 3 18 5.2V18.8Q18 21 15.8 21H8.2Q6 21 6 18.8V5.2Q6 3 8.2 3Z"), Layer::line("M8.2 3H15.8Q18 3 18 5.2V18.8Q18 21 15.8 21H8.2Q6 21 6 18.8V5.2Q6 3 8.2 3Z"), Layer::line("M9 14.5A3 3 0 1 0 15 14.5A3 3 0 1 0 9 14.5ZM12 7.5H12.1").width(1.8).cut()]);
/// Luggage.
pub const LUGGAGE: Icon = Icon::line("Luggage", "M8 7H16Q18 7 18 9V17.5Q18 19.5 16 19.5H8Q6 19.5 6 17.5V9Q6 7 8 7ZM9.5 7V3.5H14.5V7M9 19.5V21.3M15 19.5V21.3M10 11V15.5M14 11V15.5");
/// Luggage, filled.
pub const LUGGAGE_SOLID: Icon = Icon::layers("Luggage, filled", &[Layer::solid("M8 7H16Q18 7 18 9V17.5Q18 19.5 16 19.5H8Q6 19.5 6 17.5V9Q6 7 8 7Z"), Layer::line("M8 7H16Q18 7 18 9V17.5Q18 19.5 16 19.5H8Q6 19.5 6 17.5V9Q6 7 8 7Z"), Layer::line("M10 11V15.5M14 11V15.5").width(1.8).cut(), Layer::line("M9.5 7V3.5H14.5V7M9 19.5V21.3M15 19.5V21.3")]);
/// Snap.
pub const MAGNET: Icon = Icon::line("Snap", "M5.7 4L8.8 4Q9.5 4 9.5 4.7L9.5 12C9.5 13.38 10.62 14.5 12 14.5C13.38 14.5 14.5 13.38 14.5 12L14.5 4.7Q14.5 4 15.2 4L18.3 4Q19 4 19 4.7L19 12C19 15.87 15.87 19 12 19C8.13 19 5 15.87 5 12L5 4.7Q5 4 5.7 4ZM5 8.3H9.5M14.5 8.3H19");
/// Snap, filled.
pub const MAGNET_SOLID: Icon = Icon::layers("Snap, filled", &[Layer::solid("M5.7 4L8.8 4Q9.5 4 9.5 4.7L9.5 12C9.5 13.38 10.62 14.5 12 14.5C13.38 14.5 14.5 13.38 14.5 12L14.5 4.7Q14.5 4 15.2 4L18.3 4Q19 4 19 4.7L19 12C19 15.87 15.87 19 12 19C8.13 19 5 15.87 5 12L5 4.7Q5 4 5.7 4Z"), Layer::line("M5.7 4L8.8 4Q9.5 4 9.5 4.7L9.5 12C9.5 13.38 10.62 14.5 12 14.5C13.38 14.5 14.5 13.38 14.5 12L14.5 4.7Q14.5 4 15.2 4L18.3 4Q19 4 19 4.7L19 12C19 15.87 15.87 19 12 19C8.13 19 5 15.87 5 12L5 4.7Q5 4 5.7 4Z"), Layer::line("M5 8.3H9.5M14.5 8.3H19").width(1.8).cut()]);
/// Mail.
pub const MAIL: Icon = Icon::line("Mail", "M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5");
/// Mail, problem.
pub const MAIL_ALERT: Icon = Icon::layers("Mail, problem", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Mail, done.
pub const MAIL_CHECK: Icon = Icon::layers("Mail, done", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Mail, later.
pub const MAIL_CLOCK: Icon = Icon::layers("Mail, later", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Mail, discard.
pub const MAIL_CLOSE: Icon = Icon::layers("Mail, discard", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Mail, download.
pub const MAIL_DOWNLOAD: Icon = Icon::layers("Mail, download", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Mail, favorite.
pub const MAIL_HEART: Icon = Icon::layers("Mail, favorite", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Mail, remove.
pub const MAIL_MINUS: Icon = Icon::layers("Mail, remove", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Mail, off.
pub const MAIL_OFF: Icon = Icon::layers("Mail, off", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Read mail.
pub const MAIL_OPEN: Icon = Icon::line("Read mail", "M4.13 9.18L10.87 4.32Q12 3.5 13.13 4.32L19.87 9.18Q21 10 21 11.4L21 18Q21 20 19 20L5 20Q3 20 3 18L3 11.4Q3 10 4.13 9.18ZM4 11L12 16L20 11");
/// Read mail, filled.
pub const MAIL_OPEN_SOLID: Icon = Icon::layers("Read mail, filled", &[Layer::solid("M4.13 9.18L10.87 4.32Q12 3.5 13.13 4.32L19.87 9.18Q21 10 21 11.4L21 18Q21 20 19 20L5 20Q3 20 3 18L3 11.4Q3 10 4.13 9.18Z"), Layer::line("M4.13 9.18L10.87 4.32Q12 3.5 13.13 4.32L19.87 9.18Q21 10 21 11.4L21 18Q21 20 19 20L5 20Q3 20 3 18L3 11.4Q3 10 4.13 9.18Z"), Layer::line("M4 11L12 16L20 11").width(1.8).cut()]);
/// Mail, add.
pub const MAIL_PLUS: Icon = Icon::layers("Mail, add", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Mail, search.
pub const MAIL_SEARCH: Icon = Icon::layers("Mail, search", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Mail, share.
pub const MAIL_SHARE: Icon = Icon::layers("Mail, share", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Mail, filled.
pub const MAIL_SOLID: Icon = Icon::layers("Mail, filled", &[Layer::solid("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5Z"), Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5Z"), Layer::line("M3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5").width(1.8).cut()]);
/// Mail, with a star.
pub const MAIL_STAR: Icon = Icon::layers("Mail, with a star", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Mail, upload.
pub const MAIL_UPLOAD: Icon = Icon::layers("Mail, upload", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Map.
pub const MAP: Icon = Icon::line("Map", "M3.92 6.12L8.08 4.38Q9 4 9.92 4.38L14.08 6.12Q15 6.5 15.92 6.12L20.08 4.38Q21 4 21 5L21 16.5Q21 17.5 20.08 17.88L15.92 19.62Q15 20 14.08 19.62L9.92 17.88Q9 17.5 8.08 17.88L3.92 19.62Q3 20 3 19L3 7.5Q3 6.5 3.92 6.12ZM9 4.5V17M15 7V19.5");
/// Map, filled.
pub const MAP_SOLID: Icon = Icon::layers("Map, filled", &[Layer::solid("M3.92 6.12L8.08 4.38Q9 4 9.92 4.38L14.08 6.12Q15 6.5 15.92 6.12L20.08 4.38Q21 4 21 5L21 16.5Q21 17.5 20.08 17.88L15.92 19.62Q15 20 14.08 19.62L9.92 17.88Q9 17.5 8.08 17.88L3.92 19.62Q3 20 3 19L3 7.5Q3 6.5 3.92 6.12Z"), Layer::line("M3.92 6.12L8.08 4.38Q9 4 9.92 4.38L14.08 6.12Q15 6.5 15.92 6.12L20.08 4.38Q21 4 21 5L21 16.5Q21 17.5 20.08 17.88L15.92 19.62Q15 20 14.08 19.62L9.92 17.88Q9 17.5 8.08 17.88L3.92 19.62Q3 20 3 19L3 7.5Q3 6.5 3.92 6.12Z"), Layer::line("M9 4.5V17M15 7V19.5").width(1.8).cut()]);
/// Maximize.
pub const MAXIMIZE: Icon = Icon::line("Maximize", "M7 5H17Q19 5 19 7V17Q19 19 17 19H7Q5 19 5 17V7Q5 5 7 5Z");
/// Maximize, filled.
pub const MAXIMIZE_SOLID: Icon = Icon::layers("Maximize, filled", &[Layer::solid("M7 5H17Q19 5 19 7V17Q19 19 17 19H7Q5 19 5 17V7Q5 5 7 5Z"), Layer::line("M7 5H17Q19 5 19 7V17Q19 19 17 19H7Q5 19 5 17V7Q5 5 7 5Z")]);
/// Medal.
pub const MEDAL: Icon = Icon::line("Medal", "M6.5 15A5.5 5.5 0 1 0 17.5 15A5.5 5.5 0 1 0 6.5 15ZM8.2 10.8L5 3.5H9.5L12 9M15.8 10.8L19 3.5H14.5L12 9M12 13V17");
/// Medal, filled.
pub const MEDAL_SOLID: Icon = Icon::layers("Medal, filled", &[Layer::solid("M6.5 15A5.5 5.5 0 1 0 17.5 15A5.5 5.5 0 1 0 6.5 15Z"), Layer::line("M6.5 15A5.5 5.5 0 1 0 17.5 15A5.5 5.5 0 1 0 6.5 15Z"), Layer::line("M12 13V17").width(1.8).cut(), Layer::line("M8.2 10.8L5 3.5H9.5L12 9M15.8 10.8L19 3.5H14.5L12 9")]);
/// Announcement.
pub const MEGAPHONE: Icon = Icon::line("Announcement", "M5 9L8.1 9Q9 9 9.81 8.61L17.69 4.89C18.26 4.61 18.5 4.76 18.5 5.4L18.5 17.6C18.5 18.24 18.26 18.39 17.69 18.11L9.81 14.39Q9 14 8.1 14L5 14Q3.5 14 3.5 12.5L3.5 10.5Q3.5 9 5 9ZM7 14L8.5 20H11L10 14.5M21.3 10V13");
/// Announcement, filled.
pub const MEGAPHONE_SOLID: Icon = Icon::layers("Announcement, filled", &[Layer::solid("M5 9L8.1 9Q9 9 9.81 8.61L17.69 4.89C18.26 4.61 18.5 4.76 18.5 5.4L18.5 17.6C18.5 18.24 18.26 18.39 17.69 18.11L9.81 14.39Q9 14 8.1 14L5 14Q3.5 14 3.5 12.5L3.5 10.5Q3.5 9 5 9Z"), Layer::line("M5 9L8.1 9Q9 9 9.81 8.61L17.69 4.89C18.26 4.61 18.5 4.76 18.5 5.4L18.5 17.6C18.5 18.24 18.26 18.39 17.69 18.11L9.81 14.39Q9 14 8.1 14L5 14Q3.5 14 3.5 12.5L3.5 10.5Q3.5 9 5 9Z"), Layer::line("M7 14L8.5 20H11L10 14.5M21.3 10V13")]);
/// Memory.
pub const MEMORY: Icon = Icon::line("Memory", "M4 7H20Q21.5 7 21.5 8.5V14.5Q21.5 16 20 16H4Q2.5 16 2.5 14.5V8.5Q2.5 7 4 7ZM7 10V13M12 10V13M17 10V13M6 16V19M10 16V19M14 16V19M18 16V19");
/// Memory, filled.
pub const MEMORY_SOLID: Icon = Icon::layers("Memory, filled", &[Layer::solid("M4 7H20Q21.5 7 21.5 8.5V14.5Q21.5 16 20 16H4Q2.5 16 2.5 14.5V8.5Q2.5 7 4 7Z"), Layer::line("M4 7H20Q21.5 7 21.5 8.5V14.5Q21.5 16 20 16H4Q2.5 16 2.5 14.5V8.5Q2.5 7 4 7Z"), Layer::line("M7 10V13M12 10V13M17 10V13").width(1.8).cut(), Layer::line("M6 16V19M10 16V19M14 16V19M18 16V19")]);
/// Menu.
pub const MENU: Icon = Icon::line("Menu", "M4 7H20M4 12H20M4 17H20");
/// Merge.
pub const MERGE: Icon = Icon::line("Merge", "M6 4V8Q6 12 12 13.5V20.5M18 4V8Q18 12 12 13.5M8.5 17L12 20.5L15.5 17");
/// Microphone.
pub const MICROPHONE: Icon = Icon::line("Microphone", "M12 3Q15 3 15 6V11.5Q15 14.5 12 14.5T9 11.5V6Q9 3 12 3ZM5.5 11.5C5.5 15.3 8.3 18 12 18S18.5 15.3 18.5 11.5M12 18V21");
/// Microphone, off.
pub const MICROPHONE_OFF: Icon = Icon::layers("Microphone, off", &[Layer::line("M12 3Q15 3 15 6V11.5Q15 14.5 12 14.5T9 11.5V6Q9 3 12 3ZM5.5 11.5C5.5 15.3 8.3 18 12 18S18.5 15.3 18.5 11.5M12 18V21"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Microphone, filled.
pub const MICROPHONE_SOLID: Icon = Icon::layers("Microphone, filled", &[Layer::solid("M12 3Q15 3 15 6V11.5Q15 14.5 12 14.5T9 11.5V6Q9 3 12 3Z"), Layer::line("M12 3Q15 3 15 6V11.5Q15 14.5 12 14.5T9 11.5V6Q9 3 12 3Z"), Layer::line("M5.5 11.5C5.5 15.3 8.3 18 12 18S18.5 15.3 18.5 11.5M12 18V21")]);
/// Remove.
pub const MINUS: Icon = Icon::line("Remove", "M5 12H19");
/// Mixer.
pub const MIXER: Icon = Icon::line("Mixer", "M6 3.5V11M6 16V20.5M12 3.5V6M12 11V20.5M18 3.5V13M18 18V20.5M3.5 13.5A2.5 2.5 0 1 0 8.5 13.5A2.5 2.5 0 1 0 3.5 13.5ZM9.5 8.5A2.5 2.5 0 1 0 14.5 8.5A2.5 2.5 0 1 0 9.5 8.5ZM15.5 15.5A2.5 2.5 0 1 0 20.5 15.5A2.5 2.5 0 1 0 15.5 15.5Z");
/// Mobile phone.
pub const MOBILE: Icon = Icon::line("Mobile phone", "M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13");
/// Mobile phone, problem.
pub const MOBILE_ALERT: Icon = Icon::layers("Mobile phone, problem", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Mobile phone, done.
pub const MOBILE_CHECK: Icon = Icon::layers("Mobile phone, done", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Mobile phone, later.
pub const MOBILE_CLOCK: Icon = Icon::layers("Mobile phone, later", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Mobile phone, discard.
pub const MOBILE_CLOSE: Icon = Icon::layers("Mobile phone, discard", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Mobile phone, download.
pub const MOBILE_DOWNLOAD: Icon = Icon::layers("Mobile phone, download", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Mobile phone, remove.
pub const MOBILE_MINUS: Icon = Icon::layers("Mobile phone, remove", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Mobile phone, off.
pub const MOBILE_OFF: Icon = Icon::layers("Mobile phone, off", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Mobile phone, add.
pub const MOBILE_PLUS: Icon = Icon::layers("Mobile phone, add", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Mobile phone, search.
pub const MOBILE_SEARCH: Icon = Icon::layers("Mobile phone, search", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Mobile phone, share.
pub const MOBILE_SHARE: Icon = Icon::layers("Mobile phone, share", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Mobile phone, filled.
pub const MOBILE_SOLID: Icon = Icon::layers("Mobile phone, filled", &[Layer::solid("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8Z"), Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8Z"), Layer::line("M11 17.8H13").width(1.8).cut()]);
/// Mobile phone, upload.
pub const MOBILE_UPLOAD: Icon = Icon::layers("Mobile phone, upload", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Dark.
pub const MOON: Icon = Icon::solid("Dark", "M21.09 16.93C19.16 20.08 15.6 22.04 11.73 21.78C6.62 21.44 2.56 17.38 2.22 12.27C1.96 8.4 3.92 4.84 7.06 2.91C8.41 2.38 9.25 3.38 8.46 4.6C7.32 7.62 7.97 11.17 10.4 13.6C12.83 16.03 16.38 16.68 19.4 15.54C20.62 14.75 21.62 15.59 21.09 16.93Z");
/// Dark, outline.
pub const MOON_LINE: Icon = Icon::line("Dark, outline", "M20.18 16.44C18.44 19.27 15.24 21.04 11.76 20.8C7.16 20.5 3.5 16.84 3.2 12.24C2.96 8.76 4.73 5.56 7.55 3.82C8.77 3.34 9.53 4.24 8.81 5.34C7.79 8.06 8.37 11.25 10.56 13.44C12.75 15.63 15.94 16.21 18.66 15.19C19.76 14.47 20.66 15.23 20.18 16.44Z");
/// More.
pub const MORE: Icon = Icon::solid("More", "M3.6 12A1.8 1.8 0 1 0 7.2 12A1.8 1.8 0 1 0 3.6 12ZM10.2 12A1.8 1.8 0 1 0 13.8 12A1.8 1.8 0 1 0 10.2 12ZM16.8 12A1.8 1.8 0 1 0 20.4 12A1.8 1.8 0 1 0 16.8 12Z");
/// More.
pub const MORE_VERTICAL: Icon = Icon::solid("More", "M10.2 5.4A1.8 1.8 0 1 0 13.8 5.4A1.8 1.8 0 1 0 10.2 5.4ZM10.2 12A1.8 1.8 0 1 0 13.8 12A1.8 1.8 0 1 0 10.2 12ZM10.2 18.6A1.8 1.8 0 1 0 13.8 18.6A1.8 1.8 0 1 0 10.2 18.6Z");
/// Mountain.
pub const MOUNTAIN: Icon = Icon::line("Mountain", "M2.76 18.09L8.24 7.91C8.71 7.03 9.28 7.03 9.75 7.91L12.25 12.59C12.77 13.57 13.28 13.6 13.93 12.7L14.57 11.8Q15.5 10.5 16.44 11.8L21.06 18.2C21.63 18.98 21.36 19.5 20.4 19.5L3.6 19.5C2.52 19.5 2.25 19.04 2.76 18.09Z");
/// Mountain, filled.
pub const MOUNTAIN_SOLID: Icon = Icon::layers("Mountain, filled", &[Layer::solid("M2.76 18.09L8.24 7.91C8.71 7.03 9.28 7.03 9.75 7.91L12.25 12.59C12.77 13.57 13.28 13.6 13.93 12.7L14.57 11.8Q15.5 10.5 16.44 11.8L21.06 18.2C21.63 18.98 21.36 19.5 20.4 19.5L3.6 19.5C2.52 19.5 2.25 19.04 2.76 18.09Z"), Layer::line("M2.76 18.09L8.24 7.91C8.71 7.03 9.28 7.03 9.75 7.91L12.25 12.59C12.77 13.57 13.28 13.6 13.93 12.7L14.57 11.8Q15.5 10.5 16.44 11.8L21.06 18.2C21.63 18.98 21.36 19.5 20.4 19.5L3.6 19.5C2.52 19.5 2.25 19.04 2.76 18.09Z")]);
/// Mouse.
pub const MOUSE: Icon = Icon::line("Mouse", "M12 3H12Q17.5 3 17.5 8.5V15.5Q17.5 21 12 21H12Q6.5 21 6.5 15.5V8.5Q6.5 3 12 3ZM12 7V10.5");
/// Mouse, filled.
pub const MOUSE_SOLID: Icon = Icon::layers("Mouse, filled", &[Layer::solid("M12 3H12Q17.5 3 17.5 8.5V15.5Q17.5 21 12 21H12Q6.5 21 6.5 15.5V8.5Q6.5 3 12 3Z"), Layer::line("M12 3H12Q17.5 3 17.5 8.5V15.5Q17.5 21 12 21H12Q6.5 21 6.5 15.5V8.5Q6.5 3 12 3Z"), Layer::line("M12 7V10.5").width(1.8).cut()]);
/// Move.
pub const MOVE: Icon = Icon::line("Move", "M12 3V21M3 12H21M9.5 5.5L12 3L14.5 5.5M9.5 18.5L12 21L14.5 18.5M5.5 9.5L3 12L5.5 14.5M18.5 9.5L21 12L18.5 14.5");
/// Music.
pub const MUSIC: Icon = Icon::line("Music", "M9 17.5V5.5L19.5 3.5V15.5M4 17.5A2.5 2.5 0 1 0 9 17.5A2.5 2.5 0 1 0 4 17.5ZM14.5 15.5A2.5 2.5 0 1 0 19.5 15.5A2.5 2.5 0 1 0 14.5 15.5Z");
/// Music, off.
pub const MUSIC_OFF: Icon = Icon::layers("Music, off", &[Layer::line("M9 17.5V5.5L19.5 3.5V15.5M4 17.5A2.5 2.5 0 1 0 9 17.5A2.5 2.5 0 1 0 4 17.5ZM14.5 15.5A2.5 2.5 0 1 0 19.5 15.5A2.5 2.5 0 1 0 14.5 15.5Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Network.
pub const NETWORK: Icon = Icon::line("Network", "M10.2 3H13.8Q15 3 15 4.2V6.8Q15 8 13.8 8H10.2Q9 8 9 6.8V4.2Q9 3 10.2 3ZM4.2 16H7.8Q9 16 9 17.2V19.8Q9 21 7.8 21H4.2Q3 21 3 19.8V17.2Q3 16 4.2 16ZM16.2 16H19.8Q21 16 21 17.2V19.8Q21 21 19.8 21H16.2Q15 21 15 19.8V17.2Q15 16 16.2 16ZM12 8V12M6 16V12H18V16");
/// Network, filled.
pub const NETWORK_SOLID: Icon = Icon::layers("Network, filled", &[Layer::solid("M10.2 3H13.8Q15 3 15 4.2V6.8Q15 8 13.8 8H10.2Q9 8 9 6.8V4.2Q9 3 10.2 3ZM4.2 16H7.8Q9 16 9 17.2V19.8Q9 21 7.8 21H4.2Q3 21 3 19.8V17.2Q3 16 4.2 16ZM16.2 16H19.8Q21 16 21 17.2V19.8Q21 21 19.8 21H16.2Q15 21 15 19.8V17.2Q15 16 16.2 16Z"), Layer::line("M10.2 3H13.8Q15 3 15 4.2V6.8Q15 8 13.8 8H10.2Q9 8 9 6.8V4.2Q9 3 10.2 3ZM4.2 16H7.8Q9 16 9 17.2V19.8Q9 21 7.8 21H4.2Q3 21 3 19.8V17.2Q3 16 4.2 16ZM16.2 16H19.8Q21 16 21 17.2V19.8Q21 21 19.8 21H16.2Q15 21 15 19.8V17.2Q15 16 16.2 16Z"), Layer::line("M12 8V12M6 16V12H18V16")]);
/// Neutral.
pub const NEUTRAL: Icon = Icon::line("Neutral", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8.5 15H15.5M9 9.5H9.1M15 9.5H15.1");
/// Neutral, filled.
pub const NEUTRAL_SOLID: Icon = Icon::layers("Neutral, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.5 15H15.5M9 9.5H9.1M15 9.5H15.1").width(1.8).cut()]);
/// News.
pub const NEWSPAPER: Icon = Icon::line("News", "M3 5.5Q3 4 4.5 4H16.5Q18 4 18 5.5V18Q18 20 19.5 20H5Q3 20 3 18ZM18 9H20Q21.3 9 21.3 10.3V18Q21.3 20 19.5 20M6.5 8H14.5M6.5 12H14.5M6.5 16H11");
/// News, filled.
pub const NEWSPAPER_SOLID: Icon = Icon::layers("News, filled", &[Layer::solid("M3 5.5Q3 4 4.5 4H16.5Q18 4 18 5.5V18Q18 20 19.5 20H5Q3 20 3 18Z"), Layer::line("M3 5.5Q3 4 4.5 4H16.5Q18 4 18 5.5V18Q18 20 19.5 20H5Q3 20 3 18Z"), Layer::line("M6.5 8H14.5M6.5 12H14.5M6.5 16H11").width(1.8).cut(), Layer::line("M18 9H20Q21.3 9 21.3 10.3V18Q21.3 20 19.5 20")]);
/// Connected.
pub const NODES: Icon = Icon::line("Connected", "M3.3 12A2.7 2.7 0 1 0 8.7 12A2.7 2.7 0 1 0 3.3 12ZM14.8 5.8A2.7 2.7 0 1 0 20.2 5.8A2.7 2.7 0 1 0 14.8 5.8ZM14.8 18.2A2.7 2.7 0 1 0 20.2 18.2A2.7 2.7 0 1 0 14.8 18.2ZM8.4 10.7L15.1 7.1M8.4 13.3L15.1 16.9");
/// Connected, filled.
pub const NODES_SOLID: Icon = Icon::layers("Connected, filled", &[Layer::solid("M3.3 12A2.7 2.7 0 1 0 8.7 12A2.7 2.7 0 1 0 3.3 12ZM14.8 5.8A2.7 2.7 0 1 0 20.2 5.8A2.7 2.7 0 1 0 14.8 5.8ZM14.8 18.2A2.7 2.7 0 1 0 20.2 18.2A2.7 2.7 0 1 0 14.8 18.2Z"), Layer::line("M3.3 12A2.7 2.7 0 1 0 8.7 12A2.7 2.7 0 1 0 3.3 12ZM14.8 5.8A2.7 2.7 0 1 0 20.2 5.8A2.7 2.7 0 1 0 14.8 5.8ZM14.8 18.2A2.7 2.7 0 1 0 20.2 18.2A2.7 2.7 0 1 0 14.8 18.2Z"), Layer::line("M8.4 10.7L15.1 7.1M8.4 13.3L15.1 16.9")]);
/// Note.
pub const NOTE: Icon = Icon::line("Note", "M5.5 3.5L18.5 3.5Q20.5 3.5 20.5 5.5L20.5 13.2Q20.5 14 19.93 14.57L14.57 19.93Q14 20.5 13.2 20.5L5.5 20.5Q3.5 20.5 3.5 18.5L3.5 5.5Q3.5 3.5 5.5 3.5ZM14 20V16Q14 14 16 14H20M7.5 8.5H16M7.5 12.5H11");
/// Note, problem.
pub const NOTE_ALERT: Icon = Icon::layers("Note, problem", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Note, done.
pub const NOTE_CHECK: Icon = Icon::layers("Note, done", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Note, later.
pub const NOTE_CLOCK: Icon = Icon::layers("Note, later", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Note, discard.
pub const NOTE_CLOSE: Icon = Icon::layers("Note, discard", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Note, download.
pub const NOTE_DOWNLOAD: Icon = Icon::layers("Note, download", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Note, favorite.
pub const NOTE_HEART: Icon = Icon::layers("Note, favorite", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Note, remove.
pub const NOTE_MINUS: Icon = Icon::layers("Note, remove", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Note, add.
pub const NOTE_PLUS: Icon = Icon::layers("Note, add", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Note, search.
pub const NOTE_SEARCH: Icon = Icon::layers("Note, search", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Note, share.
pub const NOTE_SHARE: Icon = Icon::layers("Note, share", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Note, filled.
pub const NOTE_SOLID: Icon = Icon::layers("Note, filled", &[Layer::solid("M5.5 3.5L18.5 3.5Q20.5 3.5 20.5 5.5L20.5 13.2Q20.5 14 19.93 14.57L14.57 19.93Q14 20.5 13.2 20.5L5.5 20.5Q3.5 20.5 3.5 18.5L3.5 5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M5.5 3.5L18.5 3.5Q20.5 3.5 20.5 5.5L20.5 13.2Q20.5 14 19.93 14.57L14.57 19.93Q14 20.5 13.2 20.5L5.5 20.5Q3.5 20.5 3.5 18.5L3.5 5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M14 20V16Q14 14 16 14H20M7.5 8.5H16M7.5 12.5H11").width(1.8).cut()]);
/// Note, with a star.
pub const NOTE_STAR: Icon = Icon::layers("Note, with a star", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Note, upload.
pub const NOTE_UPLOAD: Icon = Icon::layers("Note, upload", &[Layer::line("M5.7 3.5H18.3Q20.5 3.5 20.5 5.7V18.3Q20.5 20.5 18.3 20.5H5.7Q3.5 20.5 3.5 18.3V5.7Q3.5 3.5 5.7 3.5ZM7.5 8.5H16M7.5 12.5H10.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Notebook.
pub const NOTEBOOK: Icon = Icon::line("Notebook", "M7.5 3.5H17.5Q19.5 3.5 19.5 5.5V18.5Q19.5 20.5 17.5 20.5H7.5Q5.5 20.5 5.5 18.5V5.5Q5.5 3.5 7.5 3.5ZM10 3.5V20.5M3.5 8H6.5M3.5 12H6.5M3.5 16H6.5");
/// Notebook, filled.
pub const NOTEBOOK_SOLID: Icon = Icon::layers("Notebook, filled", &[Layer::solid("M7.5 3.5H17.5Q19.5 3.5 19.5 5.5V18.5Q19.5 20.5 17.5 20.5H7.5Q5.5 20.5 5.5 18.5V5.5Q5.5 3.5 7.5 3.5Z"), Layer::line("M7.5 3.5H17.5Q19.5 3.5 19.5 5.5V18.5Q19.5 20.5 17.5 20.5H7.5Q5.5 20.5 5.5 18.5V5.5Q5.5 3.5 7.5 3.5Z"), Layer::line("M10 3.5V20.5").width(1.8).cut(), Layer::line("M3.5 8H6.5M3.5 12H6.5M3.5 16H6.5")]);
/// Numbered list.
pub const NUMBERED_LIST: Icon = Icon::line("Numbered list", "M10 6H20M10 12H20M10 18H20M3.8 4.8L5.2 4V8.5M3.6 15.2Q4.8 14 5.9 15.2T3.6 19H6.2");
/// Octagon.
pub const OCTAGON: Icon = Icon::line("Octagon", "M9.6 3L14.4 3Q15.8 3 16.79 3.99L20.01 7.21Q21 8.2 21 9.6L21 14.4Q21 15.8 20.01 16.79L16.79 20.01Q15.8 21 14.4 21L9.6 21Q8.2 21 7.21 20.01L3.99 16.79Q3 15.8 3 14.4L3 9.6Q3 8.2 3.99 7.21L7.21 3.99Q8.2 3 9.6 3Z");
/// Octagon, filled.
pub const OCTAGON_SOLID: Icon = Icon::layers("Octagon, filled", &[Layer::solid("M9.6 3L14.4 3Q15.8 3 16.79 3.99L20.01 7.21Q21 8.2 21 9.6L21 14.4Q21 15.8 20.01 16.79L16.79 20.01Q15.8 21 14.4 21L9.6 21Q8.2 21 7.21 20.01L3.99 16.79Q3 15.8 3 14.4L3 9.6Q3 8.2 3.99 7.21L7.21 3.99Q8.2 3 9.6 3Z"), Layer::line("M9.6 3L14.4 3Q15.8 3 16.79 3.99L20.01 7.21Q21 8.2 21 9.6L21 14.4Q21 15.8 20.01 16.79L16.79 20.01Q15.8 21 14.4 21L9.6 21Q8.2 21 7.21 20.01L3.99 16.79Q3 15.8 3 14.4L3 9.6Q3 8.2 3.99 7.21L7.21 3.99Q8.2 3 9.6 3Z")]);
/// Open outside.
pub const OPEN_OUTSIDE: Icon = Icon::line("Open outside", "M13.5 4H20V10.5M20 4L11 13M9.5 5.5H6Q4 5.5 4 7.5V18Q4 20 6 20H16.5Q18.5 20 18.5 18V14.5");
/// Package.
pub const PACKAGE: Icon = Icon::line("Package", "M13.24 3.45L18.76 6.35Q20 7 20 8.4L20 15.6Q20 17 18.76 17.65L13.24 20.55Q12 21.2 10.76 20.55L5.24 17.65Q4 17 4 15.6L4 8.4Q4 7 5.24 6.35L10.76 3.45Q12 2.8 13.24 3.45ZM4.5 7.4L12 11.3L19.5 7.4M12 11.3V20.5M8 5L16 9.2V12.5");
/// Package, problem.
pub const PACKAGE_ALERT: Icon = Icon::layers("Package, problem", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Package, done.
pub const PACKAGE_CHECK: Icon = Icon::layers("Package, done", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Package, later.
pub const PACKAGE_CLOCK: Icon = Icon::layers("Package, later", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Package, discard.
pub const PACKAGE_CLOSE: Icon = Icon::layers("Package, discard", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Package, download.
pub const PACKAGE_DOWNLOAD: Icon = Icon::layers("Package, download", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Package, favorite.
pub const PACKAGE_HEART: Icon = Icon::layers("Package, favorite", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Package, remove.
pub const PACKAGE_MINUS: Icon = Icon::layers("Package, remove", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Package, add.
pub const PACKAGE_PLUS: Icon = Icon::layers("Package, add", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Package, search.
pub const PACKAGE_SEARCH: Icon = Icon::layers("Package, search", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Package, share.
pub const PACKAGE_SHARE: Icon = Icon::layers("Package, share", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Package, filled.
pub const PACKAGE_SOLID: Icon = Icon::layers("Package, filled", &[Layer::solid("M13.24 3.45L18.76 6.35Q20 7 20 8.4L20 15.6Q20 17 18.76 17.65L13.24 20.55Q12 21.2 10.76 20.55L5.24 17.65Q4 17 4 15.6L4 8.4Q4 7 5.24 6.35L10.76 3.45Q12 2.8 13.24 3.45Z"), Layer::line("M13.24 3.45L18.76 6.35Q20 7 20 8.4L20 15.6Q20 17 18.76 17.65L13.24 20.55Q12 21.2 10.76 20.55L5.24 17.65Q4 17 4 15.6L4 8.4Q4 7 5.24 6.35L10.76 3.45Q12 2.8 13.24 3.45Z"), Layer::line("M4.5 7.4L12 11.3L19.5 7.4M12 11.3V20.5M8 5L16 9.2V12.5").width(1.8).cut()]);
/// Package, with a star.
pub const PACKAGE_STAR: Icon = Icon::layers("Package, with a star", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Package, upload.
pub const PACKAGE_UPLOAD: Icon = Icon::layers("Package, upload", &[Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Fill.
pub const PAINT_BUCKET: Icon = Icon::line("Fill", "M11.57 4.57L18.93 11.93Q19.5 12.5 18.93 13.07L12 20Q11 21 10 20L3.8 13.8Q2.8 12.8 3.8 11.8L10.46 4.59Q11 4 11.57 4.57ZM3.8 12.8H19M20.5 16.5Q22.3 19 20.5 20.2Q18.7 19 20.5 16.5Z");
/// Fill, filled.
pub const PAINT_BUCKET_SOLID: Icon = Icon::layers("Fill, filled", &[Layer::solid("M11.57 4.57L18.93 11.93Q19.5 12.5 18.93 13.07L12 20Q11 21 10 20L3.8 13.8Q2.8 12.8 3.8 11.8L10.46 4.59Q11 4 11.57 4.57Z"), Layer::line("M11.57 4.57L18.93 11.93Q19.5 12.5 18.93 13.07L12 20Q11 21 10 20L3.8 13.8Q2.8 12.8 3.8 11.8L10.46 4.59Q11 4 11.57 4.57Z"), Layer::line("M3.8 12.8H19").width(1.8).cut(), Layer::line("M20.5 16.5Q22.3 19 20.5 20.2Q18.7 19 20.5 16.5Z")]);
/// Paint.
pub const PAINT_ROLLER: Icon = Icon::line("Paint", "M5.5 3.5H16.5Q18 3.5 18 5V7.5Q18 9 16.5 9H5.5Q4 9 4 7.5V5Q4 3.5 5.5 3.5ZM18 6H20.5V11.5H12V14.5M11.3 14.5H12.7Q13.7 14.5 13.7 15.5V20Q13.7 21 12.7 21H11.3Q10.3 21 10.3 20V15.5Q10.3 14.5 11.3 14.5Z");
/// Paint, filled.
pub const PAINT_ROLLER_SOLID: Icon = Icon::layers("Paint, filled", &[Layer::solid("M5.5 3.5H16.5Q18 3.5 18 5V7.5Q18 9 16.5 9H5.5Q4 9 4 7.5V5Q4 3.5 5.5 3.5ZM11.3 14.5H12.7Q13.7 14.5 13.7 15.5V20Q13.7 21 12.7 21H11.3Q10.3 21 10.3 20V15.5Q10.3 14.5 11.3 14.5Z"), Layer::line("M5.5 3.5H16.5Q18 3.5 18 5V7.5Q18 9 16.5 9H5.5Q4 9 4 7.5V5Q4 3.5 5.5 3.5ZM11.3 14.5H12.7Q13.7 14.5 13.7 15.5V20Q13.7 21 12.7 21H11.3Q10.3 21 10.3 20V15.5Q10.3 14.5 11.3 14.5Z"), Layer::line("M18 6H20.5V11.5H12V14.5")]);
/// Appearance.
pub const PALETTE: Icon = Icon::line("Appearance", "M12 3C6.9 3 3 6.9 3 12S6.9 21 12 21C13.7 21 14.3 19.8 13.7 18.5C13 17 14 15.5 15.7 15.5H18C19.8 15.5 21 14.2 21 12C21 6.9 17.1 3 12 3ZM7.3 12.5H7.4M9 8H9.1M14 7.2H14.1M17.2 10.8H17.3");
/// Appearance, filled.
pub const PALETTE_SOLID: Icon = Icon::layers("Appearance, filled", &[Layer::solid("M12 3C6.9 3 3 6.9 3 12S6.9 21 12 21C13.7 21 14.3 19.8 13.7 18.5C13 17 14 15.5 15.7 15.5H18C19.8 15.5 21 14.2 21 12C21 6.9 17.1 3 12 3Z"), Layer::line("M12 3C6.9 3 3 6.9 3 12S6.9 21 12 21C13.7 21 14.3 19.8 13.7 18.5C13 17 14 15.5 15.7 15.5H18C19.8 15.5 21 14.2 21 12C21 6.9 17.1 3 12 3Z"), Layer::line("M7.3 12.5H7.4M9 8H9.1M14 7.2H14.1M17.2 10.8H17.3").width(1.8).cut()]);
/// Bottom panel.
pub const PANEL_BOTTOM: Icon = Icon::line("Bottom panel", "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 14.5H21");
/// Bottom panel, filled.
pub const PANEL_BOTTOM_SOLID: Icon = Icon::layers("Bottom panel, filled", &[Layer::solid("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M3 14.5H21").width(1.8).cut()]);
/// Paragraph.
pub const PARAGRAPH: Icon = Icon::line("Paragraph", "M10.5 4.5H19M14 4.5V19.5M17.5 4.5V19.5M14 12.5H10.5A4 4 0 0 1 10.5 4.5");
/// Passport.
pub const PASSPORT: Icon = Icon::line("Passport", "M7 3H17Q19 3 19 5V19Q19 21 17 21H7Q5 21 5 19V5Q5 3 7 3ZM9 10A3 3 0 1 0 15 10A3 3 0 1 0 9 10ZM9 16.7H15");
/// Passport, filled.
pub const PASSPORT_SOLID: Icon = Icon::layers("Passport, filled", &[Layer::solid("M7 3H17Q19 3 19 5V19Q19 21 17 21H7Q5 21 5 19V5Q5 3 7 3Z"), Layer::line("M7 3H17Q19 3 19 5V19Q19 21 17 21H7Q5 21 5 19V5Q5 3 7 3Z"), Layer::line("M9 10A3 3 0 1 0 15 10A3 3 0 1 0 9 10ZM9 16.7H15").width(1.8).cut()]);
/// Password.
pub const PASSWORD: Icon = Icon::line("Password", "M5 7H19Q21.5 7 21.5 9.5V14.5Q21.5 17 19 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7ZM7.5 12H7.6M12 12H12.1M16.5 12H16.6");
/// Password, filled.
pub const PASSWORD_SOLID: Icon = Icon::layers("Password, filled", &[Layer::solid("M5 7H19Q21.5 7 21.5 9.5V14.5Q21.5 17 19 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7Z"), Layer::line("M5 7H19Q21.5 7 21.5 9.5V14.5Q21.5 17 19 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7Z"), Layer::line("M7.5 12H7.6M12 12H12.1M16.5 12H16.6").width(1.8).cut()]);
/// Paste.
pub const PASTE: Icon = Icon::line("Paste", "M8.5 5H7Q5 5 5 7V18.5Q5 20.5 7 20.5H17Q19 20.5 19 18.5V7Q19 5 17 5H15.5M10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3ZM9 12H15M9 16H13");
/// Paste, filled.
pub const PASTE_SOLID: Icon = Icon::layers("Paste, filled", &[Layer::solid("M8.5 5H7Q5 5 5 7V18.5Q5 20.5 7 20.5H17Q19 20.5 19 18.5V7Q19 5 17 5H15.5"), Layer::line("M8.5 5H7Q5 5 5 7V18.5Q5 20.5 7 20.5H17Q19 20.5 19 18.5V7Q19 5 17 5H15.5"), Layer::line("M9 12H15M9 16H13").width(1.8).cut(), Layer::line("M10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z").width(4.6).cut(), Layer::line("M10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z")]);
/// Pause.
pub const PAUSE: Icon = Icon::solid("Pause", "M7 4H8.6Q10 4 10 5.4V18.6Q10 20 8.6 20H7Q5.6 20 5.6 18.6V5.4Q5.6 4 7 4ZM15.4 4H17Q18.4 4 18.4 5.4V18.6Q18.4 20 17 20H15.4Q14 20 14 18.6V5.4Q14 4 15.4 4Z");
/// Pets.
pub const PAW: Icon = Icon::solid("Pets", "M12 11.2C15.5 11.2 18.2 15 17.6 17.8C17 20.6 14.3 20 12 20S7 20.6 6.4 17.8C5.8 15 8.5 11.2 12 11.2ZM2.9 11.2A2.1 2.1 0 1 0 7.1 11.2A2.1 2.1 0 1 0 2.9 11.2ZM6.6 6A2.4 2.4 0 1 0 11.4 6A2.4 2.4 0 1 0 6.6 6ZM12.6 6A2.4 2.4 0 1 0 17.4 6A2.4 2.4 0 1 0 12.6 6ZM16.9 11.2A2.1 2.1 0 1 0 21.1 11.2A2.1 2.1 0 1 0 16.9 11.2Z");
/// Pen.
pub const PEN: Icon = Icon::line("Pen", "M12.6 3.62L17.4 11.08Q18 12 17.52 12.99L15.78 16.51Q15.3 17.5 14.2 17.5L9.8 17.5Q8.7 17.5 8.22 16.51L6.48 12.99Q6 12 6.6 11.08L11.4 3.62Q12 2.7 12.6 3.62ZM12 4V10.5M11 12A1 1 0 1 0 13 12A1 1 0 1 0 11 12ZM8.5 20.8H15.5");
/// Pen, filled.
pub const PEN_SOLID: Icon = Icon::layers("Pen, filled", &[Layer::solid("M12.6 3.62L17.4 11.08Q18 12 17.52 12.99L15.78 16.51Q15.3 17.5 14.2 17.5L9.8 17.5Q8.7 17.5 8.22 16.51L6.48 12.99Q6 12 6.6 11.08L11.4 3.62Q12 2.7 12.6 3.62Z"), Layer::line("M12.6 3.62L17.4 11.08Q18 12 17.52 12.99L15.78 16.51Q15.3 17.5 14.2 17.5L9.8 17.5Q8.7 17.5 8.22 16.51L6.48 12.99Q6 12 6.6 11.08L11.4 3.62Q12 2.7 12.6 3.62Z"), Layer::line("M12 4V10.5M11 12A1 1 0 1 0 13 12A1 1 0 1 0 11 12Z").width(1.8).cut(), Layer::line("M8.5 20.8H15.5")]);
/// Edit.
pub const PENCIL: Icon = Icon::line("Edit", "M4.26 18.83L4.74 16.67Q5 15.5 5.85 14.65L16.3 4.2Q17.3 3.2 18.4 4.3L19.7 5.6Q20.8 6.7 19.8 7.7L9.35 18.15Q8.5 19 7.33 19.26L5.17 19.74C4.34 19.92 4.08 19.66 4.26 18.83ZM14 6.5L17.5 10");
/// Edit, filled.
pub const PENCIL_SOLID: Icon = Icon::layers("Edit, filled", &[Layer::solid("M4.26 18.83L4.74 16.67Q5 15.5 5.85 14.65L16.3 4.2Q17.3 3.2 18.4 4.3L19.7 5.6Q20.8 6.7 19.8 7.7L9.35 18.15Q8.5 19 7.33 19.26L5.17 19.74C4.34 19.92 4.08 19.66 4.26 18.83Z"), Layer::line("M4.26 18.83L4.74 16.67Q5 15.5 5.85 14.65L16.3 4.2Q17.3 3.2 18.4 4.3L19.7 5.6Q20.8 6.7 19.8 7.7L9.35 18.15Q8.5 19 7.33 19.26L5.17 19.74C4.34 19.92 4.08 19.66 4.26 18.83Z"), Layer::line("M14 6.5L17.5 10").width(1.8).cut()]);
/// Pentagon.
pub const PENTAGON: Icon = Icon::line("Pentagon", "M13.6 3.9L19.7 8.5Q21.3 9.7 20.66 11.59L18.34 18.41Q17.7 20.3 15.7 20.3L8.3 20.3Q6.3 20.3 5.66 18.41L3.34 11.59Q2.7 9.7 4.3 8.5L10.4 3.9Q12 2.7 13.6 3.9Z");
/// Pentagon, filled.
pub const PENTAGON_SOLID: Icon = Icon::layers("Pentagon, filled", &[Layer::solid("M13.6 3.9L19.7 8.5Q21.3 9.7 20.66 11.59L18.34 18.41Q17.7 20.3 15.7 20.3L8.3 20.3Q6.3 20.3 5.66 18.41L3.34 11.59Q2.7 9.7 4.3 8.5L10.4 3.9Q12 2.7 13.6 3.9Z"), Layer::line("M13.6 3.9L19.7 8.5Q21.3 9.7 20.66 11.59L18.34 18.41Q17.7 20.3 15.7 20.3L8.3 20.3Q6.3 20.3 5.66 18.41L3.34 11.59Q2.7 9.7 4.3 8.5L10.4 3.9Q12 2.7 13.6 3.9Z")]);
/// Percent.
pub const PERCENT: Icon = Icon::line("Percent", "M18.5 5.5L5.5 18.5M4.5 7A2.5 2.5 0 1 0 9.5 7A2.5 2.5 0 1 0 4.5 7ZM14.5 17A2.5 2.5 0 1 0 19.5 17A2.5 2.5 0 1 0 14.5 17Z");
/// Phone.
pub const PHONE: Icon = Icon::line("Phone", "M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z");
/// Phone, problem.
pub const PHONE_ALERT: Icon = Icon::layers("Phone, problem", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M18.5 3.2L18.5 6.7M18.5 9.7L18.6 9.7")]);
/// Call.
pub const PHONE_CALL: Icon = Icon::line("Call", "M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5ZM14.5 3.5Q20.5 4 20.5 9.5M14.5 7.5Q16.7 7.8 16.7 9.7");
/// Call, filled.
pub const PHONE_CALL_SOLID: Icon = Icon::layers("Call, filled", &[Layer::solid("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M14.5 3.5Q20.5 4 20.5 9.5M14.5 7.5Q16.7 7.8 16.7 9.7")]);
/// Phone, done.
pub const PHONE_CHECK: Icon = Icon::layers("Phone, done", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M15.4 6.8L17.6 8.9L21.7 4.4")]);
/// Phone, later.
pub const PHONE_CLOCK: Icon = Icon::layers("Phone, later", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M15 6.5C15 8.43 16.57 10 18.5 10C20.43 10 22 8.43 22 6.5C22 4.57 20.43 3 18.5 3C16.57 3 15 4.57 15 6.5Z").width(1.6), Layer::line("M18.5 4.9L18.5 6.8L19.7 6.8").width(1.4)]);
/// Phone, discard.
pub const PHONE_CLOSE: Icon = Icon::layers("Phone, discard", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M16.3 4.3L20.7 8.7M20.7 4.3L16.3 8.7")]);
/// Phone, download.
pub const PHONE_DOWNLOAD: Icon = Icon::layers("Phone, download", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M18.5 3.2L18.5 9.4M15.7 6.9L18.5 9.7L21.3 6.9")]);
/// Phone, favorite.
pub const PHONE_HEART: Icon = Icon::layers("Phone, favorite", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::solid("M17.69 9.94C15.51 8.26 14.47 6.82 14.47 5.24C14.47 3.98 15.43 3.06 16.57 3.06C17.06 3.06 17.49 3.2 17.85 3.47Q18.5 4.23 19.15 3.47C19.51 3.2 19.94 3.06 20.43 3.06C21.57 3.06 22.53 3.98 22.53 5.24C22.53 6.82 21.49 8.26 19.31 9.94Q18.5 10.53 17.69 9.94Z")]);
/// Phone, remove.
pub const PHONE_MINUS: Icon = Icon::layers("Phone, remove", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M15.4 6.5L21.6 6.5")]);
/// Phone, off.
pub const PHONE_OFF: Icon = Icon::layers("Phone, off", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M20 4L4 20").width(5.2).cut(), Layer::line("M20 4L4 20")]);
/// Phone, add.
pub const PHONE_PLUS: Icon = Icon::layers("Phone, add", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M18.5 3.4L18.5 9.6M15.4 6.5L21.6 6.5")]);
/// Phone, search.
pub const PHONE_SEARCH: Icon = Icon::layers("Phone, search", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M15.2 5.8C15.2 7.24 16.36 8.4 17.8 8.4C19.24 8.4 20.4 7.24 20.4 5.8C20.4 4.36 19.24 3.2 17.8 3.2C16.36 3.2 15.2 4.36 15.2 5.8Z").width(1.7), Layer::line("M19.9 7.9L21.9 9.9").width(1.7)]);
/// Phone, share.
pub const PHONE_SHARE: Icon = Icon::layers("Phone, share", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M15.2 6.5L21.4 6.5M18.9 3.7L21.7 6.5L18.9 9.3")]);
/// Phone, filled.
pub const PHONE_SOLID: Icon = Icon::layers("Phone, filled", &[Layer::solid("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z")]);
/// Phone, with a star.
pub const PHONE_STAR: Icon = Icon::layers("Phone, with a star", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::solid("M19.09 2.96L19.42 3.63Q20.01 4.83 21.33 5.02L22.08 5.13C22.85 5.24 23 5.71 22.45 6.25L21.9 6.78Q20.95 7.71 21.18 9.03L21.3 9.77C21.43 10.53 21.04 10.82 20.35 10.46L19.68 10.11Q18.5 9.49 17.32 10.11L16.65 10.46C15.96 10.82 15.57 10.53 15.7 9.77L15.82 9.03Q16.05 7.71 15.1 6.78L14.55 6.25C14 5.71 14.15 5.24 14.92 5.13L15.67 5.02Q16.99 4.83 17.58 3.63L17.91 2.96C18.26 2.26 18.74 2.26 19.09 2.96Z")]);
/// Phone, upload.
pub const PHONE_UPLOAD: Icon = Icon::layers("Phone, upload", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M18.5 9.8L18.5 3.6M15.7 6.1L18.5 3.3L21.3 6.1")]);
/// Photo.
pub const PHOTO: Icon = Icon::line("Photo", "M5.5 4L18.5 4Q21 4 21 6.5L21 17.5Q21 20 18.5 20L5.5 20Q3 20 3 17.5L3 6.5Q3 4 5.5 4ZM3.5 17L8.29 12.21Q9 11.5 9.71 12.21L12.79 15.29Q13.5 16 14.21 15.29L15.29 14.21Q16 13.5 16.71 14.21L20.5 18M14.3 8.8C14.3 9.46 14.84 10 15.5 10C16.16 10 16.7 9.46 16.7 8.8C16.7 8.14 16.16 7.6 15.5 7.6C14.84 7.6 14.3 8.14 14.3 8.8Z");
/// Photo, problem.
pub const PHOTO_ALERT: Icon = Icon::layers("Photo, problem", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Photo, done.
pub const PHOTO_CHECK: Icon = Icon::layers("Photo, done", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Photo, later.
pub const PHOTO_CLOCK: Icon = Icon::layers("Photo, later", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Photo, discard.
pub const PHOTO_CLOSE: Icon = Icon::layers("Photo, discard", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Photo, download.
pub const PHOTO_DOWNLOAD: Icon = Icon::layers("Photo, download", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Photo, favorite.
pub const PHOTO_HEART: Icon = Icon::layers("Photo, favorite", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Photo, remove.
pub const PHOTO_MINUS: Icon = Icon::layers("Photo, remove", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Photo, off.
pub const PHOTO_OFF: Icon = Icon::layers("Photo, off", &[Layer::line("M5.5 4L18.5 4Q21 4 21 6.5L21 17.5Q21 20 18.5 20L5.5 20Q3 20 3 17.5L3 6.5Q3 4 5.5 4ZM3.5 17L8.29 12.21Q9 11.5 9.71 12.21L12.79 15.29Q13.5 16 14.21 15.29L15.29 14.21Q16 13.5 16.71 14.21L20.5 18M14.3 8.8C14.3 9.46 14.84 10 15.5 10C16.16 10 16.7 9.46 16.7 8.8C16.7 8.14 16.16 7.6 15.5 7.6C14.84 7.6 14.3 8.14 14.3 8.8Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Photo, add.
pub const PHOTO_PLUS: Icon = Icon::layers("Photo, add", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Photo, search.
pub const PHOTO_SEARCH: Icon = Icon::layers("Photo, search", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Photo, share.
pub const PHOTO_SHARE: Icon = Icon::layers("Photo, share", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Photo, filled.
pub const PHOTO_SOLID: Icon = Icon::layers("Photo, filled", &[Layer::solid("M5.5 4L18.5 4Q21 4 21 6.5L21 17.5Q21 20 18.5 20L5.5 20Q3 20 3 17.5L3 6.5Q3 4 5.5 4Z"), Layer::line("M5.5 4L18.5 4Q21 4 21 6.5L21 17.5Q21 20 18.5 20L5.5 20Q3 20 3 17.5L3 6.5Q3 4 5.5 4Z"), Layer::line("M3.5 17L8.29 12.21Q9 11.5 9.71 12.21L12.79 15.29Q13.5 16 14.21 15.29L15.29 14.21Q16 13.5 16.71 14.21L20.5 18M14.3 8.8C14.3 9.46 14.84 10 15.5 10C16.16 10 16.7 9.46 16.7 8.8C16.7 8.14 16.16 7.6 15.5 7.6C14.84 7.6 14.3 8.14 14.3 8.8Z").width(1.8).cut()]);
/// Photo, with a star.
pub const PHOTO_STAR: Icon = Icon::layers("Photo, with a star", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Photo, upload.
pub const PHOTO_UPLOAD: Icon = Icon::layers("Photo, upload", &[Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM14.3 8.8A1.2 1.2 0 1 0 16.7 8.8A1.2 1.2 0 1 0 14.3 8.8ZM3.5 17L8.3 12.2Q9 11.5 9.7 12.2L11.3 13.8"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Photos.
pub const PHOTOS: Icon = Icon::line("Photos", "M8.5 3.5H19Q21 3.5 21 5.5V14.5Q21 16.5 19 16.5H8.5Q6.5 16.5 6.5 14.5V5.5Q6.5 3.5 8.5 3.5ZM7 14L11 10L14 13L16 11L20.5 15M3 8V18.5Q3 20.5 5 20.5H17");
/// Photos, filled.
pub const PHOTOS_SOLID: Icon = Icon::layers("Photos, filled", &[Layer::solid("M8.5 3.5H19Q21 3.5 21 5.5V14.5Q21 16.5 19 16.5H8.5Q6.5 16.5 6.5 14.5V5.5Q6.5 3.5 8.5 3.5Z"), Layer::line("M8.5 3.5H19Q21 3.5 21 5.5V14.5Q21 16.5 19 16.5H8.5Q6.5 16.5 6.5 14.5V5.5Q6.5 3.5 8.5 3.5Z"), Layer::line("M7 14L11 10L14 13L16 11L20.5 15").width(1.8).cut(), Layer::line("M3 8V18.5Q3 20.5 5 20.5H17")]);
/// Pi.
pub const PI: Icon = Icon::line("Pi", "M4 7.5Q4 5.5 6 5.5H20M9 5.5V19M15.5 5.5V16Q15.5 19 18.5 18.5");
/// Piano.
pub const PIANO: Icon = Icon::line("Piano", "M5 5H19Q21 5 21 7V17Q21 19 19 19H5Q3 19 3 17V7Q3 5 5 5ZM9 5V19M15 5V19M7.8 12.5H10.2M13.8 12.5H16.2");
/// Piano, filled.
pub const PIANO_SOLID: Icon = Icon::layers("Piano, filled", &[Layer::solid("M5 5H19Q21 5 21 7V17Q21 19 19 19H5Q3 19 3 17V7Q3 5 5 5Z"), Layer::line("M5 5H19Q21 5 21 7V17Q21 19 19 19H5Q3 19 3 17V7Q3 5 5 5Z"), Layer::line("M9 5V19M15 5V19M7.8 12.5H10.2M13.8 12.5H16.2").width(1.8).cut()]);
/// Small picture.
pub const PICTURE_IN_PICTURE: Icon = Icon::line("Small picture", "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM13 11.3H17Q18 11.3 18 12.3V15Q18 16 17 16H13Q12 16 12 15V12.3Q12 11.3 13 11.3Z");
/// Small picture, filled.
pub const PICTURE_IN_PICTURE_SOLID: Icon = Icon::layers("Small picture, filled", &[Layer::solid("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M13 11.3H17Q18 11.3 18 12.3V15Q18 16 17 16H13Q12 16 12 15V12.3Q12 11.3 13 11.3Z").width(1.8).cut()]);
/// Pie chart.
pub const PIE_CHART: Icon = Icon::line("Pie chart", "M9.03 4.87C5.46 5.86 2.92 9.18 3.04 13.01C3.17 17.35 6.65 20.83 10.99 20.96C14.82 21.08 18.14 18.54 19.13 14.97Q19.4 13.5 17.9 13.5L12 13.5Q10.5 13.5 10.5 12L10.5 6.1Q10.5 4.6 9.03 4.87ZM15.97 3.08C18.34 3.8 20.2 5.66 20.91 8.03Q21.2 9.5 19.7 9.5L16 9.5Q14.5 9.5 14.5 8L14.5 4.3Q14.5 2.8 15.97 3.08Z");
/// Pie chart, filled.
pub const PIE_CHART_SOLID: Icon = Icon::layers("Pie chart, filled", &[Layer::solid("M9.03 4.87C5.46 5.86 2.92 9.18 3.04 13.01C3.17 17.35 6.65 20.83 10.99 20.96C14.82 21.08 18.14 18.54 19.13 14.97Q19.4 13.5 17.9 13.5L12 13.5Q10.5 13.5 10.5 12L10.5 6.1Q10.5 4.6 9.03 4.87ZM15.97 3.08C18.34 3.8 20.2 5.66 20.91 8.03Q21.2 9.5 19.7 9.5L16 9.5Q14.5 9.5 14.5 8L14.5 4.3Q14.5 2.8 15.97 3.08Z"), Layer::line("M9.03 4.87C5.46 5.86 2.92 9.18 3.04 13.01C3.17 17.35 6.65 20.83 10.99 20.96C14.82 21.08 18.14 18.54 19.13 14.97Q19.4 13.5 17.9 13.5L12 13.5Q10.5 13.5 10.5 12L10.5 6.1Q10.5 4.6 9.03 4.87ZM15.97 3.08C18.34 3.8 20.2 5.66 20.91 8.03Q21.2 9.5 19.7 9.5L16 9.5Q14.5 9.5 14.5 8L14.5 4.3Q14.5 2.8 15.97 3.08Z")]);
/// Medicine.
pub const PILL: Icon = Icon::line("Medicine", "M4.6 13L13 4.6A4.5 4.5 0 0 1 19.4 11L11 19.4A4.5 4.5 0 0 1 4.6 13ZM8.8 8.8L15.2 15.2");
/// Medicine, filled.
pub const PILL_SOLID: Icon = Icon::layers("Medicine, filled", &[Layer::solid("M4.6 13L13 4.6A4.5 4.5 0 0 1 19.4 11L11 19.4A4.5 4.5 0 0 1 4.6 13Z"), Layer::line("M4.6 13L13 4.6A4.5 4.5 0 0 1 19.4 11L11 19.4A4.5 4.5 0 0 1 4.6 13Z"), Layer::line("M8.8 8.8L15.2 15.2").width(1.8).cut()]);
/// Keep on top.
pub const PIN: Icon = Icon::line("Keep on top", "M14 3.5L20.5 10M15.5 5L11.64 8.86Q11 9.5 10.12 9.68L6.88 10.32C6.33 10.43 6.24 10.74 6.64 11.14L12.86 17.36C13.26 17.76 13.57 17.67 13.68 17.12L14.32 13.88Q14.5 13 15.14 12.36L19 8.5M9.5 14.5L4 20");
/// Keep on top, off.
pub const PIN_OFF: Icon = Icon::layers("Keep on top, off", &[Layer::line("M14 3.5L20.5 10M15.5 5L11.64 8.86Q11 9.5 10.12 9.68L6.88 10.32C6.33 10.43 6.24 10.74 6.64 11.14L12.86 17.36C13.26 17.76 13.57 17.67 13.68 17.12L14.32 13.88Q14.5 13 15.14 12.36L19 8.5M9.5 14.5L4 20"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Pick a color.
pub const PIPETTE: Icon = Icon::line("Pick a color", "M19.9 4.1A2.6 2.6 0 0 1 19.9 7.8L17 10.7L13.3 7L16.2 4.1A2.6 2.6 0 0 1 19.9 4.1ZM11.5 6L18 12.5M13.2 8.8L5.5 16.5L4 20L7.5 18.5L15.2 10.8");
/// Pizza.
pub const PIZZA: Icon = Icon::line("Pizza", "M11.32 20.19L3.68 7.61Q3 6.5 4.18 5.95Q12 2.55 19.82 5.95Q21 6.5 20.32 7.61L12.68 20.19C12.21 20.95 11.79 20.95 11.32 20.19ZM10 9.7H10.1M14.3 11H14.4M11.8 15H11.9");
/// Pizza, filled.
pub const PIZZA_SOLID: Icon = Icon::layers("Pizza, filled", &[Layer::solid("M11.32 20.19L3.68 7.61Q3 6.5 4.18 5.95Q12 2.55 19.82 5.95Q21 6.5 20.32 7.61L12.68 20.19C12.21 20.95 11.79 20.95 11.32 20.19Z"), Layer::line("M11.32 20.19L3.68 7.61Q3 6.5 4.18 5.95Q12 2.55 19.82 5.95Q21 6.5 20.32 7.61L12.68 20.19C12.21 20.95 11.79 20.95 11.32 20.19Z"), Layer::line("M10 9.7H10.1M14.3 11H14.4M11.8 15H11.9").width(1.8).cut()]);
/// Play.
pub const PLAY: Icon = Icon::solid("Play", "M9.77 3.88L19.43 9.72C22.01 11.28 22.01 12.72 19.43 14.28L9.77 20.12C7.32 21.6 6 20.85 6 18L6 6C6 3.15 7.32 2.4 9.77 3.88Z");
/// Play, outline.
pub const PLAY_LINE: Icon = Icon::line("Play, outline", "M9.99 4.69L18.69 9.95C21.01 11.35 21.01 12.65 18.69 14.05L9.99 19.31C7.79 20.64 6.6 19.97 6.6 17.4L6.6 6.6C6.6 4.04 7.79 3.36 9.99 4.69Z");
/// Playlist.
pub const PLAYLIST: Icon = Icon::line("Playlist", "M4 6H15M4 11H15M4 16H9M12 17.5A2.5 2.5 0 1 0 17 17.5A2.5 2.5 0 1 0 12 17.5ZM17 17.5V9.5L20.5 8.5");
/// Plug.
pub const PLUG: Icon = Icon::line("Plug", "M7.3 8L16.7 8Q17.5 8 17.5 8.8L17.5 11.5C17.5 14.54 15.04 17 12 17C8.96 17 6.5 14.54 6.5 11.5L6.5 8.8Q6.5 8 7.3 8ZM9.5 3V8M14.5 3V8M12 17V21");
/// Plug, off.
pub const PLUG_OFF: Icon = Icon::layers("Plug, off", &[Layer::line("M7.3 8L16.7 8Q17.5 8 17.5 8.8L17.5 11.5C17.5 14.54 15.04 17 12 17C8.96 17 6.5 14.54 6.5 11.5L6.5 8.8Q6.5 8 7.3 8ZM9.5 3V8M14.5 3V8M12 17V21"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Plug, filled.
pub const PLUG_SOLID: Icon = Icon::layers("Plug, filled", &[Layer::solid("M7.3 8L16.7 8Q17.5 8 17.5 8.8L17.5 11.5C17.5 14.54 15.04 17 12 17C8.96 17 6.5 14.54 6.5 11.5L6.5 8.8Q6.5 8 7.3 8Z"), Layer::line("M7.3 8L16.7 8Q17.5 8 17.5 8.8L17.5 11.5C17.5 14.54 15.04 17 12 17C8.96 17 6.5 14.54 6.5 11.5L6.5 8.8Q6.5 8 7.3 8Z"), Layer::line("M9.5 3V8M14.5 3V8M12 17V21")]);
/// Add.
pub const PLUS: Icon = Icon::line("Add", "M12 5V19M5 12H19");
/// Podcast.
pub const PODCAST: Icon = Icon::line("Podcast", "M10 10A2 2 0 1 0 14 10A2 2 0 1 0 10 10ZM7.5 14.5A6 6 0 1 1 16.5 14.5M6 18.3A9 9 0 1 1 18 18.3M12 14.8V20.5");
/// Podcast, filled.
pub const PODCAST_SOLID: Icon = Icon::layers("Podcast, filled", &[Layer::solid("M10 10A2 2 0 1 0 14 10A2 2 0 1 0 10 10Z"), Layer::line("M10 10A2 2 0 1 0 14 10A2 2 0 1 0 10 10Z"), Layer::line("M7.5 14.5A6 6 0 1 1 16.5 14.5M6 18.3A9 9 0 1 1 18 18.3M12 14.8V20.5")]);
/// Pointing hand.
pub const POINTING_HAND: Icon = Icon::line("Pointing hand", "M9 13V5A1.7 1.7 0 0 1 12.4 5V10L17.5 11Q19.8 11.5 19.5 14L18.8 18Q18.3 21 15.3 21H13Q10.8 21 9.5 19.2L5.8 14.5A1.7 1.7 0 0 1 8.3 12.2Z");
/// Pointing hand, filled.
pub const POINTING_HAND_SOLID: Icon = Icon::layers("Pointing hand, filled", &[Layer::solid("M9 13V5A1.7 1.7 0 0 1 12.4 5V10L17.5 11Q19.8 11.5 19.5 14L18.8 18Q18.3 21 15.3 21H13Q10.8 21 9.5 19.2L5.8 14.5A1.7 1.7 0 0 1 8.3 12.2Z"), Layer::line("M9 13V5A1.7 1.7 0 0 1 12.4 5V10L17.5 11Q19.8 11.5 19.5 14L18.8 18Q18.3 21 15.3 21H13Q10.8 21 9.5 19.2L5.8 14.5A1.7 1.7 0 0 1 8.3 12.2Z")]);
/// Pound.
pub const POUND: Icon = Icon::line("Pound", "M17 7.5Q16 4.3 12.8 4.3Q9 4.3 9 8.5V15Q9 18 6.5 19.5H17.5M6 12.5H14");
/// On and off.
pub const POWER: Icon = Icon::line("On and off", "M12 3V11.5M7 6.5A8 8 0 1 0 17 6.5");
/// On and off, off.
pub const POWER_OFF: Icon = Icon::layers("On and off, off", &[Layer::line("M12 3V11.5M7 6.5A8 8 0 1 0 17 6.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Print.
pub const PRINT: Icon = Icon::line("Print", "M7 8.5V3.5H17V8.5M7 17.5H5Q3 17.5 3 15.5V10.5Q3 8.5 5 8.5H19Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5H17M7 14H17V20.5H7ZM17.3 11.3H17.4");
/// Print, off.
pub const PRINT_OFF: Icon = Icon::layers("Print, off", &[Layer::line("M7 8.5V3.5H17V8.5M7 17.5H5Q3 17.5 3 15.5V10.5Q3 8.5 5 8.5H19Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5H17M7 14H17V20.5H7ZM17.3 11.3H17.4"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Print, filled.
pub const PRINT_SOLID: Icon = Icon::layers("Print, filled", &[Layer::solid("M7 17.5H5Q3 17.5 3 15.5V10.5Q3 8.5 5 8.5H19Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5H17"), Layer::line("M7 17.5H5Q3 17.5 3 15.5V10.5Q3 8.5 5 8.5H19Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5H17"), Layer::line("M17.3 11.3H17.4").width(1.8).cut(), Layer::line("M7 14H17V20.5H7Z").width(4.6).cut(), Layer::line("M7 8.5V3.5H17V8.5M7 14H17V20.5H7Z")]);
/// Processor.
pub const PROCESSOR: Icon = Icon::line("Processor", "M8 6H16Q18 6 18 8V16Q18 18 16 18H8Q6 18 6 16V8Q6 6 8 6ZM10 10H14V14H10ZM9.5 2.8V6M14.5 2.8V6M9.5 18V21.2M14.5 18V21.2M2.8 9.5H6M2.8 14.5H6M18 9.5H21.2M18 14.5H21.2");
/// Processor, filled.
pub const PROCESSOR_SOLID: Icon = Icon::layers("Processor, filled", &[Layer::solid("M8 6H16Q18 6 18 8V16Q18 18 16 18H8Q6 18 6 16V8Q6 6 8 6Z"), Layer::line("M8 6H16Q18 6 18 8V16Q18 18 16 18H8Q6 18 6 16V8Q6 6 8 6Z"), Layer::line("M10 10H14V14H10Z").width(1.8).cut(), Layer::line("M9.5 2.8V6M14.5 2.8V6M9.5 18V21.2M14.5 18V21.2M2.8 9.5H6M2.8 14.5H6M18 9.5H21.2M18 14.5H21.2")]);
/// Activity.
pub const PULSE: Icon = Icon::line("Activity", "M3 12H7L9.5 5L14 19L16.5 12H21");
/// QR code.
pub const QR_CODE: Icon = Icon::line("QR code", "M4.5 3.5H9Q10 3.5 10 4.5V9Q10 10 9 10H4.5Q3.5 10 3.5 9V4.5Q3.5 3.5 4.5 3.5ZM15 3.5H19.5Q20.5 3.5 20.5 4.5V9Q20.5 10 19.5 10H15Q14 10 14 9V4.5Q14 3.5 15 3.5ZM4.5 14H9Q10 14 10 15V19.5Q10 20.5 9 20.5H4.5Q3.5 20.5 3.5 19.5V15Q3.5 14 4.5 14ZM14 14H14.1M20.5 14V17M14 17.5V20.5H17M20.5 20.5H20.6M17.3 17.3H17.4");
/// Quote.
pub const QUOTE: Icon = Icon::line("Quote", "M10 7Q5 8.5 5 13.5V16.5H10V11.5H5.3M20 7Q15 8.5 15 13.5V16.5H20V11.5H15.3");
/// Radio.
pub const RADIO: Icon = Icon::line("Radio", "M5 8.5H19Q21 8.5 21 10.5V18Q21 20 19 20H5Q3 20 3 18V10.5Q3 8.5 5 8.5ZM6 8.5L17 3.5M5.7 14.2A2.3 2.3 0 1 0 10.3 14.2A2.3 2.3 0 1 0 5.7 14.2ZM14 12.5H17.5M14 16H17.5");
/// Radio, filled.
pub const RADIO_SOLID: Icon = Icon::layers("Radio, filled", &[Layer::solid("M5 8.5H19Q21 8.5 21 10.5V18Q21 20 19 20H5Q3 20 3 18V10.5Q3 8.5 5 8.5Z"), Layer::line("M5 8.5H19Q21 8.5 21 10.5V18Q21 20 19 20H5Q3 20 3 18V10.5Q3 8.5 5 8.5Z"), Layer::line("M5.7 14.2A2.3 2.3 0 1 0 10.3 14.2A2.3 2.3 0 1 0 5.7 14.2ZM14 12.5H17.5M14 16H17.5").width(1.8).cut(), Layer::line("M6 8.5L17 3.5")]);
/// Rainbow.
pub const RAINBOW: Icon = Icon::line("Rainbow", "M3 18V15A9 9 0 0 1 21 15V18M6.8 18V15A5.2 5.2 0 0 1 17.2 15V18M10.5 18V15A1.5 1.5 0 0 1 13.5 15V18");
/// Receipt.
pub const RECEIPT: Icon = Icon::line("Receipt", "M6.08 3.39L7.12 4.11Q7.7 4.5 8.27 4.09L9.23 3.41Q9.8 3 10.38 3.39L11.42 4.11Q12 4.5 12.58 4.11L13.62 3.39Q14.2 3 14.77 3.41L15.73 4.09Q16.3 4.5 16.88 4.11L17.92 3.39C18.28 3.15 18.5 3.27 18.5 3.7L18.5 20.3C18.5 20.73 18.28 20.85 17.92 20.61L16.88 19.89Q16.3 19.5 15.73 19.91L14.77 20.59Q14.2 21 13.62 20.61L12.58 19.89Q12 19.5 11.42 19.89L10.38 20.61Q9.8 21 9.23 20.59L8.27 19.91Q7.7 19.5 7.12 19.89L6.08 20.61C5.72 20.85 5.5 20.73 5.5 20.3L5.5 3.7C5.5 3.27 5.72 3.15 6.08 3.39ZM9 9H15M9 13H15");
/// Receipt, filled.
pub const RECEIPT_SOLID: Icon = Icon::layers("Receipt, filled", &[Layer::solid("M6.08 3.39L7.12 4.11Q7.7 4.5 8.27 4.09L9.23 3.41Q9.8 3 10.38 3.39L11.42 4.11Q12 4.5 12.58 4.11L13.62 3.39Q14.2 3 14.77 3.41L15.73 4.09Q16.3 4.5 16.88 4.11L17.92 3.39C18.28 3.15 18.5 3.27 18.5 3.7L18.5 20.3C18.5 20.73 18.28 20.85 17.92 20.61L16.88 19.89Q16.3 19.5 15.73 19.91L14.77 20.59Q14.2 21 13.62 20.61L12.58 19.89Q12 19.5 11.42 19.89L10.38 20.61Q9.8 21 9.23 20.59L8.27 19.91Q7.7 19.5 7.12 19.89L6.08 20.61C5.72 20.85 5.5 20.73 5.5 20.3L5.5 3.7C5.5 3.27 5.72 3.15 6.08 3.39Z"), Layer::line("M6.08 3.39L7.12 4.11Q7.7 4.5 8.27 4.09L9.23 3.41Q9.8 3 10.38 3.39L11.42 4.11Q12 4.5 12.58 4.11L13.62 3.39Q14.2 3 14.77 3.41L15.73 4.09Q16.3 4.5 16.88 4.11L17.92 3.39C18.28 3.15 18.5 3.27 18.5 3.7L18.5 20.3C18.5 20.73 18.28 20.85 17.92 20.61L16.88 19.89Q16.3 19.5 15.73 19.91L14.77 20.59Q14.2 21 13.62 20.61L12.58 19.89Q12 19.5 11.42 19.89L10.38 20.61Q9.8 21 9.23 20.59L8.27 19.91Q7.7 19.5 7.12 19.89L6.08 20.61C5.72 20.85 5.5 20.73 5.5 20.3L5.5 3.7C5.5 3.27 5.72 3.15 6.08 3.39Z"), Layer::line("M9 9H15M9 13H15").width(1.8).cut()]);
/// Record.
pub const RECORD: Icon = Icon::line("Record", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12Z");
/// Record, filled.
pub const RECORD_SOLID: Icon = Icon::layers("Record, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12Z").width(1.8).cut()]);
/// Redo.
pub const REDO: Icon = Icon::line("Redo", "M16 4.5L20.5 9L16 13.5M20.5 9H9.5A5.5 5.5 0 0 0 9.5 20H15.5");
/// Refresh.
pub const REFRESH: Icon = Icon::line("Refresh", "M19.5 12A7.5 7.5 0 1 1 17 6.4L19.5 8.8M19.5 4V8.8H14.7");
/// Remote control.
pub const REMOTE: Icon = Icon::line("Remote control", "M10 2.8H14Q16 2.8 16 4.8V19.2Q16 21.2 14 21.2H10Q8 21.2 8 19.2V4.8Q8 2.8 10 2.8ZM12 6.8H12.1M12 10.5V14");
/// Remote control, filled.
pub const REMOTE_SOLID: Icon = Icon::layers("Remote control, filled", &[Layer::solid("M10 2.8H14Q16 2.8 16 4.8V19.2Q16 21.2 14 21.2H10Q8 21.2 8 19.2V4.8Q8 2.8 10 2.8Z"), Layer::line("M10 2.8H14Q16 2.8 16 4.8V19.2Q16 21.2 14 21.2H10Q8 21.2 8 19.2V4.8Q8 2.8 10 2.8Z"), Layer::line("M12 6.8H12.1M12 10.5V14").width(1.8).cut()]);
/// Repeat.
pub const REPEAT: Icon = Icon::line("Repeat", "M17 2.8L20.5 6.3L17 9.8M20.5 6.3H7.5Q3.5 6.3 3.5 10.3V11.5M7 21.2L3.5 17.7L7 14.2M3.5 17.7H16.5Q20.5 17.7 20.5 13.7V12.5");
/// Reply.
pub const REPLY: Icon = Icon::line("Reply", "M9 6L4 11L9 16M4 11H14Q20 11 20 18");
/// Reply to all.
pub const REPLY_ALL: Icon = Icon::line("Reply to all", "M13 6L8 11L13 16M8 11H15Q20.5 11 20.5 18M7.5 6L2.5 11L7.5 16");
/// Restaurant.
pub const RESTAURANT: Icon = Icon::line("Restaurant", "M7 3V21M4 3V7.5Q4 10.5 7 10.5T10 7.5V3M17 21V3.2Q13.5 5 13.5 10.5Q13.5 13 17 13");
/// Restaurant, off.
pub const RESTAURANT_OFF: Icon = Icon::layers("Restaurant, off", &[Layer::line("M7 3V21M4 3V7.5Q4 10.5 7 10.5T10 7.5V3M17 21V3.2Q13.5 5 13.5 10.5Q13.5 13 17 13"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Robot.
pub const ROBOT: Icon = Icon::line("Robot", "M7 8H17Q19.5 8 19.5 10.5V17Q19.5 19.5 17 19.5H7Q4.5 19.5 4.5 17V10.5Q4.5 8 7 8ZM12 8V4M2.3 12V15.5M21.7 12V15.5M9 12.3H9.1M15 12.3H15.1M9.5 16H14.5");
/// Robot, off.
pub const ROBOT_OFF: Icon = Icon::layers("Robot, off", &[Layer::line("M7 8H17Q19.5 8 19.5 10.5V17Q19.5 19.5 17 19.5H7Q4.5 19.5 4.5 17V10.5Q4.5 8 7 8ZM12 8V4M2.3 12V15.5M21.7 12V15.5M9 12.3H9.1M15 12.3H15.1M9.5 16H14.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Robot, filled.
pub const ROBOT_SOLID: Icon = Icon::layers("Robot, filled", &[Layer::solid("M7 8H17Q19.5 8 19.5 10.5V17Q19.5 19.5 17 19.5H7Q4.5 19.5 4.5 17V10.5Q4.5 8 7 8Z"), Layer::line("M7 8H17Q19.5 8 19.5 10.5V17Q19.5 19.5 17 19.5H7Q4.5 19.5 4.5 17V10.5Q4.5 8 7 8Z"), Layer::line("M9 12.3H9.1M15 12.3H15.1M9.5 16H14.5").width(1.8).cut(), Layer::line("M12 8V4M2.3 12V15.5M21.7 12V15.5")]);
/// Launch.
pub const ROCKET: Icon = Icon::line("Launch", "M12.63 2.99Q17.18 6.76 16.58 13.7Q16.5 14.5 16 15.12L15 16.38Q14.5 17 13.7 17L10.3 17Q9.5 17 9 16.38L8 15.12Q7.5 14.5 7.42 13.7Q6.82 6.76 11.37 2.99Q12 2.5 12.63 2.99ZM10.3 9.5A1.7 1.7 0 1 0 13.7 9.5A1.7 1.7 0 1 0 10.3 9.5ZM7.3 12L4.5 15V18.5L8.5 16.5M16.7 12L19.5 15V18.5L15.5 16.5M12 19.8V21.3");
/// Launch, filled.
pub const ROCKET_SOLID: Icon = Icon::layers("Launch, filled", &[Layer::solid("M12.63 2.99Q17.18 6.76 16.58 13.7Q16.5 14.5 16 15.12L15 16.38Q14.5 17 13.7 17L10.3 17Q9.5 17 9 16.38L8 15.12Q7.5 14.5 7.42 13.7Q6.82 6.76 11.37 2.99Q12 2.5 12.63 2.99Z"), Layer::line("M12.63 2.99Q17.18 6.76 16.58 13.7Q16.5 14.5 16 15.12L15 16.38Q14.5 17 13.7 17L10.3 17Q9.5 17 9 16.38L8 15.12Q7.5 14.5 7.42 13.7Q6.82 6.76 11.37 2.99Q12 2.5 12.63 2.99Z"), Layer::line("M10.3 9.5A1.7 1.7 0 1 0 13.7 9.5A1.7 1.7 0 1 0 10.3 9.5Z").width(1.8).cut(), Layer::line("M7.3 12L4.5 15V18.5L8.5 16.5M16.7 12L19.5 15V18.5L15.5 16.5M12 19.8V21.3")]);
/// Rotate left.
pub const ROTATE_LEFT: Icon = Icon::line("Rotate left", "M4.5 12A7.5 7.5 0 1 0 7 6.4L4.5 8.8M4.5 4V8.8H9.3");
/// Route.
pub const ROUTE: Icon = Icon::line("Route", "M3.5 18A2.5 2.5 0 1 0 8.5 18A2.5 2.5 0 1 0 3.5 18ZM15.5 6A2.5 2.5 0 1 0 20.5 6A2.5 2.5 0 1 0 15.5 6ZM8.5 18H14.5A3 3 0 0 0 14.5 12H9.5A3 3 0 0 1 9.5 6H15.5");
/// Route, filled.
pub const ROUTE_SOLID: Icon = Icon::layers("Route, filled", &[Layer::solid("M3.5 18A2.5 2.5 0 1 0 8.5 18A2.5 2.5 0 1 0 3.5 18ZM15.5 6A2.5 2.5 0 1 0 20.5 6A2.5 2.5 0 1 0 15.5 6Z"), Layer::line("M3.5 18A2.5 2.5 0 1 0 8.5 18A2.5 2.5 0 1 0 3.5 18ZM15.5 6A2.5 2.5 0 1 0 20.5 6A2.5 2.5 0 1 0 15.5 6Z"), Layer::line("M8.5 18H14.5A3 3 0 0 0 14.5 12H9.5A3 3 0 0 1 9.5 6H15.5")]);
/// Router.
pub const ROUTER: Icon = Icon::line("Router", "M5 13H19Q21 13 21 15V18Q21 20 19 20H5Q3 20 3 18V15Q3 13 5 13ZM7 16.5H7.1M10.5 16.5H10.6M17 13V9.5M13.8 7.3A4.5 4.5 0 0 1 20.2 7.3");
/// Router, off.
pub const ROUTER_OFF: Icon = Icon::layers("Router, off", &[Layer::line("M5 13H19Q21 13 21 15V18Q21 20 19 20H5Q3 20 3 18V15Q3 13 5 13ZM7 16.5H7.1M10.5 16.5H10.6M17 13V9.5M13.8 7.3A4.5 4.5 0 0 1 20.2 7.3"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Router, filled.
pub const ROUTER_SOLID: Icon = Icon::layers("Router, filled", &[Layer::solid("M5 13H19Q21 13 21 15V18Q21 20 19 20H5Q3 20 3 18V15Q3 13 5 13Z"), Layer::line("M5 13H19Q21 13 21 15V18Q21 20 19 20H5Q3 20 3 18V15Q3 13 5 13Z"), Layer::line("M7 16.5H7.1M10.5 16.5H10.6").width(1.8).cut(), Layer::line("M17 13V9.5M13.8 7.3A4.5 4.5 0 0 1 20.2 7.3")]);
/// Rows.
pub const ROWS: Icon = Icon::line("Rows", "M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM3 12H21");
/// Rows, filled.
pub const ROWS_SOLID: Icon = Icon::layers("Rows, filled", &[Layer::solid("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M3 12H21").width(1.8).cut()]);
/// Feed.
pub const RSS: Icon = Icon::line("Feed", "M5 11A8 8 0 0 1 13 19M5 5A14 14 0 0 1 19 19M5.8 18.2H5.9");
/// Ruler.
pub const RULER: Icon = Icon::line("Ruler", "M3.79 14.01L14.01 3.79Q15 2.8 15.99 3.79L20.21 8.01Q21.2 9 20.21 9.99L9.99 20.21Q9 21.2 8.01 20.21L3.79 15.99Q2.8 15 3.79 14.01ZM7.2 10.8L9.5 13.1M10.6 7.4L13.6 10.4M14 4L16.3 6.3");
/// Ruler, filled.
pub const RULER_SOLID: Icon = Icon::layers("Ruler, filled", &[Layer::solid("M3.79 14.01L14.01 3.79Q15 2.8 15.99 3.79L20.21 8.01Q21.2 9 20.21 9.99L9.99 20.21Q9 21.2 8.01 20.21L3.79 15.99Q2.8 15 3.79 14.01Z"), Layer::line("M3.79 14.01L14.01 3.79Q15 2.8 15.99 3.79L20.21 8.01Q21.2 9 20.21 9.99L9.99 20.21Q9 21.2 8.01 20.21L3.79 15.99Q2.8 15 3.79 14.01Z"), Layer::line("M7.2 10.8L9.5 13.1M10.6 7.4L13.6 10.4M14 4L16.3 6.3").width(1.8).cut()]);
/// Sad.
pub const SAD: Icon = Icon::line("Sad", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8 16.2Q12 12.7 16 16.2M9 9.5H9.1M15 9.5H15.1");
/// Sad, filled.
pub const SAD_SOLID: Icon = Icon::layers("Sad, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8 16.2Q12 12.7 16 16.2M9 9.5H9.1M15 9.5H15.1").width(1.8).cut()]);
/// Safe.
pub const SAFE: Icon = Icon::line("Safe", "M5.5 3.5H18.5Q20.5 3.5 20.5 5.5V17Q20.5 19 18.5 19H5.5Q3.5 19 3.5 17V5.5Q3.5 3.5 5.5 3.5ZM8.8 11.3A3.2 3.2 0 1 0 15.2 11.3A3.2 3.2 0 1 0 8.8 11.3ZM7 19V21M17 19V21");
/// Safe, filled.
pub const SAFE_SOLID: Icon = Icon::layers("Safe, filled", &[Layer::solid("M5.5 3.5H18.5Q20.5 3.5 20.5 5.5V17Q20.5 19 18.5 19H5.5Q3.5 19 3.5 17V5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M5.5 3.5H18.5Q20.5 3.5 20.5 5.5V17Q20.5 19 18.5 19H5.5Q3.5 19 3.5 17V5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M8.8 11.3A3.2 3.2 0 1 0 15.2 11.3A3.2 3.2 0 1 0 8.8 11.3Z").width(1.8).cut(), Layer::line("M7 19V21M17 19V21")]);
/// Save.
pub const SAVE: Icon = Icon::line("Save", "M5.5 3.5H15.5L20.5 8.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5V5.5Q3.5 3.5 5.5 3.5ZM7.5 20.5V14Q7.5 13 8.5 13H15.5Q16.5 13 16.5 14V20.5M8 3.5V8H14");
/// Save, filled.
pub const SAVE_SOLID: Icon = Icon::layers("Save, filled", &[Layer::solid("M5.5 3.5H15.5L20.5 8.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5V5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M5.5 3.5H15.5L20.5 8.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5V5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M7.5 20.5V14Q7.5 13 8.5 13H15.5Q16.5 13 16.5 14V20.5M8 3.5V8H14").width(1.8).cut()]);
/// Scan.
pub const SCAN: Icon = Icon::line("Scan", "M4 8V6Q4 4 6 4H8M16 4H18Q20 4 20 6V8M20 16V18Q20 20 18 20H16M8 20H6Q4 20 4 18V16M3.5 12H20.5");
/// Scatter chart.
pub const SCATTER_CHART: Icon = Icon::line("Scatter chart", "M3.5 3.5V18.5Q3.5 20.5 5.5 20.5H20.5M8.5 15H8.6M11 9.5H11.1M15 13H15.1M18.5 7H18.6");
/// Memory card.
pub const SD_CARD: Icon = Icon::line("Memory card", "M7 3L13.1 3Q14 3 14.64 3.64L18.36 7.36Q19 8 19 8.9L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM9 6.5V9M12.5 6.5V9");
/// Memory card, filled.
pub const SD_CARD_SOLID: Icon = Icon::layers("Memory card, filled", &[Layer::solid("M7 3L13.1 3Q14 3 14.64 3.64L18.36 7.36Q19 8 19 8.9L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3Z"), Layer::line("M7 3L13.1 3Q14 3 14.64 3.64L18.36 7.36Q19 8 19 8.9L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3Z"), Layer::line("M9 6.5V9M12.5 6.5V9").width(1.8).cut()]);
/// Search.
pub const SEARCH: Icon = Icon::line("Search", "M4 10.5A6.5 6.5 0 1 0 17 10.5A6.5 6.5 0 1 0 4 10.5ZM15.4 15.4L20.5 20.5");
/// Send.
pub const SEND: Icon = Icon::line("Send", "M20.12 5.45L15.38 18.55C14.91 19.87 13.93 19.94 13.28 18.71L11.72 15.79Q10.5 13.5 8.21 12.28L5.29 10.72C4.06 10.07 4.13 9.09 5.45 8.62L18.55 3.88C19.93 3.39 20.61 4.07 20.12 5.45ZM10.5 13.5L19.6 4.4");
/// Send, filled.
pub const SEND_SOLID: Icon = Icon::layers("Send, filled", &[Layer::solid("M20.12 5.45L15.38 18.55C14.91 19.87 13.93 19.94 13.28 18.71L11.72 15.79Q10.5 13.5 8.21 12.28L5.29 10.72C4.06 10.07 4.13 9.09 5.45 8.62L18.55 3.88C19.93 3.39 20.61 4.07 20.12 5.45Z"), Layer::line("M20.12 5.45L15.38 18.55C14.91 19.87 13.93 19.94 13.28 18.71L11.72 15.79Q10.5 13.5 8.21 12.28L5.29 10.72C4.06 10.07 4.13 9.09 5.45 8.62L18.55 3.88C19.93 3.39 20.61 4.07 20.12 5.45Z"), Layer::line("M10.5 13.5L19.6 4.4").width(1.8).cut()]);
/// Server.
pub const SERVER: Icon = Icon::line("Server", "M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM5.5 13H18.5Q20.5 13 20.5 15V18Q20.5 20 18.5 20H5.5Q3.5 20 3.5 18V15Q3.5 13 5.5 13ZM7 7.5H7.1M7 16.5H7.1M11 7.5H17M11 16.5H17");
/// Server, problem.
pub const SERVER_ALERT: Icon = Icon::layers("Server, problem", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM7 7.5H7.1M11 7.5H17M11.3 13H5.5Q3.5 13 3.5 15V18Q3.5 20 5.5 20H11.3M7 16.5H7.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Server, done.
pub const SERVER_CHECK: Icon = Icon::layers("Server, done", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM7 7.5H7.1M11 7.5H17M11.3 13H5.5Q3.5 13 3.5 15V18Q3.5 20 5.5 20H11.3M7 16.5H7.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Server, later.
pub const SERVER_CLOCK: Icon = Icon::layers("Server, later", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM7 7.5H7.1M11 7.5H17M11.3 13H5.5Q3.5 13 3.5 15V18Q3.5 20 5.5 20H11.3M7 16.5H7.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Server, discard.
pub const SERVER_CLOSE: Icon = Icon::layers("Server, discard", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM7 7.5H7.1M11 7.5H17M11.3 13H5.5Q3.5 13 3.5 15V18Q3.5 20 5.5 20H11.3M7 16.5H7.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Server, download.
pub const SERVER_DOWNLOAD: Icon = Icon::layers("Server, download", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM7 7.5H7.1M11 7.5H17M11.3 13H5.5Q3.5 13 3.5 15V18Q3.5 20 5.5 20H11.3M7 16.5H7.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Server, remove.
pub const SERVER_MINUS: Icon = Icon::layers("Server, remove", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM7 7.5H7.1M11 7.5H17M11.3 13H5.5Q3.5 13 3.5 15V18Q3.5 20 5.5 20H11.3M7 16.5H7.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Server, off.
pub const SERVER_OFF: Icon = Icon::layers("Server, off", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM5.5 13H18.5Q20.5 13 20.5 15V18Q20.5 20 18.5 20H5.5Q3.5 20 3.5 18V15Q3.5 13 5.5 13ZM7 7.5H7.1M7 16.5H7.1M11 7.5H17M11 16.5H17"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Server, add.
pub const SERVER_PLUS: Icon = Icon::layers("Server, add", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM7 7.5H7.1M11 7.5H17M11.3 13H5.5Q3.5 13 3.5 15V18Q3.5 20 5.5 20H11.3M7 16.5H7.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Server, search.
pub const SERVER_SEARCH: Icon = Icon::layers("Server, search", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM7 7.5H7.1M11 7.5H17M11.3 13H5.5Q3.5 13 3.5 15V18Q3.5 20 5.5 20H11.3M7 16.5H7.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Server, share.
pub const SERVER_SHARE: Icon = Icon::layers("Server, share", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM7 7.5H7.1M11 7.5H17M11.3 13H5.5Q3.5 13 3.5 15V18Q3.5 20 5.5 20H11.3M7 16.5H7.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Server, filled.
pub const SERVER_SOLID: Icon = Icon::layers("Server, filled", &[Layer::solid("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM5.5 13H18.5Q20.5 13 20.5 15V18Q20.5 20 18.5 20H5.5Q3.5 20 3.5 18V15Q3.5 13 5.5 13Z"), Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM5.5 13H18.5Q20.5 13 20.5 15V18Q20.5 20 18.5 20H5.5Q3.5 20 3.5 18V15Q3.5 13 5.5 13Z"), Layer::line("M7 7.5H7.1M7 16.5H7.1M11 7.5H17M11 16.5H17").width(1.8).cut()]);
/// Server, upload.
pub const SERVER_UPLOAD: Icon = Icon::layers("Server, upload", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM7 7.5H7.1M11 7.5H17M11.3 13H5.5Q3.5 13 3.5 15V18Q3.5 20 5.5 20H11.3M7 16.5H7.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Shapes.
pub const SHAPES: Icon = Icon::line("Shapes", "M12.65 4.01L15.85 8.99C16.26 9.63 16.06 10 15.3 10L8.7 10C7.94 10 7.74 9.63 8.15 8.99L11.35 4.01Q12 3 12.65 4.01ZM4.8 14H8.7Q10 14 10 15.3V19.2Q10 20.5 8.7 20.5H4.8Q3.5 20.5 3.5 19.2V15.3Q3.5 14 4.8 14ZM13.6 17.3A3.4 3.4 0 1 0 20.4 17.3A3.4 3.4 0 1 0 13.6 17.3Z");
/// Shapes, filled.
pub const SHAPES_SOLID: Icon = Icon::layers("Shapes, filled", &[Layer::solid("M12.65 4.01L15.85 8.99C16.26 9.63 16.06 10 15.3 10L8.7 10C7.94 10 7.74 9.63 8.15 8.99L11.35 4.01Q12 3 12.65 4.01ZM4.8 14H8.7Q10 14 10 15.3V19.2Q10 20.5 8.7 20.5H4.8Q3.5 20.5 3.5 19.2V15.3Q3.5 14 4.8 14ZM13.6 17.3A3.4 3.4 0 1 0 20.4 17.3A3.4 3.4 0 1 0 13.6 17.3Z"), Layer::line("M12.65 4.01L15.85 8.99C16.26 9.63 16.06 10 15.3 10L8.7 10C7.94 10 7.74 9.63 8.15 8.99L11.35 4.01Q12 3 12.65 4.01ZM4.8 14H8.7Q10 14 10 15.3V19.2Q10 20.5 8.7 20.5H4.8Q3.5 20.5 3.5 19.2V15.3Q3.5 14 4.8 14ZM13.6 17.3A3.4 3.4 0 1 0 20.4 17.3A3.4 3.4 0 1 0 13.6 17.3Z")]);
/// Share.
pub const SHARE: Icon = Icon::line("Share", "M12 15V3.5M8 7L12 3.5L16 7M8.5 10.5H7Q5 10.5 5 12.5V18.5Q5 20.5 7 20.5H17Q19 20.5 19 18.5V12.5Q19 10.5 17 10.5H15.5");
/// Protection.
pub const SHIELD: Icon = Icon::line("Protection", "M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56ZM8.8 11.8L10.1 13.1Q11.2 14.2 12.25 13.05L15.4 9.6");
/// Not protected.
pub const SHIELD_ALERT: Icon = Icon::line("Not protected", "M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56ZM12 8V12.5M12 16H12.1");
/// Not protected, filled.
pub const SHIELD_ALERT_SOLID: Icon = Icon::layers("Not protected, filled", &[Layer::solid("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::line("M12 8V12.5M12 16H12.1").width(1.8).cut()]);
/// Shield.
pub const SHIELD_BLANK: Icon = Icon::line("Shield", "M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z");
/// Shield, filled.
pub const SHIELD_BLANK_SOLID: Icon = Icon::layers("Shield, filled", &[Layer::solid("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z")]);
/// Shield, done.
pub const SHIELD_CHECK: Icon = Icon::layers("Shield, done", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Shield, later.
pub const SHIELD_CLOCK: Icon = Icon::layers("Shield, later", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Shield, discard.
pub const SHIELD_CLOSE: Icon = Icon::layers("Shield, discard", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Shield, download.
pub const SHIELD_DOWNLOAD: Icon = Icon::layers("Shield, download", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Shield, remove.
pub const SHIELD_MINUS: Icon = Icon::layers("Shield, remove", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Shield, off.
pub const SHIELD_OFF: Icon = Icon::layers("Shield, off", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Shield, add.
pub const SHIELD_PLUS: Icon = Icon::layers("Shield, add", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Shield, search.
pub const SHIELD_SEARCH: Icon = Icon::layers("Shield, search", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Shield, share.
pub const SHIELD_SHARE: Icon = Icon::layers("Shield, share", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Protection, filled.
pub const SHIELD_SOLID: Icon = Icon::layers("Protection, filled", &[Layer::solid("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::line("M8.8 11.8L10.1 13.1Q11.2 14.2 12.25 13.05L15.4 9.6").width(1.8).cut()]);
/// Shield, upload.
pub const SHIELD_UPLOAD: Icon = Icon::layers("Shield, upload", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Ship.
pub const SHIP: Icon = Icon::line("Ship", "M4.14 12.62L10.86 10.38Q12 10 13.14 10.38L19.86 12.62Q21 13 20.5 14.09L18.5 18.41Q18 19.5 16.8 19.5L7.2 19.5Q6 19.5 5.5 18.41L3.5 14.09Q3 13 4.14 12.62ZM6.5 11.5V7H17.5V11.5M12 7V3.5");
/// Ship, filled.
pub const SHIP_SOLID: Icon = Icon::layers("Ship, filled", &[Layer::solid("M4.14 12.62L10.86 10.38Q12 10 13.14 10.38L19.86 12.62Q21 13 20.5 14.09L18.5 18.41Q18 19.5 16.8 19.5L7.2 19.5Q6 19.5 5.5 18.41L3.5 14.09Q3 13 4.14 12.62Z"), Layer::line("M4.14 12.62L10.86 10.38Q12 10 13.14 10.38L19.86 12.62Q21 13 20.5 14.09L18.5 18.41Q18 19.5 16.8 19.5L7.2 19.5Q6 19.5 5.5 18.41L3.5 14.09Q3 13 4.14 12.62Z"), Layer::line("M6.5 11.5V7H17.5V11.5M12 7V3.5")]);
/// Clothes.
pub const SHIRT: Icon = Icon::line("Clothes", "M9.32 4.23Q12 6.27 14.68 4.23Q15.5 3.5 16.44 4.07L20.36 6.43Q21.3 7 20.75 7.95L19.28 10.48Q18.8 11.3 17.97 10.84L17.83 10.76C17.27 10.45 17 10.61 17 11.25L17 19.4Q17 20.5 15.9 20.5L8.1 20.5Q7 20.5 7 19.4L7 11.25C7 10.61 6.73 10.45 6.17 10.76L6.03 10.84Q5.2 11.3 4.72 10.48L3.25 7.95Q2.7 7 3.64 6.43L7.56 4.07Q8.5 3.5 9.32 4.23Z");
/// Clothes, filled.
pub const SHIRT_SOLID: Icon = Icon::layers("Clothes, filled", &[Layer::solid("M9.32 4.23Q12 6.27 14.68 4.23Q15.5 3.5 16.44 4.07L20.36 6.43Q21.3 7 20.75 7.95L19.28 10.48Q18.8 11.3 17.97 10.84L17.83 10.76C17.27 10.45 17 10.61 17 11.25L17 19.4Q17 20.5 15.9 20.5L8.1 20.5Q7 20.5 7 19.4L7 11.25C7 10.61 6.73 10.45 6.17 10.76L6.03 10.84Q5.2 11.3 4.72 10.48L3.25 7.95Q2.7 7 3.64 6.43L7.56 4.07Q8.5 3.5 9.32 4.23Z"), Layer::line("M9.32 4.23Q12 6.27 14.68 4.23Q15.5 3.5 16.44 4.07L20.36 6.43Q21.3 7 20.75 7.95L19.28 10.48Q18.8 11.3 17.97 10.84L17.83 10.76C17.27 10.45 17 10.61 17 11.25L17 19.4Q17 20.5 15.9 20.5L8.1 20.5Q7 20.5 7 19.4L7 11.25C7 10.61 6.73 10.45 6.17 10.76L6.03 10.84Q5.2 11.3 4.72 10.48L3.25 7.95Q2.7 7 3.64 6.43L7.56 4.07Q8.5 3.5 9.32 4.23Z")]);
/// Shuffle.
pub const SHUFFLE: Icon = Icon::line("Shuffle", "M3.5 6.5H6.5Q8.5 6.5 9.7 8.3L14.3 15.7Q15.5 17.5 17.5 17.5H20.5M3.5 17.5H6.5Q8.5 17.5 9.7 15.7M14.3 8.3Q15.5 6.5 17.5 6.5H20.5M18 4L20.5 6.5L18 9M18 15L20.5 17.5L18 20");
/// Sidebar.
pub const SIDEBAR: Icon = Icon::line("Sidebar", "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM9.5 4.5V19.5");
/// Right sidebar.
pub const SIDEBAR_RIGHT: Icon = Icon::line("Right sidebar", "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM14.5 4.5V19.5");
/// Right sidebar, filled.
pub const SIDEBAR_RIGHT_SOLID: Icon = Icon::layers("Right sidebar, filled", &[Layer::solid("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M14.5 4.5V19.5").width(1.8).cut()]);
/// Sidebar, filled.
pub const SIDEBAR_SOLID: Icon = Icon::layers("Sidebar, filled", &[Layer::solid("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M9.5 4.5V19.5").width(1.8).cut()]);
/// Sum.
pub const SIGMA: Icon = Icon::line("Sum", "M17.5 7V4.5H6L12.5 12L6 19.5H17.5V17");
/// Sign in.
pub const SIGN_IN: Icon = Icon::line("Sign in", "M14 4H17.5Q19.5 4 19.5 6V18Q19.5 20 17.5 20H14M3.5 12H14M10 7.5L14.5 12L10 16.5");
/// Sign out.
pub const SIGN_OUT: Icon = Icon::line("Sign out", "M10 4H6.5Q4.5 4 4.5 6V18Q4.5 20 6.5 20H10M10 12H20M16 7.5L20.5 12L16 16.5");
/// Signal.
pub const SIGNAL: Icon = Icon::line("Signal", "M4 19V16M9.3 19V12.5M14.6 19V9M20 19V5");
/// Signature.
pub const SIGNATURE: Icon = Icon::line("Signature", "M3 16Q8 3 9.5 5.5Q11 8.5 6.5 15Q10 11.5 11 13T13 14.5Q14.5 12.5 15.5 13.5T20.5 13.5M4 20H20");
/// Signpost.
pub const SIGNPOST: Icon = Icon::line("Signpost", "M12 3V21M12.6 4.5L17.4 4.5Q18 4.5 18.42 4.92L20.08 6.58Q20.5 7 20.08 7.42L18.42 9.08Q18 9.5 17.4 9.5L12.6 9.5Q12 9.5 12 8.9L12 5.1Q12 4.5 12.6 4.5ZM11.4 11.5L6.6 11.5Q6 11.5 5.58 11.92L3.92 13.58Q3.5 14 3.92 14.42L5.58 16.08Q6 16.5 6.6 16.5L11.4 16.5Q12 16.5 12 15.9L12 12.1Q12 11.5 11.4 11.5Z");
/// Signpost, filled.
pub const SIGNPOST_SOLID: Icon = Icon::layers("Signpost, filled", &[Layer::solid("M12.6 4.5L17.4 4.5Q18 4.5 18.42 4.92L20.08 6.58Q20.5 7 20.08 7.42L18.42 9.08Q18 9.5 17.4 9.5L12.6 9.5Q12 9.5 12 8.9L12 5.1Q12 4.5 12.6 4.5ZM11.4 11.5L6.6 11.5Q6 11.5 5.58 11.92L3.92 13.58Q3.5 14 3.92 14.42L5.58 16.08Q6 16.5 6.6 16.5L11.4 16.5Q12 16.5 12 15.9L12 12.1Q12 11.5 11.4 11.5Z"), Layer::line("M12.6 4.5L17.4 4.5Q18 4.5 18.42 4.92L20.08 6.58Q20.5 7 20.08 7.42L18.42 9.08Q18 9.5 17.4 9.5L12.6 9.5Q12 9.5 12 8.9L12 5.1Q12 4.5 12.6 4.5ZM11.4 11.5L6.6 11.5Q6 11.5 5.58 11.92L3.92 13.58Q3.5 14 3.92 14.42L5.58 16.08Q6 16.5 6.6 16.5L11.4 16.5Q12 16.5 12 15.9L12 12.1Q12 11.5 11.4 11.5Z"), Layer::line("M12 3V21")]);
/// Emergency.
pub const SIREN: Icon = Icon::line("Emergency", "M6.5 16V11A5.5 5.5 0 0 1 17.5 11V16ZM5 16H19Q20 16 20 17V19.5Q20 20.5 19 20.5H5Q4 20.5 4 19.5V17Q4 16 5 16ZM12 2.3V2.4M4 5L5 6M20 5L19 6M6 16H18");
/// Emergency, filled.
pub const SIREN_SOLID: Icon = Icon::layers("Emergency, filled", &[Layer::solid("M6.5 16V11A5.5 5.5 0 0 1 17.5 11V16ZM5 16H19Q20 16 20 17V19.5Q20 20.5 19 20.5H5Q4 20.5 4 19.5V17Q4 16 5 16Z"), Layer::line("M6.5 16V11A5.5 5.5 0 0 1 17.5 11V16ZM5 16H19Q20 16 20 17V19.5Q20 20.5 19 20.5H5Q4 20.5 4 19.5V17Q4 16 5 16Z"), Layer::line("M6 16H18").width(1.8).cut(), Layer::line("M12 2.3V2.4M4 5L5 6M20 5L19 6")]);
/// Next track.
pub const SKIP_NEXT: Icon = Icon::solid("Next track", "M6.36 4.84L14.64 10.16Q17.5 12 14.64 13.84L6.36 19.16C4.55 20.32 3.5 19.75 3.5 17.6L3.5 6.4C3.5 4.25 4.55 3.68 6.36 4.84ZM19.1 4.5H19.1Q20.6 4.5 20.6 6V18Q20.6 19.5 19.1 19.5H19.1Q17.6 19.5 17.6 18V6Q17.6 4.5 19.1 4.5Z");
/// Previous track.
pub const SKIP_PREVIOUS: Icon = Icon::solid("Previous track", "M17.64 4.84L9.36 10.16Q6.5 12 9.36 13.84L17.64 19.16C19.45 20.32 20.5 19.75 20.5 17.6L20.5 6.4C20.5 4.25 19.45 3.68 17.64 4.84ZM4.9 4.5H4.9Q6.4 4.5 6.4 6V18Q6.4 19.5 4.9 19.5H4.9Q3.4 19.5 3.4 18V6Q3.4 4.5 4.9 4.5Z");
/// Danger.
pub const SKULL: Icon = Icon::line("Danger", "M8 19.8L8 17.7Q8 17 7.38 16.68Q3.8 14.68 3.8 10.8C3.8 6.27 7.47 2.6 12 2.6C16.53 2.6 20.2 6.27 20.2 10.8Q20.2 14.68 16.62 16.68Q16 17 16 17.7L16 19.8Q16 20.5 15.3 20.5L8.7 20.5Q8 20.5 8 19.8ZM9 11.5H9.1M15 11.5H15.1M12 17.5V20");
/// Danger, filled.
pub const SKULL_SOLID: Icon = Icon::layers("Danger, filled", &[Layer::solid("M8 19.8L8 17.7Q8 17 7.38 16.68Q3.8 14.68 3.8 10.8C3.8 6.27 7.47 2.6 12 2.6C16.53 2.6 20.2 6.27 20.2 10.8Q20.2 14.68 16.62 16.68Q16 17 16 17.7L16 19.8Q16 20.5 15.3 20.5L8.7 20.5Q8 20.5 8 19.8Z"), Layer::line("M8 19.8L8 17.7Q8 17 7.38 16.68Q3.8 14.68 3.8 10.8C3.8 6.27 7.47 2.6 12 2.6C16.53 2.6 20.2 6.27 20.2 10.8Q20.2 14.68 16.62 16.68Q16 17 16 17.7L16 19.8Q16 20.5 15.3 20.5L8.7 20.5Q8 20.5 8 19.8Z"), Layer::line("M9 11.5H9.1M15 11.5H15.1M12 17.5V20").width(1.8).cut()]);
/// Options.
pub const SLIDERS: Icon = Icon::line("Options", "M3 7H12.5M17.5 7H21M3 17H6.5M11.5 17H21M12.5 7A2.5 2.5 0 1 0 17.5 7A2.5 2.5 0 1 0 12.5 7ZM6.5 17A2.5 2.5 0 1 0 11.5 17A2.5 2.5 0 1 0 6.5 17Z");
/// Happy.
pub const SMILE: Icon = Icon::line("Happy", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8 14Q12 18 16 14M9 9.5H9.1M15 9.5H15.1");
/// Happy, filled.
pub const SMILE_SOLID: Icon = Icon::layers("Happy, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8 14Q12 18 16 14M9 9.5H9.1M15 9.5H15.1").width(1.8).cut()]);
/// Frost.
pub const SNOWFLAKE: Icon = Icon::line("Frost", "M12 3V21M4.2 7.5L19.8 16.5M19.8 7.5L4.2 16.5M9.5 4.5L12 7L14.5 4.5M9.5 19.5L12 17L14.5 19.5");
/// Furniture.
pub const SOFA: Icon = Icon::line("Furniture", "M3 11.5C3.19 10.69 3.92 10.12 4.75 10.12C5.58 10.12 6.31 10.69 6.5 11.5L6.5 13.3Q6.5 14 7.2 14L16.8 14Q17.5 14 17.5 13.3L17.5 11.5C17.69 10.69 18.42 10.12 19.25 10.12C20.08 10.12 20.81 10.69 21 11.5L21 17.3Q21 18 20.3 18L3.7 18Q3 18 3 17.3L3 11.5ZM5.5 9.5V7.5Q5.5 5.5 7.5 5.5H16.5Q18.5 5.5 18.5 7.5V9.5M6 18V20M18 18V20");
/// Furniture, filled.
pub const SOFA_SOLID: Icon = Icon::layers("Furniture, filled", &[Layer::solid("M3 11.5C3.19 10.69 3.92 10.12 4.75 10.12C5.58 10.12 6.31 10.69 6.5 11.5L6.5 13.3Q6.5 14 7.2 14L16.8 14Q17.5 14 17.5 13.3L17.5 11.5C17.69 10.69 18.42 10.12 19.25 10.12C20.08 10.12 20.81 10.69 21 11.5L21 17.3Q21 18 20.3 18L3.7 18Q3 18 3 17.3L3 11.5Z"), Layer::line("M3 11.5C3.19 10.69 3.92 10.12 4.75 10.12C5.58 10.12 6.31 10.69 6.5 11.5L6.5 13.3Q6.5 14 7.2 14L16.8 14Q17.5 14 17.5 13.3L17.5 11.5C17.69 10.69 18.42 10.12 19.25 10.12C20.08 10.12 20.81 10.69 21 11.5L21 17.3Q21 18 20.3 18L3.7 18Q3 18 3 17.3L3 11.5Z"), Layer::line("M5.5 9.5V7.5Q5.5 5.5 7.5 5.5H16.5Q18.5 5.5 18.5 7.5V9.5M6 18V20M18 18V20")]);
/// Sort.
pub const SORT: Icon = Icon::line("Sort", "M7 4.5V19.5M3.5 16L7 19.5L10.5 16M13.5 6H20.5M13.5 12H18.5M13.5 18H16.5");
/// Sound.
pub const SOUND_WAVE: Icon = Icon::line("Sound", "M4 10V14M8 6V18M12 9V15M16 4V20M20 10V14");
/// Soup.
pub const SOUP: Icon = Icon::line("Soup", "M3.8 11L20.2 11Q21 11 20.97 11.8C20.56 16.4 16.7 20 12 20C7.3 20 3.44 16.4 3.03 11.8Q3 11 3.8 11ZM9 3.5V7M14 3.5V7");
/// Soup, filled.
pub const SOUP_SOLID: Icon = Icon::layers("Soup, filled", &[Layer::solid("M3.8 11L20.2 11Q21 11 20.97 11.8C20.56 16.4 16.7 20 12 20C7.3 20 3.44 16.4 3.03 11.8Q3 11 3.8 11Z"), Layer::line("M3.8 11L20.2 11Q21 11 20.97 11.8C20.56 16.4 16.7 20 12 20C7.3 20 3.44 16.4 3.03 11.8Q3 11 3.8 11Z"), Layer::line("M9 3.5V7M14 3.5V7")]);
/// Space.
pub const SPACE: Icon = Icon::line("Space", "M4 10V14.5H20V10");
/// Sparkles.
pub const SPARKLES: Icon = Icon::line("Sparkles", "M10.15 5.79Q11.32 11.18 16.71 12.35C16.9 12.39 16.9 12.61 16.71 12.65Q11.32 13.82 10.15 19.21C10.11 19.4 9.89 19.4 9.85 19.21Q8.68 13.82 3.29 12.65C3.1 12.61 3.1 12.39 3.29 12.35Q8.68 11.18 9.85 5.79C9.89 5.6 10.11 5.6 10.15 5.79ZM18.5 3.5V8.5M16 6H21");
/// Sparkles, filled.
pub const SPARKLES_SOLID: Icon = Icon::layers("Sparkles, filled", &[Layer::solid("M10.15 5.79Q11.32 11.18 16.71 12.35C16.9 12.39 16.9 12.61 16.71 12.65Q11.32 13.82 10.15 19.21C10.11 19.4 9.89 19.4 9.85 19.21Q8.68 13.82 3.29 12.65C3.1 12.61 3.1 12.39 3.29 12.35Q8.68 11.18 9.85 5.79C9.89 5.6 10.11 5.6 10.15 5.79Z"), Layer::line("M10.15 5.79Q11.32 11.18 16.71 12.35C16.9 12.39 16.9 12.61 16.71 12.65Q11.32 13.82 10.15 19.21C10.11 19.4 9.89 19.4 9.85 19.21Q8.68 13.82 3.29 12.65C3.1 12.61 3.1 12.39 3.29 12.35Q8.68 11.18 9.85 5.79C9.89 5.6 10.11 5.6 10.15 5.79Z"), Layer::line("M18.5 3.5V8.5M16 6H21")]);
/// Volume.
pub const SPEAKER: Icon = Icon::line("Volume", "M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8ZM15.5 9Q17.5 12 15.5 15M18.3 6.5Q22 12 18.3 17.5");
/// Low volume.
pub const SPEAKER_LOW: Icon = Icon::line("Low volume", "M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8ZM15.5 9Q17.5 12 15.5 15");
/// Low volume, filled.
pub const SPEAKER_LOW_SOLID: Icon = Icon::layers("Low volume, filled", &[Layer::solid("M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8Z"), Layer::line("M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8Z"), Layer::line("M15.5 9Q17.5 12 15.5 15")]);
/// Muted.
pub const SPEAKER_MUTE: Icon = Icon::line("Muted", "M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8ZM16 9.5L21 14.5M21 9.5L16 14.5");
/// Muted, filled.
pub const SPEAKER_MUTE_SOLID: Icon = Icon::layers("Muted, filled", &[Layer::solid("M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8Z"), Layer::line("M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8Z"), Layer::line("M16 9.5L21 14.5M21 9.5L16 14.5")]);
/// Volume, off.
pub const SPEAKER_OFF: Icon = Icon::layers("Volume, off", &[Layer::line("M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8ZM15.5 9Q17.5 12 15.5 15M18.3 6.5Q22 12 18.3 17.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Volume, filled.
pub const SPEAKER_SOLID: Icon = Icon::layers("Volume, filled", &[Layer::solid("M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8Z"), Layer::line("M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8Z"), Layer::line("M15.5 9Q17.5 12 15.5 15M18.3 6.5Q22 12 18.3 17.5")]);
/// Split.
pub const SPLIT: Icon = Icon::line("Split", "M12 20.5V15.5Q12 12.5 9 10L4.5 5.5M12 15.5Q12 12.5 15 10L19.5 5.5M4.5 10V5.5H9M15 5.5H19.5V10");
/// Growing.
pub const SPROUT: Icon = Icon::line("Growing", "M11.95 13.1Q11.41 8.32 4.9 8.02Q4 8 4.05 8.9Q4.59 13.68 11.1 13.98Q12 14 11.95 13.1ZM12.05 10.1Q12.59 5.32 19.1 5.02Q20 5 19.95 5.9Q19.41 10.68 12.9 10.98Q12 11 12.05 10.1ZM12 11V20.5");
/// Growing, filled.
pub const SPROUT_SOLID: Icon = Icon::layers("Growing, filled", &[Layer::solid("M11.95 13.1Q11.41 8.32 4.9 8.02Q4 8 4.05 8.9Q4.59 13.68 11.1 13.98Q12 14 11.95 13.1ZM12.05 10.1Q12.59 5.32 19.1 5.02Q20 5 19.95 5.9Q19.41 10.68 12.9 10.98Q12 11 12.05 10.1Z"), Layer::line("M11.95 13.1Q11.41 8.32 4.9 8.02Q4 8 4.05 8.9Q4.59 13.68 11.1 13.98Q12 14 11.95 13.1ZM12.05 10.1Q12.59 5.32 19.1 5.02Q20 5 19.95 5.9Q19.41 10.68 12.9 10.98Q12 11 12.05 10.1Z"), Layer::line("M12 11V20.5")]);
/// Square.
pub const SQUARE: Icon = Icon::line("Square", "M6.5 4H17.5Q20 4 20 6.5V17.5Q20 20 17.5 20H6.5Q4 20 4 17.5V6.5Q4 4 6.5 4Z");
/// Down in a square.
pub const SQUARE_ARROW_DOWN: Icon = Icon::layers("Down in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M12 8.08L12 15.92M8.64 12.56L12 15.92L15.36 12.56")]);
/// Down left in a square.
pub const SQUARE_ARROW_DOWN_LEFT: Icon = Icon::layers("Down left in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M15.36 8.64L8.64 15.36M13.68 15.36L8.64 15.36L8.64 10.32")]);
/// Down left in a full square.
pub const SQUARE_ARROW_DOWN_LEFT_SOLID: Icon = Icon::layers("Down left in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M15.36 8.64L8.64 15.36M13.68 15.36L8.64 15.36L8.64 10.32").cut()]);
/// Down right in a square.
pub const SQUARE_ARROW_DOWN_RIGHT: Icon = Icon::layers("Down right in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.64 8.64L15.36 15.36M15.36 10.32L15.36 15.36L10.32 15.36")]);
/// Down right in a full square.
pub const SQUARE_ARROW_DOWN_RIGHT_SOLID: Icon = Icon::layers("Down right in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.64 8.64L15.36 15.36M15.36 10.32L15.36 15.36L10.32 15.36").cut()]);
/// Down in a full square.
pub const SQUARE_ARROW_DOWN_SOLID: Icon = Icon::layers("Down in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M12 8.08L12 15.92M8.64 12.56L12 15.92L15.36 12.56").cut()]);
/// Left in a square.
pub const SQUARE_ARROW_LEFT: Icon = Icon::layers("Left in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M15.92 12L8.08 12M11.44 8.64L8.08 12L11.44 15.36")]);
/// Left in a full square.
pub const SQUARE_ARROW_LEFT_SOLID: Icon = Icon::layers("Left in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M15.92 12L8.08 12M11.44 8.64L8.08 12L11.44 15.36").cut()]);
/// Right in a square.
pub const SQUARE_ARROW_RIGHT: Icon = Icon::layers("Right in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.08 12L15.92 12M12.56 8.64L15.92 12L12.56 15.36")]);
/// Right in a full square.
pub const SQUARE_ARROW_RIGHT_SOLID: Icon = Icon::layers("Right in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.08 12L15.92 12M12.56 8.64L15.92 12L12.56 15.36").cut()]);
/// Up in a square.
pub const SQUARE_ARROW_UP: Icon = Icon::layers("Up in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M12 15.92L12 8.08M8.64 11.44L12 8.08L15.36 11.44")]);
/// Up left in a square.
pub const SQUARE_ARROW_UP_LEFT: Icon = Icon::layers("Up left in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M15.36 15.36L8.64 8.64M8.64 13.68L8.64 8.64L13.68 8.64")]);
/// Up left in a full square.
pub const SQUARE_ARROW_UP_LEFT_SOLID: Icon = Icon::layers("Up left in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M15.36 15.36L8.64 8.64M8.64 13.68L8.64 8.64L13.68 8.64").cut()]);
/// Up right in a square.
pub const SQUARE_ARROW_UP_RIGHT: Icon = Icon::layers("Up right in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.64 15.36L15.36 8.64M10.32 8.64L15.36 8.64L15.36 13.68")]);
/// Up right in a full square.
pub const SQUARE_ARROW_UP_RIGHT_SOLID: Icon = Icon::layers("Up right in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.64 15.36L15.36 8.64M10.32 8.64L15.36 8.64L15.36 13.68").cut()]);
/// Up in a full square.
pub const SQUARE_ARROW_UP_SOLID: Icon = Icon::layers("Up in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M12 15.92L12 8.08M8.64 11.44L12 8.08L15.36 11.44").cut()]);
/// Asterisk in a square.
pub const SQUARE_ASTERISK: Icon = Icon::layers("Asterisk in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M12 7.52L12 16.48M8.08 9.76L15.92 14.24M15.92 9.76L8.08 14.24")]);
/// Asterisk in a full square.
pub const SQUARE_ASTERISK_SOLID: Icon = Icon::layers("Asterisk in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M12 7.52L12 16.48M8.08 9.76L15.92 14.24M15.92 9.76L8.08 14.24").cut()]);
/// Backward in a square.
pub const SQUARE_BACKWARD: Icon = Icon::layers("Backward in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M16.37 8.3L12.78 10.99Q11.44 12 12.78 13.01L16.37 15.7C17.16 16.29 17.71 16.02 17.71 15.02L17.71 8.98C17.71 7.98 17.16 7.71 16.37 8.3ZM10.88 8.3L7.3 10.99Q5.95 12 7.3 13.01L10.88 15.7C11.68 16.29 12.22 16.02 12.22 15.02L12.22 8.98C12.22 7.98 11.68 7.71 10.88 8.3Z")]);
/// Backward in a full square.
pub const SQUARE_BACKWARD_SOLID: Icon = Icon::layers("Backward in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M16.37 8.3L12.78 10.99Q11.44 12 12.78 13.01L16.37 15.7C17.16 16.29 17.71 16.02 17.71 15.02L17.71 8.98C17.71 7.98 17.16 7.71 16.37 8.3ZM10.88 8.3L7.3 10.99Q5.95 12 7.3 13.01L10.88 15.7C11.68 16.29 12.22 16.02 12.22 15.02L12.22 8.98C12.22 7.98 11.68 7.71 10.88 8.3Z").cut()]);
/// Baht in a square.
pub const SQUARE_BAHT: Icon = Icon::layers("Baht in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M9.52 7.66L12.31 7.66C13.47 7.66 14.42 8.6 14.42 9.77C14.42 10.93 13.47 11.88 12.31 11.88L9.52 11.88L9.52 7.66ZM9.52 11.88L12.81 11.88C14.04 11.88 15.04 12.88 15.04 14.11C15.04 15.34 14.04 16.34 12.81 16.34L9.52 16.34L9.52 11.88ZM11.38 6.3L11.38 7.66M11.38 16.34L11.38 17.7")]);
/// Baht in a full square.
pub const SQUARE_BAHT_SOLID: Icon = Icon::layers("Baht in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M9.52 7.66L12.31 7.66C13.47 7.66 14.42 8.6 14.42 9.77C14.42 10.93 13.47 11.88 12.31 11.88L9.52 11.88L9.52 7.66ZM9.52 11.88L12.81 11.88C14.04 11.88 15.04 12.88 15.04 14.11C15.04 15.34 14.04 16.34 12.81 16.34L9.52 16.34L9.52 11.88ZM11.38 6.3L11.38 7.66M11.38 16.34L11.38 17.7").cut()]);
/// Power in a square.
pub const SQUARE_BOLT: Icon = Icon::layers("Power in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M12.1 7.2L8.63 11.59C7.99 12.41 8.28 13.01 9.32 13.01L9.64 13.01Q11.44 13.01 11.18 14.79L10.95 16.39C10.85 17.07 11.48 17.34 11.9 16.8L15.37 12.41C16.01 11.59 15.72 10.99 14.68 10.99L14.36 10.99Q12.56 10.99 12.82 9.21L13.05 7.61C13.15 6.93 12.52 6.66 12.1 7.2Z")]);
/// Power in a full square.
pub const SQUARE_BOLT_SOLID: Icon = Icon::layers("Power in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M12.1 7.2L8.63 11.59C7.99 12.41 8.28 13.01 9.32 13.01L9.64 13.01Q11.44 13.01 11.18 14.79L10.95 16.39C10.85 17.07 11.48 17.34 11.9 16.8L15.37 12.41C16.01 11.59 15.72 10.99 14.68 10.99L14.36 10.99Q12.56 10.99 12.82 9.21L13.05 7.61C13.15 6.93 12.52 6.66 12.1 7.2Z").cut()]);
/// Bookmark in a square.
pub const SQUARE_BOOKMARK: Icon = Icon::layers("Bookmark in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M9.48 7.24L14.52 7.24Q15.36 7.24 15.36 8.08L15.36 16.09C15.36 16.49 15.14 16.6 14.82 16.36L12.54 14.64Q12 14.24 11.46 14.64L9.18 16.36C8.86 16.6 8.64 16.49 8.64 16.09L8.64 8.08Q8.64 7.24 9.48 7.24Z")]);
/// Bookmark in a full square.
pub const SQUARE_BOOKMARK_SOLID: Icon = Icon::layers("Bookmark in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M9.48 7.24L14.52 7.24Q15.36 7.24 15.36 8.08L15.36 16.09C15.36 16.49 15.14 16.6 14.82 16.36L12.54 14.64Q12 14.24 11.46 14.64L9.18 16.36C8.86 16.6 8.64 16.49 8.64 16.09L8.64 8.08Q8.64 7.24 9.48 7.24Z").cut()]);
/// Done in a square.
pub const SQUARE_CHECK: Icon = Icon::layers("Done in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M7.66 12.5L10.76 15.41L16.34 8.9")]);
/// Done in a full square.
pub const SQUARE_CHECK_SOLID: Icon = Icon::layers("Done in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M7.66 12.5L10.76 15.41L16.34 8.9").cut()]);
/// Down in a square.
pub const SQUARE_CHEVRON_DOWN: Icon = Icon::layers("Down in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.64 10.32L12 13.68L15.36 10.32")]);
/// Down in a full square.
pub const SQUARE_CHEVRON_DOWN_SOLID: Icon = Icon::layers("Down in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.64 10.32L12 13.68L15.36 10.32").cut()]);
/// Back in a square.
pub const SQUARE_CHEVRON_LEFT: Icon = Icon::layers("Back in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M13.68 8.64L10.32 12L13.68 15.36")]);
/// Back in a full square.
pub const SQUARE_CHEVRON_LEFT_SOLID: Icon = Icon::layers("Back in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M13.68 8.64L10.32 12L13.68 15.36").cut()]);
/// Next in a square.
pub const SQUARE_CHEVRON_RIGHT: Icon = Icon::layers("Next in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M10.32 8.64L13.68 12L10.32 15.36")]);
/// Next in a full square.
pub const SQUARE_CHEVRON_RIGHT_SOLID: Icon = Icon::layers("Next in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M10.32 8.64L13.68 12L10.32 15.36").cut()]);
/// Up in a square.
pub const SQUARE_CHEVRON_UP: Icon = Icon::layers("Up in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.64 13.68L12 10.32L15.36 13.68")]);
/// Up in a full square.
pub const SQUARE_CHEVRON_UP_SOLID: Icon = Icon::layers("Up in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.64 13.68L12 10.32L15.36 13.68").cut()]);
/// Close in a square.
pub const SQUARE_CLOSE: Icon = Icon::layers("Close in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.59 8.59L15.41 15.41M15.41 8.59L8.59 15.41")]);
/// Close in a full square.
pub const SQUARE_CLOSE_SOLID: Icon = Icon::layers("Close in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.59 8.59L15.41 15.41M15.41 8.59L8.59 15.41").cut()]);
/// Code in a square.
pub const SQUARE_CODE: Icon = Icon::layers("Code in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M9.76 9.2L6.96 12L9.76 14.8M14.24 9.2L17.04 12L14.24 14.8M12.95 7.8L11.05 16.2")]);
/// Code in a full square.
pub const SQUARE_CODE_SOLID: Icon = Icon::layers("Code in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M9.76 9.2L6.96 12L9.76 14.8M14.24 9.2L17.04 12L14.24 14.8M12.95 7.8L11.05 16.2").cut()]);
/// Dollar in a square.
pub const SQUARE_DOLLAR: Icon = Icon::layers("Dollar in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M12 6.48L12 17.52M14.7 9.6Q14.1 7.8 12 7.8Q9.3 7.8 9.3 9.78Q9.3 11.58 12 12Q14.88 12.42 14.88 14.28Q14.88 16.2 12 16.2Q9.6 16.2 9 14.4")]);
/// Dollar in a full square.
pub const SQUARE_DOLLAR_SOLID: Icon = Icon::layers("Dollar in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M12 6.48L12 17.52M14.7 9.6Q14.1 7.8 12 7.8Q9.3 7.8 9.3 9.78Q9.3 11.58 12 12Q14.88 12.42 14.88 14.28Q14.88 16.2 12 16.2Q9.6 16.2 9 14.4").cut()]);
/// Equal in a square.
pub const SQUARE_EQUAL: Icon = Icon::layers("Equal in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.08 10.32L15.92 10.32M8.08 13.68L15.92 13.68")]);
/// Equal in a full square.
pub const SQUARE_EQUAL_SOLID: Icon = Icon::layers("Equal in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.08 10.32L15.92 10.32M8.08 13.68L15.92 13.68").cut()]);
/// Euro in a square.
pub const SQUARE_EURO: Icon = Icon::layers("Euro in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M15.6 8.7C13.81 7.04 11.02 7.11 9.32 8.86C7.61 10.61 7.61 13.39 9.32 15.14C11.02 16.89 13.81 16.96 15.6 15.3M6.9 10.98L12.9 10.98M6.9 13.02L12.9 13.02")]);
/// Euro in a full square.
pub const SQUARE_EURO_SOLID: Icon = Icon::layers("Euro in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M15.6 8.7C13.81 7.04 11.02 7.11 9.32 8.86C7.61 10.61 7.61 13.39 9.32 15.14C11.02 16.89 13.81 16.96 15.6 15.3M6.9 10.98L12.9 10.98M6.9 13.02L12.9 13.02").cut()]);
/// Flag in a square.
pub const SQUARE_FLAG: Icon = Icon::layers("Flag in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.36 17.04L8.36 7.52M8.36 7.8Q10.32 6.68 12 7.8Q13.68 8.92 15.92 7.8L15.92 12.84Q13.96 13.96 12 12.84Q10.04 11.72 8.36 12.84")]);
/// Flag in a full square.
pub const SQUARE_FLAG_SOLID: Icon = Icon::layers("Flag in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.36 17.04L8.36 7.52M8.36 7.8Q10.32 6.68 12 7.8Q13.68 8.92 15.92 7.8L15.92 12.84Q13.96 13.96 12 12.84Q10.04 11.72 8.36 12.84").cut()]);
/// Forward in a square.
pub const SQUARE_FORWARD: Icon = Icon::layers("Forward in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M7.63 8.3L11.22 10.99Q12.56 12 11.22 13.01L7.63 15.7C6.84 16.29 6.29 16.02 6.29 15.02L6.29 8.98C6.29 7.98 6.84 7.71 7.63 8.3ZM13.12 8.3L16.7 10.99Q18.05 12 16.7 13.01L13.12 15.7C12.32 16.29 11.78 16.02 11.78 15.02L11.78 8.98C11.78 7.98 12.32 7.71 13.12 8.3Z")]);
/// Forward in a full square.
pub const SQUARE_FORWARD_SOLID: Icon = Icon::layers("Forward in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M7.63 8.3L11.22 10.99Q12.56 12 11.22 13.01L7.63 15.7C6.84 16.29 6.29 16.02 6.29 15.02L6.29 8.98C6.29 7.98 6.84 7.71 7.63 8.3ZM13.12 8.3L16.7 10.99Q18.05 12 16.7 13.01L13.12 15.7C12.32 16.29 11.78 16.02 11.78 15.02L11.78 8.98C11.78 7.98 12.32 7.71 13.12 8.3Z").cut()]);
/// Number in a square.
pub const SQUARE_HASH: Icon = Icon::layers("Number in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M10.65 7.41L9.57 16.59M14.43 7.41L13.35 16.59M7.95 10.11L16.59 10.11M7.41 13.89L16.05 13.89").width(1.8)]);
/// Number in a full square.
pub const SQUARE_HASH_SOLID: Icon = Icon::layers("Number in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M10.65 7.41L9.57 16.59M14.43 7.41L13.35 16.59M7.95 10.11L16.59 10.11M7.41 13.89L16.05 13.89").width(1.8).cut()]);
/// Favorite in a square.
pub const SQUARE_HEART: Icon = Icon::layers("Favorite in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M10.92 16.58C8.01 14.35 6.62 12.43 6.62 10.32C6.62 8.64 7.91 7.41 9.42 7.41C10.08 7.41 10.66 7.6 11.14 7.96Q12 8.98 12.86 7.96C13.34 7.6 13.92 7.41 14.58 7.41C16.09 7.41 17.38 8.64 17.38 10.32C17.38 12.43 15.99 14.35 13.08 16.58Q12 17.38 10.92 16.58Z")]);
/// Favorite in a full square.
pub const SQUARE_HEART_SOLID: Icon = Icon::layers("Favorite in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M10.92 16.58C8.01 14.35 6.62 12.43 6.62 10.32C6.62 8.64 7.91 7.41 9.42 7.41C10.08 7.41 10.66 7.6 11.14 7.96Q12 8.98 12.86 7.96C13.34 7.6 13.92 7.41 14.58 7.41C16.09 7.41 17.38 8.64 17.38 10.32C17.38 12.43 15.99 14.35 13.08 16.58Q12 17.38 10.92 16.58Z").cut()]);
/// Home in a square.
pub const SQUARE_HOME: Icon = Icon::layers("Home in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M11.5 7.7Q12 7.3 12.5 7.7L16.3 10.9Q16.7 11.25 16.7 11.75L16.7 15.5Q16.7 16.5 15.7 16.5L13.7 16.5L13.7 13.8Q13.7 13.2 13.1 13.2L10.9 13.2Q10.3 13.2 10.3 13.8L10.3 16.5L8.3 16.5Q7.3 16.5 7.3 15.5L7.3 11.75Q7.3 11.25 7.7 10.9L11.5 7.7Z")]);
/// Home in a full square.
pub const SQUARE_HOME_SOLID: Icon = Icon::layers("Home in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M11.5 7.7Q12 7.3 12.5 7.7L16.3 10.9Q16.7 11.25 16.7 11.75L16.7 15.5Q16.7 16.5 15.7 16.5L13.7 16.5L13.7 13.8Q13.7 13.2 13.1 13.2L10.9 13.2Q10.3 13.2 10.3 13.8L10.3 16.5L8.3 16.5Q7.3 16.5 7.3 15.5L7.3 11.75Q7.3 11.25 7.7 10.9L11.5 7.7Z").cut()]);
/// Menu in a square.
pub const SQUARE_MENU: Icon = Icon::layers("Menu in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M7.6 9.25L16.4 9.25M7.6 12L16.4 12M7.6 14.75L16.4 14.75")]);
/// Menu in a full square.
pub const SQUARE_MENU_SOLID: Icon = Icon::layers("Menu in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M7.6 9.25L16.4 9.25M7.6 12L16.4 12M7.6 14.75L16.4 14.75").cut()]);
/// Remove in a square.
pub const SQUARE_MINUS: Icon = Icon::layers("Remove in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M7.66 12L16.34 12")]);
/// Remove in a full square.
pub const SQUARE_MINUS_SOLID: Icon = Icon::layers("Remove in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M7.66 12L16.34 12").cut()]);
/// More in a square.
pub const SQUARE_MORE: Icon = Icon::layers("More in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M6.96 12C6.96 12.6 7.44 13.08 8.04 13.08C8.64 13.08 9.12 12.6 9.12 12C9.12 11.4 8.64 10.92 8.04 10.92C7.44 10.92 6.96 11.4 6.96 12ZM10.92 12C10.92 12.6 11.4 13.08 12 13.08C12.6 13.08 13.08 12.6 13.08 12C13.08 11.4 12.6 10.92 12 10.92C11.4 10.92 10.92 11.4 10.92 12ZM14.88 12C14.88 12.6 15.36 13.08 15.96 13.08C16.56 13.08 17.04 12.6 17.04 12C17.04 11.4 16.56 10.92 15.96 10.92C15.36 10.92 14.88 11.4 14.88 12Z")]);
/// More in a full square.
pub const SQUARE_MORE_SOLID: Icon = Icon::layers("More in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M6.96 12C6.96 12.6 7.44 13.08 8.04 13.08C8.64 13.08 9.12 12.6 9.12 12C9.12 11.4 8.64 10.92 8.04 10.92C7.44 10.92 6.96 11.4 6.96 12ZM10.92 12C10.92 12.6 11.4 13.08 12 13.08C12.6 13.08 13.08 12.6 13.08 12C13.08 11.4 12.6 10.92 12 10.92C11.4 10.92 10.92 11.4 10.92 12ZM14.88 12C14.88 12.6 15.36 13.08 15.96 13.08C16.56 13.08 17.04 12.6 17.04 12C17.04 11.4 16.56 10.92 15.96 10.92C15.36 10.92 14.88 11.4 14.88 12Z").cut()]);
/// Music in a square.
pub const SQUARE_MUSIC: Icon = Icon::layers("Music in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M10.32 15.08L10.32 8.36L16.2 7.24L16.2 13.96M7.52 15.08C7.52 15.85 8.15 16.48 8.92 16.48C9.69 16.48 10.32 15.85 10.32 15.08C10.32 14.31 9.69 13.68 8.92 13.68C8.15 13.68 7.52 14.31 7.52 15.08ZM13.4 13.96C13.4 14.73 14.03 15.36 14.8 15.36C15.57 15.36 16.2 14.73 16.2 13.96C16.2 13.19 15.57 12.56 14.8 12.56C14.03 12.56 13.4 13.19 13.4 13.96Z")]);
/// Music in a full square.
pub const SQUARE_MUSIC_SOLID: Icon = Icon::layers("Music in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M10.32 15.08L10.32 8.36L16.2 7.24L16.2 13.96M7.52 15.08C7.52 15.85 8.15 16.48 8.92 16.48C9.69 16.48 10.32 15.85 10.32 15.08C10.32 14.31 9.69 13.68 8.92 13.68C8.15 13.68 7.52 14.31 7.52 15.08ZM13.4 13.96C13.4 14.73 14.03 15.36 14.8 15.36C15.57 15.36 16.2 14.73 16.2 13.96C16.2 13.19 15.57 12.56 14.8 12.56C14.03 12.56 13.4 13.19 13.4 13.96Z").cut()]);
/// Pause in a square.
pub const SQUARE_PAUSE: Icon = Icon::layers("Pause in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M9.2 7.52L10.1 7.52Q10.88 7.52 10.88 8.3L10.88 15.7Q10.88 16.48 10.1 16.48L9.2 16.48Q8.42 16.48 8.42 15.7L8.42 8.3Q8.42 7.52 9.2 7.52ZM13.9 7.52L14.8 7.52Q15.58 7.52 15.58 8.3L15.58 15.7Q15.58 16.48 14.8 16.48L13.9 16.48Q13.12 16.48 13.12 15.7L13.12 8.3Q13.12 7.52 13.9 7.52Z")]);
/// Pause in a full square.
pub const SQUARE_PAUSE_SOLID: Icon = Icon::layers("Pause in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M9.2 7.52L10.1 7.52Q10.88 7.52 10.88 8.3L10.88 15.7Q10.88 16.48 10.1 16.48L9.2 16.48Q8.42 16.48 8.42 15.7L8.42 8.3Q8.42 7.52 9.2 7.52ZM13.9 7.52L14.8 7.52Q15.58 7.52 15.58 8.3L15.58 15.7Q15.58 16.48 14.8 16.48L13.9 16.48Q13.12 16.48 13.12 15.7L13.12 8.3Q13.12 7.52 13.9 7.52Z").cut()]);
/// Percent in a square.
pub const SQUARE_PERCENT: Icon = Icon::layers("Percent in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M15.64 8.36L8.36 15.64M7.8 9.2C7.8 9.97 8.43 10.6 9.2 10.6C9.97 10.6 10.6 9.97 10.6 9.2C10.6 8.43 9.97 7.8 9.2 7.8C8.43 7.8 7.8 8.43 7.8 9.2ZM13.4 14.8C13.4 15.57 14.03 16.2 14.8 16.2C15.57 16.2 16.2 15.57 16.2 14.8C16.2 14.03 15.57 13.4 14.8 13.4C14.03 13.4 13.4 14.03 13.4 14.8Z")]);
/// Percent in a full square.
pub const SQUARE_PERCENT_SOLID: Icon = Icon::layers("Percent in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M15.64 8.36L8.36 15.64M7.8 9.2C7.8 9.97 8.43 10.6 9.2 10.6C9.97 10.6 10.6 9.97 10.6 9.2C10.6 8.43 9.97 7.8 9.2 7.8C8.43 7.8 7.8 8.43 7.8 9.2ZM13.4 14.8C13.4 15.57 14.03 16.2 14.8 16.2C15.57 16.2 16.2 15.57 16.2 14.8C16.2 14.03 15.57 13.4 14.8 13.4C14.03 13.4 13.4 14.03 13.4 14.8Z").cut()]);
/// Play in a square.
pub const SQUARE_PLAY: Icon = Icon::layers("Play in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M10.75 7.45L16.16 10.72C17.61 11.6 17.61 12.4 16.16 13.28L10.75 16.55C9.38 17.38 8.64 16.96 8.64 15.36L8.64 8.64C8.64 7.04 9.38 6.62 10.75 7.45Z")]);
/// Play in a full square.
pub const SQUARE_PLAY_SOLID: Icon = Icon::layers("Play in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M10.75 7.45L16.16 10.72C17.61 11.6 17.61 12.4 16.16 13.28L10.75 16.55C9.38 17.38 8.64 16.96 8.64 15.36L8.64 8.64C8.64 7.04 9.38 6.62 10.75 7.45Z").cut()]);
/// Add in a square.
pub const SQUARE_PLUS: Icon = Icon::layers("Add in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M12 7.66L12 16.34M7.66 12L16.34 12")]);
/// Add in a full square.
pub const SQUARE_PLUS_SOLID: Icon = Icon::layers("Add in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M12 7.66L12 16.34M7.66 12L16.34 12").cut()]);
/// Pound in a square.
pub const SQUARE_POUND: Icon = Icon::layers("Pound in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M15 9.3Q14.4 7.38 12.48 7.38Q10.2 7.38 10.2 9.9L10.2 13.8Q10.2 15.6 8.7 16.5L15.3 16.5M8.4 12.3L13.2 12.3")]);
/// Pound in a full square.
pub const SQUARE_POUND_SOLID: Icon = Icon::layers("Pound in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M15 9.3Q14.4 7.38 12.48 7.38Q10.2 7.38 10.2 9.9L10.2 13.8Q10.2 15.6 8.7 16.5L15.3 16.5M8.4 12.3L13.2 12.3").cut()]);
/// Square root.
pub const SQUARE_ROOT: Icon = Icon::line("Square root", "M3 12.5H5.5L9 19.5L13 4.5H21");
/// Square, filled.
pub const SQUARE_SOLID: Icon = Icon::layers("Square, filled", &[Layer::solid("M6.5 4H17.5Q20 4 20 6.5V17.5Q20 20 17.5 20H6.5Q4 20 4 17.5V6.5Q4 4 6.5 4Z"), Layer::line("M6.5 4H17.5Q20 4 20 6.5V17.5Q20 20 17.5 20H6.5Q4 20 4 17.5V6.5Q4 4 6.5 4Z")]);
/// Star in a square.
pub const SQUARE_STAR: Icon = Icon::layers("Star in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M12.74 7.53L13.17 8.39Q13.91 9.89 15.57 10.14L16.51 10.27C17.49 10.42 17.68 11 16.98 11.69L16.29 12.35Q15.09 13.53 15.38 15.18L15.53 16.12C15.7 17.09 15.2 17.45 14.33 16.99L13.49 16.55Q12 15.77 10.51 16.55L9.67 16.99C8.8 17.45 8.3 17.09 8.47 16.12L8.62 15.18Q8.91 13.53 7.71 12.35L7.02 11.69C6.32 11 6.51 10.42 7.49 10.27L8.43 10.14Q10.09 9.89 10.83 8.39L11.26 7.53C11.69 6.65 12.31 6.65 12.74 7.53Z")]);
/// Star in a full square.
pub const SQUARE_STAR_SOLID: Icon = Icon::layers("Star in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M12.74 7.53L13.17 8.39Q13.91 9.89 15.57 10.14L16.51 10.27C17.49 10.42 17.68 11 16.98 11.69L16.29 12.35Q15.09 13.53 15.38 15.18L15.53 16.12C15.7 17.09 15.2 17.45 14.33 16.99L13.49 16.55Q12 15.77 10.51 16.55L9.67 16.99C8.8 17.45 8.3 17.09 8.47 16.12L8.62 15.18Q8.91 13.53 7.71 12.35L7.02 11.69C6.32 11 6.51 10.42 7.49 10.27L8.43 10.14Q10.09 9.89 10.83 8.39L11.26 7.53C11.69 6.65 12.31 6.65 12.74 7.53Z").cut()]);
/// Stop in a square.
pub const SQUARE_STOP: Icon = Icon::layers("Stop in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M9.2 8.08L14.8 8.08Q15.92 8.08 15.92 9.2L15.92 14.8Q15.92 15.92 14.8 15.92L9.2 15.92Q8.08 15.92 8.08 14.8L8.08 9.2Q8.08 8.08 9.2 8.08Z")]);
/// Stop in a full square.
pub const SQUARE_STOP_SOLID: Icon = Icon::layers("Stop in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M9.2 8.08L14.8 8.08Q15.92 8.08 15.92 9.2L15.92 14.8Q15.92 15.92 14.8 15.92L9.2 15.92Q8.08 15.92 8.08 14.8L8.08 9.2Q8.08 8.08 9.2 8.08Z").cut()]);
/// Person in a square.
pub const SQUARE_USER: Icon = Icon::layers("Person in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M9.8 9.53C9.8 10.74 10.78 11.72 12 11.72C13.22 11.72 14.2 10.74 14.2 9.53C14.2 8.31 13.22 7.32 12 7.32C10.78 7.32 9.8 8.31 9.8 9.53ZM7.6 15.96C7.6 14.09 9.53 12.82 12 12.82C14.47 12.82 16.4 14.09 16.4 15.96Q16.4 16.84 15.52 16.84L8.48 16.84Q7.6 16.84 7.6 15.96Z")]);
/// Person in a full square.
pub const SQUARE_USER_SOLID: Icon = Icon::layers("Person in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M9.8 9.53C9.8 10.74 10.78 11.72 12 11.72C13.22 11.72 14.2 10.74 14.2 9.53C14.2 8.31 13.22 7.32 12 7.32C10.78 7.32 9.8 8.31 9.8 9.53ZM7.6 15.96C7.6 14.09 9.53 12.82 12 12.82C14.47 12.82 16.4 14.09 16.4 15.96Q16.4 16.84 15.52 16.84L8.48 16.84Q7.6 16.84 7.6 15.96Z").cut()]);
/// Yen in a square.
pub const SQUARE_YEN: Icon = Icon::layers("Yen in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.4 7.5L12 12L15.6 7.5M12 12L12 16.8M9.3 12.3L14.7 12.3M9.3 14.52L14.7 14.52")]);
/// Yen in a full square.
pub const SQUARE_YEN_SOLID: Icon = Icon::layers("Yen in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.4 7.5L12 12L15.6 7.5M12 12L12 16.8M9.3 12.3L14.7 12.3M9.3 14.52L14.7 14.52").cut()]);
/// Stairs.
pub const STAIRS: Icon = Icon::line("Stairs", "M3.5 20H8V16H12V12H16V8H20.5");
/// Star.
pub const STAR: Icon = Icon::solid("Star", "M13.28 4.3L14.01 5.77Q15.29 8.37 18.16 8.79L19.78 9.02C21.46 9.27 21.79 10.28 20.58 11.46L19.4 12.61Q17.33 14.63 17.82 17.49L18.09 19.1C18.38 20.77 17.52 21.4 16.02 20.61L14.57 19.85Q12 18.5 9.43 19.85L7.98 20.61C6.48 21.4 5.62 20.77 5.91 19.1L6.18 17.49Q6.67 14.63 4.6 12.61L3.42 11.46C2.21 10.28 2.54 9.27 4.22 9.02L5.84 8.79Q8.71 8.37 9.99 5.77L10.72 4.3C11.47 2.78 12.53 2.78 13.28 4.3Z");
/// Star, outline.
pub const STAR_LINE: Icon = Icon::line("Star, outline", "M13.15 5.07L13.81 6.39Q14.96 8.73 17.54 9.11L19 9.32C20.51 9.54 20.81 10.45 19.72 11.51L18.66 12.55Q16.8 14.37 17.24 16.94L17.48 18.39C17.74 19.89 16.97 20.46 15.62 19.75L14.31 19.07Q12 17.85 9.69 19.07L8.38 19.75C7.03 20.46 6.26 19.89 6.52 18.39L6.76 16.94Q7.2 14.37 5.34 12.55L4.28 11.51C3.19 10.45 3.49 9.54 5 9.32L6.46 9.11Q9.04 8.73 10.19 6.39L10.85 5.07C11.52 3.7 12.48 3.7 13.15 5.07Z");
/// Star, off.
pub const STAR_OFF: Icon = Icon::layers("Star, off", &[Layer::solid("M13.28 4.3L14.01 5.77Q15.29 8.37 18.16 8.79L19.78 9.02C21.46 9.27 21.79 10.28 20.58 11.46L19.4 12.61Q17.33 14.63 17.82 17.49L18.09 19.1C18.38 20.77 17.52 21.4 16.02 20.61L14.57 19.85Q12 18.5 9.43 19.85L7.98 20.61C6.48 21.4 5.62 20.77 5.91 19.1L6.18 17.49Q6.67 14.63 4.6 12.61L3.42 11.46C2.21 10.28 2.54 9.27 4.22 9.02L5.84 8.79Q8.71 8.37 9.99 5.77L10.72 4.3C11.47 2.78 12.53 2.78 13.28 4.3Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Doctor.
pub const STETHOSCOPE: Icon = Icon::line("Doctor", "M5 3.5V9A4.5 4.5 0 0 0 14 9V3.5M9.5 13.5V15.5A5 5 0 0 0 19.5 15.5V13M17.5 11A2 2 0 1 0 21.5 11A2 2 0 1 0 17.5 11Z");
/// Stop.
pub const STOP: Icon = Icon::solid("Stop", "M7 5H17Q19 5 19 7V17Q19 19 17 19H7Q5 19 5 17V7Q5 5 7 5Z");
/// Stop, outline.
pub const STOP_LINE: Icon = Icon::line("Stop, outline", "M7.5 5.7L16.5 5.7Q18.3 5.7 18.3 7.5L18.3 16.5Q18.3 18.3 16.5 18.3L7.5 18.3Q5.7 18.3 5.7 16.5L5.7 7.5Q5.7 5.7 7.5 5.7Z");
/// Shop.
pub const STORE: Icon = Icon::line("Shop", "M5.6 4L18.4 4Q19.2 4 19.45 4.76L21 9.5C21 11.16 19.66 12.5 18 12.5C16.62 12.5 15.45 11.56 15.11 10.29C15.09 10.15 14.91 10.15 14.89 10.29C14.55 11.56 13.38 12.5 12 12.5C10.62 12.5 9.45 11.56 9.11 10.29C9.09 10.15 8.91 10.15 8.89 10.29C8.55 11.56 7.38 12.5 6 12.5C4.34 12.5 3 11.16 3 9.5L4.55 4.76Q4.8 4 5.6 4ZM5 12.5V18.5Q5 20 6.5 20H17.5Q19 20 19 18.5V12.5M10 20V16H14V20");
/// Shop, filled.
pub const STORE_SOLID: Icon = Icon::layers("Shop, filled", &[Layer::solid("M5.6 4L18.4 4Q19.2 4 19.45 4.76L21 9.5C21 11.16 19.66 12.5 18 12.5C16.62 12.5 15.45 11.56 15.11 10.29C15.09 10.15 14.91 10.15 14.89 10.29C14.55 11.56 13.38 12.5 12 12.5C10.62 12.5 9.45 11.56 9.11 10.29C9.09 10.15 8.91 10.15 8.89 10.29C8.55 11.56 7.38 12.5 6 12.5C4.34 12.5 3 11.16 3 9.5L4.55 4.76Q4.8 4 5.6 4Z"), Layer::line("M5.6 4L18.4 4Q19.2 4 19.45 4.76L21 9.5C21 11.16 19.66 12.5 18 12.5C16.62 12.5 15.45 11.56 15.11 10.29C15.09 10.15 14.91 10.15 14.89 10.29C14.55 11.56 13.38 12.5 12 12.5C10.62 12.5 9.45 11.56 9.11 10.29C9.09 10.15 8.91 10.15 8.89 10.29C8.55 11.56 7.38 12.5 6 12.5C4.34 12.5 3 11.16 3 9.5L4.55 4.76Q4.8 4 5.6 4Z"), Layer::line("M5 12.5V18.5Q5 20 6.5 20H17.5Q19 20 19 18.5V12.5M10 20V16H14V20")]);
/// Strikethrough.
pub const STRIKETHROUGH: Icon = Icon::line("Strikethrough", "M4 12H20M17 7.5Q16 4.3 12 4.3Q7 4.3 7 8Q7 10.5 10 12M7 16Q7.5 19.7 12.3 19.7Q17 19.7 17 16Q17 14 15.5 12.8");
/// Subtitles.
pub const SUBTITLES: Icon = Icon::line("Subtitles", "M5.5 5H18.5Q21 5 21 7.5V16.5Q21 19 18.5 19H5.5Q3 19 3 16.5V7.5Q3 5 5.5 5ZM6.7 11H9M12 11H17.3M6.7 15H12M15 15H17.3");
/// Subtitles, off.
pub const SUBTITLES_OFF: Icon = Icon::layers("Subtitles, off", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V16.5Q21 19 18.5 19H5.5Q3 19 3 16.5V7.5Q3 5 5.5 5ZM6.7 11H9M12 11H17.3M6.7 15H12M15 15H17.3"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Subtitles, filled.
pub const SUBTITLES_SOLID: Icon = Icon::layers("Subtitles, filled", &[Layer::solid("M5.5 5H18.5Q21 5 21 7.5V16.5Q21 19 18.5 19H5.5Q3 19 3 16.5V7.5Q3 5 5.5 5Z"), Layer::line("M5.5 5H18.5Q21 5 21 7.5V16.5Q21 19 18.5 19H5.5Q3 19 3 16.5V7.5Q3 5 5.5 5Z"), Layer::line("M6.7 11H9M12 11H17.3M6.7 15H12M15 15H17.3").width(1.8).cut()]);
/// Light.
pub const SUN: Icon = Icon::line("Light", "M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12ZM12 2.5V4.5M12 19.5V21.5M2.5 12H4.5M19.5 12H21.5M5.3 5.3L6.7 6.7M17.3 17.3L18.7 18.7M18.7 5.3L17.3 6.7M6.7 17.3L5.3 18.7");
/// Light, off.
pub const SUN_OFF: Icon = Icon::layers("Light, off", &[Layer::line("M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12ZM12 2.5V4.5M12 19.5V21.5M2.5 12H4.5M19.5 12H21.5M5.3 5.3L6.7 6.7M17.3 17.3L18.7 18.7M18.7 5.3L17.3 6.7M6.7 17.3L5.3 18.7"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Light, filled.
pub const SUN_SOLID: Icon = Icon::layers("Light, filled", &[Layer::solid("M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12Z"), Layer::line("M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12Z"), Layer::line("M12 2.5V4.5M12 19.5V21.5M2.5 12H4.5M19.5 12H21.5M5.3 5.3L6.7 6.7M17.3 17.3L18.7 18.7M18.7 5.3L17.3 6.7M6.7 17.3L5.3 18.7")]);
/// Sunrise.
pub const SUNRISE: Icon = Icon::line("Sunrise", "M3 19.5H21M6.5 16A5.5 5.5 0 0 1 17.5 16M12 3V8M9.5 5.5L12 3L14.5 5.5M4 10L5 11M20 10L19 11");
/// Sunset.
pub const SUNSET: Icon = Icon::line("Sunset", "M3 19.5H21M6.5 16A5.5 5.5 0 0 1 17.5 16M12 3V8M9.5 5.5L12 8L14.5 5.5M4 10L5 11M20 10L19 11");
/// Surprised.
pub const SURPRISED: Icon = Icon::line("Surprised", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM10.4 15.3A1.6 1.6 0 1 0 13.6 15.3A1.6 1.6 0 1 0 10.4 15.3ZM9 9.5H9.1M15 9.5H15.1");
/// Surprised, filled.
pub const SURPRISED_SOLID: Icon = Icon::layers("Surprised, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M10.4 15.3A1.6 1.6 0 1 0 13.6 15.3A1.6 1.6 0 1 0 10.4 15.3ZM9 9.5H9.1M15 9.5H15.1").width(1.8).cut()]);
/// Swap.
pub const SWAP: Icon = Icon::line("Swap", "M4 7.5H20M16.5 4L20 7.5L16.5 11M20 16.5H4M7.5 13L4 16.5L7.5 20");
/// Synchronize.
pub const SYNC: Icon = Icon::line("Synchronize", "M20 11A8 8 0 0 0 5.5 7.5L4 9.5M4 4.5V9.5H9M4 13A8 8 0 0 0 18.5 16.5L20 14.5M20 19.5V14.5H15");
/// Table.
pub const TABLE: Icon = Icon::line("Table", "M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5");
/// Table, problem.
pub const TABLE_ALERT: Icon = Icon::layers("Table, problem", &[Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Table, done.
pub const TABLE_CHECK: Icon = Icon::layers("Table, done", &[Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Table, later.
pub const TABLE_CLOCK: Icon = Icon::layers("Table, later", &[Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Table, discard.
pub const TABLE_CLOSE: Icon = Icon::layers("Table, discard", &[Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Table, download.
pub const TABLE_DOWNLOAD: Icon = Icon::layers("Table, download", &[Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Table, remove.
pub const TABLE_MINUS: Icon = Icon::layers("Table, remove", &[Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Table, add.
pub const TABLE_PLUS: Icon = Icon::layers("Table, add", &[Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Table, search.
pub const TABLE_SEARCH: Icon = Icon::layers("Table, search", &[Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Table, share.
pub const TABLE_SHARE: Icon = Icon::layers("Table, share", &[Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Table, filled.
pub const TABLE_SOLID: Icon = Icon::layers("Table, filled", &[Layer::solid("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5Z"), Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5Z"), Layer::line("M3 9.5H21M3 14.5H21M9.5 9.5V19.5").width(1.8).cut()]);
/// Table, upload.
pub const TABLE_UPLOAD: Icon = Icon::layers("Table, upload", &[Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Tablet.
pub const TABLET: Icon = Icon::line("Tablet", "M7.2 3H16.8Q19 3 19 5.2V18.8Q19 21 16.8 21H7.2Q5 21 5 18.8V5.2Q5 3 7.2 3ZM11 17.8H13");
/// Tablet, filled.
pub const TABLET_SOLID: Icon = Icon::layers("Tablet, filled", &[Layer::solid("M7.2 3H16.8Q19 3 19 5.2V18.8Q19 21 16.8 21H7.2Q5 21 5 18.8V5.2Q5 3 7.2 3Z"), Layer::line("M7.2 3H16.8Q19 3 19 5.2V18.8Q19 21 16.8 21H7.2Q5 21 5 18.8V5.2Q5 3 7.2 3Z"), Layer::line("M11 17.8H13").width(1.8).cut()]);
/// Tag.
pub const TAG: Icon = Icon::line("Tag", "M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1");
/// Tag, problem.
pub const TAG_ALERT: Icon = Icon::layers("Tag, problem", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Tag, done.
pub const TAG_CHECK: Icon = Icon::layers("Tag, done", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Tag, later.
pub const TAG_CLOCK: Icon = Icon::layers("Tag, later", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Tag, discard.
pub const TAG_CLOSE: Icon = Icon::layers("Tag, discard", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Tag, download.
pub const TAG_DOWNLOAD: Icon = Icon::layers("Tag, download", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Tag, remove.
pub const TAG_MINUS: Icon = Icon::layers("Tag, remove", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Tag, off.
pub const TAG_OFF: Icon = Icon::layers("Tag, off", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::line("M20 4L4 20").width(5.2).cut(), Layer::line("M20 4L4 20")]);
/// Tag, add.
pub const TAG_PLUS: Icon = Icon::layers("Tag, add", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Tag, search.
pub const TAG_SEARCH: Icon = Icon::layers("Tag, search", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Tag, share.
pub const TAG_SHARE: Icon = Icon::layers("Tag, share", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Tag, filled.
pub const TAG_SOLID: Icon = Icon::layers("Tag, filled", &[Layer::solid("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5Z"), Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5Z"), Layer::line("M8 8H8.1").width(1.8).cut()]);
/// Tag, upload.
pub const TAG_UPLOAD: Icon = Icon::layers("Tag, upload", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Target.
pub const TARGET: Icon = Icon::line("Target", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM7 12A5 5 0 1 0 17 12A5 5 0 1 0 7 12ZM12 12H12.1");
/// People.
pub const TEAM: Icon = Icon::solid("People", "M5 8A3.6 3.6 0 1 0 12.2 8A3.6 3.6 0 1 0 5 8ZM1.8 18.6Q1.8 13.6 8.6 13.6T15.4 18.6Q15.4 20 14 20H3.2Q1.8 20 1.8 18.6ZM14 11.2A3.4 3.4 0 1 0 14 4.8A5.6 5.6 0 0 1 14 11.2ZM17.4 20H20.8Q22.2 20 22.2 18.6Q22.2 14 16 13.6Q17.6 15.4 17.6 18.4Q17.6 19.3 17.4 20Z");
/// Television.
pub const TELEVISION: Icon = Icon::line("Television", "M5.2 6.5H18.8Q21 6.5 21 8.7V16.3Q21 18.5 18.8 18.5H5.2Q3 18.5 3 16.3V8.7Q3 6.5 5.2 6.5ZM8 2.8L12 6.5L16 2.8M7.5 21.2H16.5");
/// Television, filled.
pub const TELEVISION_SOLID: Icon = Icon::layers("Television, filled", &[Layer::solid("M5.2 6.5H18.8Q21 6.5 21 8.7V16.3Q21 18.5 18.8 18.5H5.2Q3 18.5 3 16.3V8.7Q3 6.5 5.2 6.5Z"), Layer::line("M5.2 6.5H18.8Q21 6.5 21 8.7V16.3Q21 18.5 18.8 18.5H5.2Q3 18.5 3 16.3V8.7Q3 6.5 5.2 6.5Z"), Layer::line("M8 2.8L12 6.5L16 2.8M7.5 21.2H16.5")]);
/// Camping.
pub const TENT: Icon = Icon::line("Camping", "M12.67 5.11L20.63 18.39C21.07 19.11 20.85 19.5 20 19.5L4 19.5C3.15 19.5 2.93 19.11 3.37 18.39L11.33 5.11C11.79 4.36 12.21 4.36 12.67 5.11ZM8.5 19.5L12 13L15.5 19.5");
/// Camping, filled.
pub const TENT_SOLID: Icon = Icon::layers("Camping, filled", &[Layer::solid("M12.67 5.11L20.63 18.39C21.07 19.11 20.85 19.5 20 19.5L4 19.5C3.15 19.5 2.93 19.11 3.37 18.39L11.33 5.11C11.79 4.36 12.21 4.36 12.67 5.11Z"), Layer::line("M12.67 5.11L20.63 18.39C21.07 19.11 20.85 19.5 20 19.5L4 19.5C3.15 19.5 2.93 19.11 3.37 18.39L11.33 5.11C11.79 4.36 12.21 4.36 12.67 5.11Z"), Layer::line("M8.5 19.5L12 13L15.5 19.5").width(1.8).cut()]);
/// Terminal.
pub const TERMINAL: Icon = Icon::line("Terminal", "M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM7 9L10 12L7 15M12.5 15H16.5");
/// Terminal, filled.
pub const TERMINAL_SOLID: Icon = Icon::layers("Terminal, filled", &[Layer::solid("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5Z"), Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5Z"), Layer::line("M7 9L10 12L7 15M12.5 15H16.5").width(1.8).cut()]);
/// Text.
pub const TEXT: Icon = Icon::line("Text", "M5 7.5V5H19V7.5M12 5V19.5M9 19.5H15");
/// Text size.
pub const TEXT_SIZE: Icon = Icon::line("Text size", "M3 7V5H15V7M9 5V19M7 19H11M14.5 13.5V12H21.5V13.5M18 12V19");
/// Temperature.
pub const THERMOMETER: Icon = Icon::line("Temperature", "M9.3 14V5.5A2.7 2.7 0 0 1 14.7 5.5V14A4.5 4.5 0 1 1 9.3 14ZM12 9V17.5");
/// Temperature, filled.
pub const THERMOMETER_SOLID: Icon = Icon::layers("Temperature, filled", &[Layer::solid("M9.3 14V5.5A2.7 2.7 0 0 1 14.7 5.5V14A4.5 4.5 0 1 1 9.3 14Z"), Layer::line("M9.3 14V5.5A2.7 2.7 0 0 1 14.7 5.5V14A4.5 4.5 0 1 1 9.3 14Z"), Layer::line("M12 9V17.5").width(1.8).cut()]);
/// Bad.
pub const THUMBS_DOWN: Icon = Icon::line("Bad", "M4.4 13.5L6.6 13.5Q7.5 13.5 7.95 14.28L11.05 19.72Q11.5 20.5 12.39 20.41Q14.42 19.92 14 17L13.68 15.38Q13.5 14.5 14.4 14.5L18.5 14.5Q20.8 14.5 20.4 12.2L19.2 6Q18.8 4 16.8 4L4.4 4Q3.5 4 3.5 4.9L3.5 12.6Q3.5 13.5 4.4 13.5ZM7.5 13.5V4");
/// Bad, filled.
pub const THUMBS_DOWN_SOLID: Icon = Icon::layers("Bad, filled", &[Layer::solid("M4.4 13.5L6.6 13.5Q7.5 13.5 7.95 14.28L11.05 19.72Q11.5 20.5 12.39 20.41Q14.42 19.92 14 17L13.68 15.38Q13.5 14.5 14.4 14.5L18.5 14.5Q20.8 14.5 20.4 12.2L19.2 6Q18.8 4 16.8 4L4.4 4Q3.5 4 3.5 4.9L3.5 12.6Q3.5 13.5 4.4 13.5Z"), Layer::line("M4.4 13.5L6.6 13.5Q7.5 13.5 7.95 14.28L11.05 19.72Q11.5 20.5 12.39 20.41Q14.42 19.92 14 17L13.68 15.38Q13.5 14.5 14.4 14.5L18.5 14.5Q20.8 14.5 20.4 12.2L19.2 6Q18.8 4 16.8 4L4.4 4Q3.5 4 3.5 4.9L3.5 12.6Q3.5 13.5 4.4 13.5Z"), Layer::line("M7.5 13.5V4").width(1.8).cut()]);
/// Good.
pub const THUMBS_UP: Icon = Icon::line("Good", "M4.4 10.5L6.6 10.5Q7.5 10.5 7.95 9.72L11.05 4.28Q11.5 3.5 12.39 3.59Q14.42 4.08 14 7L13.68 8.62Q13.5 9.5 14.4 9.5L18.5 9.5Q20.8 9.5 20.4 11.8L19.2 18Q18.8 20 16.8 20L4.4 20Q3.5 20 3.5 19.1L3.5 11.4Q3.5 10.5 4.4 10.5ZM7.5 10.5V20");
/// Good, filled.
pub const THUMBS_UP_SOLID: Icon = Icon::layers("Good, filled", &[Layer::solid("M4.4 10.5L6.6 10.5Q7.5 10.5 7.95 9.72L11.05 4.28Q11.5 3.5 12.39 3.59Q14.42 4.08 14 7L13.68 8.62Q13.5 9.5 14.4 9.5L18.5 9.5Q20.8 9.5 20.4 11.8L19.2 18Q18.8 20 16.8 20L4.4 20Q3.5 20 3.5 19.1L3.5 11.4Q3.5 10.5 4.4 10.5Z"), Layer::line("M4.4 10.5L6.6 10.5Q7.5 10.5 7.95 9.72L11.05 4.28Q11.5 3.5 12.39 3.59Q14.42 4.08 14 7L13.68 8.62Q13.5 9.5 14.4 9.5L18.5 9.5Q20.8 9.5 20.4 11.8L19.2 18Q18.8 20 16.8 20L4.4 20Q3.5 20 3.5 19.1L3.5 11.4Q3.5 10.5 4.4 10.5Z"), Layer::line("M7.5 10.5V20").width(1.8).cut()]);
/// Ticket.
pub const TICKET: Icon = Icon::line("Ticket", "M3 7.5Q3 6 4.5 6H19.5Q21 6 21 7.5V9.5A2.5 2.5 0 0 0 21 14.5V16.5Q21 18 19.5 18H4.5Q3 18 3 16.5V14.5A2.5 2.5 0 0 0 3 9.5ZM14 7V8M14 11.5V12.5M14 16V17");
/// Ticket, filled.
pub const TICKET_SOLID: Icon = Icon::layers("Ticket, filled", &[Layer::solid("M3 7.5Q3 6 4.5 6H19.5Q21 6 21 7.5V9.5A2.5 2.5 0 0 0 21 14.5V16.5Q21 18 19.5 18H4.5Q3 18 3 16.5V14.5A2.5 2.5 0 0 0 3 9.5Z"), Layer::line("M3 7.5Q3 6 4.5 6H19.5Q21 6 21 7.5V9.5A2.5 2.5 0 0 0 21 14.5V16.5Q21 18 19.5 18H4.5Q3 18 3 16.5V14.5A2.5 2.5 0 0 0 3 9.5Z"), Layer::line("M14 7V8M14 11.5V12.5M14 16V17").width(1.8).cut()]);
/// Timer.
pub const TIMER: Icon = Icon::line("Timer", "M4.5 13.5A7.5 7.5 0 1 0 19.5 13.5A7.5 7.5 0 1 0 4.5 13.5ZM12 9.5V13.5M9.5 2.8H14.5M18.5 7L20 5.5");
/// Timer, filled.
pub const TIMER_SOLID: Icon = Icon::layers("Timer, filled", &[Layer::solid("M4.5 13.5A7.5 7.5 0 1 0 19.5 13.5A7.5 7.5 0 1 0 4.5 13.5Z"), Layer::line("M4.5 13.5A7.5 7.5 0 1 0 19.5 13.5A7.5 7.5 0 1 0 4.5 13.5Z"), Layer::line("M12 9.5V13.5").width(1.8).cut(), Layer::line("M9.5 2.8H14.5M18.5 7L20 5.5")]);
/// Switch.
pub const TOGGLE: Icon = Icon::line("Switch", "M8 6.5H16Q21.5 6.5 21.5 12V12Q21.5 17.5 16 17.5H8Q2.5 17.5 2.5 12V12Q2.5 6.5 8 6.5ZM13.8 12A2.2 2.2 0 1 0 18.2 12A2.2 2.2 0 1 0 13.8 12Z");
/// Switch, filled.
pub const TOGGLE_SOLID: Icon = Icon::layers("Switch, filled", &[Layer::solid("M8 6.5H16Q21.5 6.5 21.5 12V12Q21.5 17.5 16 17.5H8Q2.5 17.5 2.5 12V12Q2.5 6.5 8 6.5Z"), Layer::line("M8 6.5H16Q21.5 6.5 21.5 12V12Q21.5 17.5 16 17.5H8Q2.5 17.5 2.5 12V12Q2.5 6.5 8 6.5Z"), Layer::line("M13.8 12A2.2 2.2 0 1 0 18.2 12A2.2 2.2 0 1 0 13.8 12Z").width(1.8).cut()]);
/// Tools.
pub const TOOLBOX: Icon = Icon::line("Tools", "M5 8H19Q21 8 21 10V18Q21 20 19 20H5Q3 20 3 18V10Q3 8 5 8ZM8.5 8V5.5Q8.5 4 10 4H14Q15.5 4 15.5 5.5V8M3 13.5H21M8.5 12V15M15.5 12V15");
/// Tools, filled.
pub const TOOLBOX_SOLID: Icon = Icon::layers("Tools, filled", &[Layer::solid("M5 8H19Q21 8 21 10V18Q21 20 19 20H5Q3 20 3 18V10Q3 8 5 8Z"), Layer::line("M5 8H19Q21 8 21 10V18Q21 20 19 20H5Q3 20 3 18V10Q3 8 5 8Z"), Layer::line("M3 13.5H21M8.5 12V15M15.5 12V15").width(1.8).cut(), Layer::line("M8.5 8V5.5Q8.5 4 10 4H14Q15.5 4 15.5 5.5V8")]);
/// Dentist.
pub const TOOTH: Icon = Icon::line("Dentist", "M7.5 3.5Q10 3.5 12 4.8Q14 3.5 16.5 3.5Q20 4 19.5 8.5Q19 11 18 13Q17.5 20.5 15.5 20.5T13.5 15.5Q12 13.5 10.5 15.5T8.5 20.5Q6.5 20.5 6 13Q5 11 4.5 8.5Q4 4 7.5 3.5Z");
/// Dentist, filled.
pub const TOOTH_SOLID: Icon = Icon::layers("Dentist, filled", &[Layer::solid("M7.5 3.5Q10 3.5 12 4.8Q14 3.5 16.5 3.5Q20 4 19.5 8.5Q19 11 18 13Q17.5 20.5 15.5 20.5T13.5 15.5Q12 13.5 10.5 15.5T8.5 20.5Q6.5 20.5 6 13Q5 11 4.5 8.5Q4 4 7.5 3.5Z"), Layer::line("M7.5 3.5Q10 3.5 12 4.8Q14 3.5 16.5 3.5Q20 4 19.5 8.5Q19 11 18 13Q17.5 20.5 15.5 20.5T13.5 15.5Q12 13.5 10.5 15.5T8.5 20.5Q6.5 20.5 6 13Q5 11 4.5 8.5Q4 4 7.5 3.5Z")]);
/// Storm.
pub const TORNADO: Icon = Icon::line("Storm", "M4 4.5H20M6 8.6H18M9 12.7H17M11 16.8H15M12.5 20.8H12.6");
/// Traffic light.
pub const TRAFFIC_LIGHT: Icon = Icon::line("Traffic light", "M10 2.8H14Q17 2.8 17 5.8V18.2Q17 21.2 14 21.2H10Q7 21.2 7 18.2V5.8Q7 2.8 10 2.8ZM12 7H12.1M12 12H12.1M12 17H12.1");
/// Traffic light, filled.
pub const TRAFFIC_LIGHT_SOLID: Icon = Icon::layers("Traffic light, filled", &[Layer::solid("M10 2.8H14Q17 2.8 17 5.8V18.2Q17 21.2 14 21.2H10Q7 21.2 7 18.2V5.8Q7 2.8 10 2.8Z"), Layer::line("M10 2.8H14Q17 2.8 17 5.8V18.2Q17 21.2 14 21.2H10Q7 21.2 7 18.2V5.8Q7 2.8 10 2.8Z"), Layer::line("M12 7H12.1M12 12H12.1M12 17H12.1").width(1.8).cut()]);
/// Train.
pub const TRAIN: Icon = Icon::line("Train", "M8.5 3H15.5Q18.5 3 18.5 6V14Q18.5 17 15.5 17H8.5Q5.5 17 5.5 14V6Q5.5 3 8.5 3ZM5.5 10.3H18.5M9 13.8H9.1M15 13.8H15.1M9 17L6.5 21M15 17L17.5 21");
/// Train, filled.
pub const TRAIN_SOLID: Icon = Icon::layers("Train, filled", &[Layer::solid("M8.5 3H15.5Q18.5 3 18.5 6V14Q18.5 17 15.5 17H8.5Q5.5 17 5.5 14V6Q5.5 3 8.5 3Z"), Layer::line("M8.5 3H15.5Q18.5 3 18.5 6V14Q18.5 17 15.5 17H8.5Q5.5 17 5.5 14V6Q5.5 3 8.5 3Z"), Layer::line("M5.5 10.3H18.5M9 13.8H9.1M15 13.8H15.1").width(1.8).cut(), Layer::line("M9 17L6.5 21M15 17L17.5 21")]);
/// Translate.
pub const TRANSLATE: Icon = Icon::line("Translate", "M3 6H13M8 3.5V6M11 6Q9.5 12 3.5 14.5M5.5 8.5Q7.5 12.5 11.5 14M12.5 20.5L16.5 11L20.5 20.5M13.8 17.5H19.2");
/// Delete.
pub const TRASH: Icon = Icon::line("Delete", "M4 6.5H20M9 6.5V5Q9 3.5 10.5 3.5H13.5Q15 3.5 15 5V6.5M6 6.5L6.9 19Q7 20.5 8.5 20.5H15.5Q17 20.5 17.1 19L18 6.5M10 10.5V16.5M14 10.5V16.5");
/// Delete, filled.
pub const TRASH_SOLID: Icon = Icon::layers("Delete, filled", &[Layer::solid("M6 6.5L6.9 19Q7 20.5 8.5 20.5H15.5Q17 20.5 17.1 19L18 6.5"), Layer::line("M6 6.5L6.9 19Q7 20.5 8.5 20.5H15.5Q17 20.5 17.1 19L18 6.5"), Layer::line("M10 10.5V16.5M14 10.5V16.5").width(1.8).cut(), Layer::line("M4 6.5H20M9 6.5V5Q9 3.5 10.5 3.5H13.5Q15 3.5 15 5V6.5")]);
/// Tree.
pub const TREE: Icon = Icon::line("Tree", "M12.67 3.57L17.38 9.7C17.74 10.17 17.58 10.5 16.99 10.5L16.81 10.5C16.2 10.5 16.04 10.83 16.39 11.32L19.86 16.11C20.24 16.64 20.06 17 19.4 17L4.6 17C3.94 17 3.76 16.64 4.14 16.11L7.61 11.32C7.96 10.83 7.8 10.5 7.19 10.5L7.01 10.5C6.42 10.5 6.26 10.17 6.62 9.7L11.33 3.57Q12 2.7 12.67 3.57ZM12 17V21.3");
/// Tree, filled.
pub const TREE_SOLID: Icon = Icon::layers("Tree, filled", &[Layer::solid("M12.67 3.57L17.38 9.7C17.74 10.17 17.58 10.5 16.99 10.5L16.81 10.5C16.2 10.5 16.04 10.83 16.39 11.32L19.86 16.11C20.24 16.64 20.06 17 19.4 17L4.6 17C3.94 17 3.76 16.64 4.14 16.11L7.61 11.32C7.96 10.83 7.8 10.5 7.19 10.5L7.01 10.5C6.42 10.5 6.26 10.17 6.62 9.7L11.33 3.57Q12 2.7 12.67 3.57Z"), Layer::line("M12.67 3.57L17.38 9.7C17.74 10.17 17.58 10.5 16.99 10.5L16.81 10.5C16.2 10.5 16.04 10.83 16.39 11.32L19.86 16.11C20.24 16.64 20.06 17 19.4 17L4.6 17C3.94 17 3.76 16.64 4.14 16.11L7.61 11.32C7.96 10.83 7.8 10.5 7.19 10.5L7.01 10.5C6.42 10.5 6.26 10.17 6.62 9.7L11.33 3.57Q12 2.7 12.67 3.57Z"), Layer::line("M12 17V21.3")]);
/// Falling.
pub const TREND_DOWN: Icon = Icon::line("Falling", "M3.5 7L9 12.5L13 8.5L20.5 16M15 16.5H20.5V11");
/// Rising.
pub const TREND_UP: Icon = Icon::line("Rising", "M3.5 17L9 11.5L13 15.5L20.5 8M15 7.5H20.5V13");
/// Triangle.
pub const TRIANGLE: Icon = Icon::line("Triangle", "M13.3 5.25L20.2 17.25C21.06 18.74 20.62 19.5 18.9 19.5L5.1 19.5C3.38 19.5 2.94 18.74 3.8 17.25L10.7 5.25C11.56 3.77 12.44 3.77 13.3 5.25Z");
/// Triangle, filled.
pub const TRIANGLE_SOLID: Icon = Icon::layers("Triangle, filled", &[Layer::solid("M13.3 5.25L20.2 17.25C21.06 18.74 20.62 19.5 18.9 19.5L5.1 19.5C3.38 19.5 2.94 18.74 3.8 17.25L10.7 5.25C11.56 3.77 12.44 3.77 13.3 5.25Z"), Layer::line("M13.3 5.25L20.2 17.25C21.06 18.74 20.62 19.5 18.9 19.5L5.1 19.5C3.38 19.5 2.94 18.74 3.8 17.25L10.7 5.25C11.56 3.77 12.44 3.77 13.3 5.25Z")]);
/// Trophy.
pub const TROPHY: Icon = Icon::line("Trophy", "M7.8 3.5L16.2 3.5Q17 3.5 17 4.3L17 9.5C17 12.26 14.76 14.5 12 14.5C9.24 14.5 7 12.26 7 9.5L7 4.3Q7 3.5 7.8 3.5ZM7 5.5H3.5V7Q3.5 10.5 7.3 11M17 5.5H20.5V7Q20.5 10.5 16.7 11M12 14.5V18M9.5 20.5Q9.5 18 12 18T14.5 20.5M8 20.5H16");
/// Trophy, filled.
pub const TROPHY_SOLID: Icon = Icon::layers("Trophy, filled", &[Layer::solid("M7.8 3.5L16.2 3.5Q17 3.5 17 4.3L17 9.5C17 12.26 14.76 14.5 12 14.5C9.24 14.5 7 12.26 7 9.5L7 4.3Q7 3.5 7.8 3.5Z"), Layer::line("M7.8 3.5L16.2 3.5Q17 3.5 17 4.3L17 9.5C17 12.26 14.76 14.5 12 14.5C9.24 14.5 7 12.26 7 9.5L7 4.3Q7 3.5 7.8 3.5Z"), Layer::line("M7 5.5H3.5V7Q3.5 10.5 7.3 11M17 5.5H20.5V7Q20.5 10.5 16.7 11M12 14.5V18M9.5 20.5Q9.5 18 12 18T14.5 20.5M8 20.5H16")]);
/// Delivery.
pub const TRUCK: Icon = Icon::line("Delivery", "M3.5 6H13Q14 6 14 7V16.5H3.5Q2.5 16.5 2.5 15.5V7Q2.5 6 3.5 6ZM14.8 10L17.2 10Q18 10 18.57 10.57L20.93 12.93Q21.5 13.5 21.5 14.3L21.5 15.7Q21.5 16.5 20.7 16.5L14.8 16.5Q14 16.5 14 15.7L14 10.8Q14 10 14.8 10ZM14 10V16.5M5 17.3A2 2 0 1 0 9 17.3A2 2 0 1 0 5 17.3ZM15.5 17.3A2 2 0 1 0 19.5 17.3A2 2 0 1 0 15.5 17.3Z");
/// Delivery, filled.
pub const TRUCK_SOLID: Icon = Icon::layers("Delivery, filled", &[Layer::solid("M3.5 6H13Q14 6 14 7V16.5H3.5Q2.5 16.5 2.5 15.5V7Q2.5 6 3.5 6ZM14.8 10L17.2 10Q18 10 18.57 10.57L20.93 12.93Q21.5 13.5 21.5 14.3L21.5 15.7Q21.5 16.5 20.7 16.5L14.8 16.5Q14 16.5 14 15.7L14 10.8Q14 10 14.8 10Z"), Layer::line("M3.5 6H13Q14 6 14 7V16.5H3.5Q2.5 16.5 2.5 15.5V7Q2.5 6 3.5 6ZM14.8 10L17.2 10Q18 10 18.57 10.57L20.93 12.93Q21.5 13.5 21.5 14.3L21.5 15.7Q21.5 16.5 20.7 16.5L14.8 16.5Q14 16.5 14 15.7L14 10.8Q14 10 14.8 10Z"), Layer::line("M14 10V16.5").width(1.8).cut(), Layer::line("M5 17.3A2 2 0 1 0 9 17.3A2 2 0 1 0 5 17.3ZM15.5 17.3A2 2 0 1 0 19.5 17.3A2 2 0 1 0 15.5 17.3Z").width(4.6).cut(), Layer::line("M5 17.3A2 2 0 1 0 9 17.3A2 2 0 1 0 5 17.3ZM15.5 17.3A2 2 0 1 0 19.5 17.3A2 2 0 1 0 15.5 17.3Z")]);
/// Umbrella.
pub const UMBRELLA: Icon = Icon::line("Umbrella", "M3.03 11.7C3.44 7.1 7.3 3.5 12 3.5C16.7 3.5 20.56 7.1 20.97 11.7Q21 12.5 20.2 12.5L3.8 12.5Q3 12.5 3.03 11.7ZM12 12.5V18.5A2 2 0 0 0 16 18.5");
/// Umbrella, filled.
pub const UMBRELLA_SOLID: Icon = Icon::layers("Umbrella, filled", &[Layer::solid("M3.03 11.7C3.44 7.1 7.3 3.5 12 3.5C16.7 3.5 20.56 7.1 20.97 11.7Q21 12.5 20.2 12.5L3.8 12.5Q3 12.5 3.03 11.7Z"), Layer::line("M3.03 11.7C3.44 7.1 7.3 3.5 12 3.5C16.7 3.5 20.56 7.1 20.97 11.7Q21 12.5 20.2 12.5L3.8 12.5Q3 12.5 3.03 11.7Z"), Layer::line("M12 12.5V18.5A2 2 0 0 0 16 18.5")]);
/// Underline.
pub const UNDERLINE: Icon = Icon::line("Underline", "M6.5 4V10.5A5.5 5.5 0 0 0 17.5 10.5V4M5 20.5H19");
/// Undo.
pub const UNDO: Icon = Icon::line("Undo", "M8 4.5L3.5 9L8 13.5M3.5 9H14.5A5.5 5.5 0 0 1 14.5 20H8.5");
/// Unlocked.
pub const UNLOCK: Icon = Icon::line("Unlocked", "M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5ZM8 10.5V7A4 4 0 0 1 15.6 5.3");
/// Unlocked, filled.
pub const UNLOCK_SOLID: Icon = Icon::layers("Unlocked, filled", &[Layer::solid("M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5Z"), Layer::line("M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5Z"), Layer::line("M8 10.5V7A4 4 0 0 1 15.6 5.3")]);
/// Upload.
pub const UPLOAD: Icon = Icon::line("Upload", "M12 15.5V4M7.5 8.2L12 3.8L16.5 8.2M4.5 20H19.5");
/// USB drive.
pub const USB_DRIVE: Icon = Icon::line("USB drive", "M9.5 10H14.5Q16.5 10 16.5 12V19Q16.5 21 14.5 21H9.5Q7.5 21 7.5 19V12Q7.5 10 9.5 10ZM9.5 10V3.5H14.5V10");
/// USB drive, filled.
pub const USB_DRIVE_SOLID: Icon = Icon::layers("USB drive, filled", &[Layer::solid("M9.5 10H14.5Q16.5 10 16.5 12V19Q16.5 21 14.5 21H9.5Q7.5 21 7.5 19V12Q7.5 10 9.5 10Z"), Layer::line("M9.5 10H14.5Q16.5 10 16.5 12V19Q16.5 21 14.5 21H9.5Q7.5 21 7.5 19V12Q7.5 10 9.5 10Z"), Layer::line("M9.5 10V3.5H14.5V10")]);
/// Person.
pub const USER: Icon = Icon::solid("Person", "M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z");
/// Person, problem.
pub const USER_ALERT: Icon = Icon::layers("Person, problem", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Person, done.
pub const USER_CHECK: Icon = Icon::layers("Person, done", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Person, later.
pub const USER_CLOCK: Icon = Icon::layers("Person, later", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Person, discard.
pub const USER_CLOSE: Icon = Icon::layers("Person, discard", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Person, download.
pub const USER_DOWNLOAD: Icon = Icon::layers("Person, download", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Person, favorite.
pub const USER_HEART: Icon = Icon::layers("Person, favorite", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Person, outline.
pub const USER_LINE: Icon = Icon::line("Person, outline", "M8.4 7.95C8.4 9.94 10.01 11.55 12 11.55C13.99 11.55 15.6 9.94 15.6 7.95C15.6 5.96 13.99 4.35 12 4.35C10.01 4.35 8.4 5.96 8.4 7.95ZM4.8 18.48C4.8 15.42 7.95 13.35 12 13.35C16.05 13.35 19.2 15.42 19.2 18.48Q19.2 19.92 17.76 19.92L6.24 19.92Q4.8 19.92 4.8 18.48Z");
/// Person, remove.
pub const USER_MINUS: Icon = Icon::layers("Person, remove", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Person, off.
pub const USER_OFF: Icon = Icon::layers("Person, off", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Person, add.
pub const USER_PLUS: Icon = Icon::layers("Person, add", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Person, search.
pub const USER_SEARCH: Icon = Icon::layers("Person, search", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Person, share.
pub const USER_SHARE: Icon = Icon::layers("Person, share", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Person, with a star.
pub const USER_STAR: Icon = Icon::layers("Person, with a star", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Person, upload.
pub const USER_UPLOAD: Icon = Icon::layers("Person, upload", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Video.
pub const VIDEO: Icon = Icon::line("Video", "M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5");
/// Video, problem.
pub const VIDEO_ALERT: Icon = Icon::layers("Video, problem", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Video, done.
pub const VIDEO_CHECK: Icon = Icon::layers("Video, done", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Video, later.
pub const VIDEO_CLOCK: Icon = Icon::layers("Video, later", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Video, discard.
pub const VIDEO_CLOSE: Icon = Icon::layers("Video, discard", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Video, download.
pub const VIDEO_DOWNLOAD: Icon = Icon::layers("Video, download", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Video, favorite.
pub const VIDEO_HEART: Icon = Icon::layers("Video, favorite", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Video, remove.
pub const VIDEO_MINUS: Icon = Icon::layers("Video, remove", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Video, off.
pub const VIDEO_OFF: Icon = Icon::layers("Video, off", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Video, add.
pub const VIDEO_PLUS: Icon = Icon::layers("Video, add", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Video, search.
pub const VIDEO_SEARCH: Icon = Icon::layers("Video, search", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Video, share.
pub const VIDEO_SHARE: Icon = Icon::layers("Video, share", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Video, filled.
pub const VIDEO_SOLID: Icon = Icon::layers("Video, filled", &[Layer::solid("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5")]);
/// Video, with a star.
pub const VIDEO_STAR: Icon = Icon::layers("Video, with a star", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Video, upload.
pub const VIDEO_UPLOAD: Icon = Icon::layers("Video, upload", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Virus.
pub const VIRUS: Icon = Icon::line("Virus", "M7 12A5 5 0 1 0 17 12A5 5 0 1 0 7 12ZM12 7V3M12 21V17M3 12H7M17 12H21M5.6 5.6L8.5 8.5M15.5 15.5L18.4 18.4M18.4 5.6L15.5 8.5M8.5 15.5L5.6 18.4M10.7 11H10.8M13.5 13H13.6");
/// Virus, filled.
pub const VIRUS_SOLID: Icon = Icon::layers("Virus, filled", &[Layer::solid("M7 12A5 5 0 1 0 17 12A5 5 0 1 0 7 12Z"), Layer::line("M7 12A5 5 0 1 0 17 12A5 5 0 1 0 7 12Z"), Layer::line("M10.7 11H10.8M13.5 13H13.6").width(1.8).cut(), Layer::line("M12 7V3M12 21V17M3 12H7M17 12H21M5.6 5.6L8.5 8.5M15.5 15.5L18.4 18.4M18.4 5.6L15.5 8.5M8.5 15.5L5.6 18.4")]);
/// Voicemail.
pub const VOICEMAIL: Icon = Icon::line("Voicemail", "M3.5 12A3.5 3.5 0 1 0 10.5 12A3.5 3.5 0 1 0 3.5 12ZM13.5 12A3.5 3.5 0 1 0 20.5 12A3.5 3.5 0 1 0 13.5 12ZM7 15.5H17");
/// Walking.
pub const WALK: Icon = Icon::line("Walking", "M11.2 4.3A1.8 1.8 0 1 0 14.8 4.3A1.8 1.8 0 1 0 11.2 4.3ZM12.5 9L11.3 14L14.5 16.5L15.5 21M11 16.5L8.3 21M12.5 9L8.5 10.5L7.5 13.5M12.5 9L15 11.8L18 12.5");
/// Wallet.
pub const WALLET: Icon = Icon::line("Wallet", "M5.5 5H18Q20 5 20 7V17.5Q20 19.5 18 19.5H5.5Q3.5 19.5 3.5 17.5V7Q3.5 5 5.5 5ZM20 10.3H16Q14 10.3 14 12.3T16 14.3H20");
/// Wallet, filled.
pub const WALLET_SOLID: Icon = Icon::layers("Wallet, filled", &[Layer::solid("M5.5 5H18Q20 5 20 7V17.5Q20 19.5 18 19.5H5.5Q3.5 19.5 3.5 17.5V7Q3.5 5 5.5 5Z"), Layer::line("M5.5 5H18Q20 5 20 7V17.5Q20 19.5 18 19.5H5.5Q3.5 19.5 3.5 17.5V7Q3.5 5 5.5 5Z"), Layer::line("M20 10.3H16Q14 10.3 14 12.3T16 14.3H20").width(1.8).cut()]);
/// Magic.
pub const WAND: Icon = Icon::line("Magic", "M4.09 17.91L13.71 8.29Q14.2 7.8 14.69 8.29L15.71 9.31Q16.2 9.8 15.71 10.29L6.09 19.91Q5.6 20.4 5.11 19.91L4.09 18.89Q3.6 18.4 4.09 17.91ZM18.3 3V6.6M16.5 4.8H20.1M20 12.2V14.8M18.7 13.5H21.3M8.5 3.4V6M7.2 4.7H9.8");
/// Magic, filled.
pub const WAND_SOLID: Icon = Icon::layers("Magic, filled", &[Layer::solid("M4.09 17.91L13.71 8.29Q14.2 7.8 14.69 8.29L15.71 9.31Q16.2 9.8 15.71 10.29L6.09 19.91Q5.6 20.4 5.11 19.91L4.09 18.89Q3.6 18.4 4.09 17.91Z"), Layer::line("M4.09 17.91L13.71 8.29Q14.2 7.8 14.69 8.29L15.71 9.31Q16.2 9.8 15.71 10.29L6.09 19.91Q5.6 20.4 5.11 19.91L4.09 18.89Q3.6 18.4 4.09 17.91Z"), Layer::line("M18.3 3V6.6M16.5 4.8H20.1M20 12.2V14.8M18.7 13.5H21.3M8.5 3.4V6M7.2 4.7H9.8")]);
/// Warning.
pub const WARNING: Icon = Icon::line("Warning", "M13.82 5.51L20.78 17.39C21.98 19.43 21.36 20.5 19 20.5L5 20.5C2.64 20.5 2.02 19.43 3.22 17.39L10.18 5.51C11.39 3.43 12.61 3.43 13.82 5.51ZM12 9.3V13.6M12 16.6H12.1");
/// Warning, filled.
pub const WARNING_SOLID: Icon = Icon::layers("Warning, filled", &[Layer::solid("M13.82 5.51L20.78 17.39C21.98 19.43 21.36 20.5 19 20.5L5 20.5C2.64 20.5 2.02 19.43 3.22 17.39L10.18 5.51C11.39 3.43 12.61 3.43 13.82 5.51Z"), Layer::line("M13.82 5.51L20.78 17.39C21.98 19.43 21.36 20.5 19 20.5L5 20.5C2.64 20.5 2.02 19.43 3.22 17.39L10.18 5.51C11.39 3.43 12.61 3.43 13.82 5.51Z"), Layer::line("M12 9.3V13.6M12 16.6H12.1").width(1.8).cut()]);
/// Laundry.
pub const WASHING_MACHINE: Icon = Icon::line("Laundry", "M6 3H18Q20 3 20 5V19Q20 21 18 21H6Q4 21 4 19V5Q4 3 6 3ZM8.2 13.7A3.8 3.8 0 1 0 15.8 13.7A3.8 3.8 0 1 0 8.2 13.7ZM7.5 6.7H7.6M11.5 6.7H16.5");
/// Laundry, filled.
pub const WASHING_MACHINE_SOLID: Icon = Icon::layers("Laundry, filled", &[Layer::solid("M6 3H18Q20 3 20 5V19Q20 21 18 21H6Q4 21 4 19V5Q4 3 6 3Z"), Layer::line("M6 3H18Q20 3 20 5V19Q20 21 18 21H6Q4 21 4 19V5Q4 3 6 3Z"), Layer::line("M8.2 13.7A3.8 3.8 0 1 0 15.8 13.7A3.8 3.8 0 1 0 8.2 13.7ZM7.5 6.7H7.6M11.5 6.7H16.5").width(1.8).cut()]);
/// Watch.
pub const WATCH: Icon = Icon::line("Watch", "M9.5 6.5H14.5Q17.5 6.5 17.5 9.5V14.5Q17.5 17.5 14.5 17.5H9.5Q6.5 17.5 6.5 14.5V9.5Q6.5 6.5 9.5 6.5ZM8.5 6.5L9.3 3H14.7L15.5 6.5M8.5 17.5L9.3 21H14.7L15.5 17.5M12 9.7V12L13.7 13");
/// Watch, filled.
pub const WATCH_SOLID: Icon = Icon::layers("Watch, filled", &[Layer::solid("M9.5 6.5H14.5Q17.5 6.5 17.5 9.5V14.5Q17.5 17.5 14.5 17.5H9.5Q6.5 17.5 6.5 14.5V9.5Q6.5 6.5 9.5 6.5Z"), Layer::line("M9.5 6.5H14.5Q17.5 6.5 17.5 9.5V14.5Q17.5 17.5 14.5 17.5H9.5Q6.5 17.5 6.5 14.5V9.5Q6.5 6.5 9.5 6.5Z"), Layer::line("M12 9.7V12L13.7 13").width(1.8).cut(), Layer::line("M8.5 6.5L9.3 3H14.7L15.5 6.5M8.5 17.5L9.3 21H14.7L15.5 17.5")]);
/// Water.
pub const WAVES: Icon = Icon::line("Water", "M3 7Q6 4 9 7T15 7T21 7M3 12.5Q6 9.5 9 12.5T15 12.5T21 12.5M3 18Q6 15 9 18T15 18T21 18");
/// Webcam.
pub const WEBCAM: Icon = Icon::line("Webcam", "M5 10A7 7 0 1 0 19 10A7 7 0 1 0 5 10ZM9.5 10A2.5 2.5 0 1 0 14.5 10A2.5 2.5 0 1 0 9.5 10ZM8 20.5H16M12 17V20.5");
/// Webcam, off.
pub const WEBCAM_OFF: Icon = Icon::layers("Webcam, off", &[Layer::line("M5 10A7 7 0 1 0 19 10A7 7 0 1 0 5 10ZM9.5 10A2.5 2.5 0 1 0 14.5 10A2.5 2.5 0 1 0 9.5 10ZM8 20.5H16M12 17V20.5"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Webcam, filled.
pub const WEBCAM_SOLID: Icon = Icon::layers("Webcam, filled", &[Layer::solid("M5 10A7 7 0 1 0 19 10A7 7 0 1 0 5 10Z"), Layer::line("M5 10A7 7 0 1 0 19 10A7 7 0 1 0 5 10Z"), Layer::line("M9.5 10A2.5 2.5 0 1 0 14.5 10A2.5 2.5 0 1 0 9.5 10Z").width(1.8).cut(), Layer::line("M8 20.5H16M12 17V20.5")]);
/// Wheelchair.
pub const WHEELCHAIR: Icon = Icon::line("Wheelchair", "M8.2 4.3A1.8 1.8 0 1 0 11.8 4.3A1.8 1.8 0 1 0 8.2 4.3ZM10 9V14.5H15L17.5 19.5H19.5M10 11.5H14.5M7.7 12A5 5 0 1 0 14.3 17.8");
/// Wi-Fi.
pub const WIFI: Icon = Icon::line("Wi-Fi", "M3 9.5Q12 1.8 21 9.5M6.3 13.2Q12 8.2 17.7 13.2M9.4 16.7Q12 14.6 14.6 16.7M12 19.8H12.1");
/// Wi-Fi, off.
pub const WIFI_OFF: Icon = Icon::layers("Wi-Fi, off", &[Layer::line("M3 9.5Q12 1.8 21 9.5M6.3 13.2Q12 8.2 17.7 13.2M9.4 16.7Q12 14.6 14.6 16.7M12 19.8H12.1"), Layer::line("M4 4L20 20").width(5.2).cut(), Layer::line("M4 4L20 20")]);
/// Wind.
pub const WIND: Icon = Icon::line("Wind", "M3 9H13A2.7 2.7 0 1 0 10.3 6.3M3 13H18A2.8 2.8 0 1 1 15.2 15.8M3 17H9A2 2 0 1 1 7 19");
/// Window.
pub const WINDOW: Icon = Icon::line("Window", "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21");
/// Window, problem.
pub const WINDOW_ALERT: Icon = Icon::layers("Window, problem", &[Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Window, done.
pub const WINDOW_CHECK: Icon = Icon::layers("Window, done", &[Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Window, later.
pub const WINDOW_CLOCK: Icon = Icon::layers("Window, later", &[Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Window, discard.
pub const WINDOW_CLOSE: Icon = Icon::layers("Window, discard", &[Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Window, download.
pub const WINDOW_DOWNLOAD: Icon = Icon::layers("Window, download", &[Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Window, remove.
pub const WINDOW_MINUS: Icon = Icon::layers("Window, remove", &[Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Window, add.
pub const WINDOW_PLUS: Icon = Icon::layers("Window, add", &[Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Window, search.
pub const WINDOW_SEARCH: Icon = Icon::layers("Window, search", &[Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Window, share.
pub const WINDOW_SHARE: Icon = Icon::layers("Window, share", &[Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Window, filled.
pub const WINDOW_SOLID: Icon = Icon::layers("Window, filled", &[Layer::solid("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M3 9H21").width(1.8).cut()]);
/// Window, upload.
pub const WINDOW_UPLOAD: Icon = Icon::layers("Window, upload", &[Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21"), Layer::solid("M12.4 18A5.6 5.6 0 1 0 23.6 18A5.6 5.6 0 1 0 12.4 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Wine.
pub const WINE: Icon = Icon::line("Wine", "M7.6 3L16.4 3Q17 3 16.95 3.6L16.5 8.5C16.5 10.99 14.49 13 12 13C9.51 13 7.5 10.99 7.5 8.5L7.05 3.6Q7 3 7.6 3ZM12 13V20.5M8 20.5H16");
/// Wine, filled.
pub const WINE_SOLID: Icon = Icon::layers("Wine, filled", &[Layer::solid("M7.6 3L16.4 3Q17 3 16.95 3.6L16.5 8.5C16.5 10.99 14.49 13 12 13C9.51 13 7.5 10.99 7.5 8.5L7.05 3.6Q7 3 7.6 3Z"), Layer::line("M7.6 3L16.4 3Q17 3 16.95 3.6L16.5 8.5C16.5 10.99 14.49 13 12 13C9.51 13 7.5 10.99 7.5 8.5L7.05 3.6Q7 3 7.6 3Z"), Layer::line("M12 13V20.5M8 20.5H16")]);
/// Winking.
pub const WINK: Icon = Icon::line("Winking", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8 14Q12 18 16 14M14 9.5H16M9 9.5H9.1");
/// Winking, filled.
pub const WINK_SOLID: Icon = Icon::layers("Winking, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8 14Q12 18 16 14M14 9.5H16M9 9.5H9.1").width(1.8).cut()]);
/// Repair.
pub const WRENCH: Icon = Icon::line("Repair", "M19.71 7.74L17.59 9.66Q17 10.2 16.43 9.63L14.37 7.57Q13.8 7 14.34 6.41L16.26 4.29C16.62 3.9 16.54 3.64 16.02 3.52C14.36 3.28 12.66 3.83 11.47 5.05C10.27 6.26 9.74 7.97 10.01 9.62Q10.2 10.4 9.63 10.97L3.9 16.7C2.96 17.64 2.96 19.16 3.9 20.1C4.84 21.04 6.36 21.04 7.3 20.1L13.03 14.37Q13.6 13.8 14.38 13.99C16.03 14.26 17.74 13.73 18.95 12.53C20.17 11.34 20.72 9.64 20.48 7.98C20.36 7.46 20.1 7.38 19.71 7.74Z");
/// Repair, filled.
pub const WRENCH_SOLID: Icon = Icon::layers("Repair, filled", &[Layer::solid("M19.71 7.74L17.59 9.66Q17 10.2 16.43 9.63L14.37 7.57Q13.8 7 14.34 6.41L16.26 4.29C16.62 3.9 16.54 3.64 16.02 3.52C14.36 3.28 12.66 3.83 11.47 5.05C10.27 6.26 9.74 7.97 10.01 9.62Q10.2 10.4 9.63 10.97L3.9 16.7C2.96 17.64 2.96 19.16 3.9 20.1C4.84 21.04 6.36 21.04 7.3 20.1L13.03 14.37Q13.6 13.8 14.38 13.99C16.03 14.26 17.74 13.73 18.95 12.53C20.17 11.34 20.72 9.64 20.48 7.98C20.36 7.46 20.1 7.38 19.71 7.74Z"), Layer::line("M19.71 7.74L17.59 9.66Q17 10.2 16.43 9.63L14.37 7.57Q13.8 7 14.34 6.41L16.26 4.29C16.62 3.9 16.54 3.64 16.02 3.52C14.36 3.28 12.66 3.83 11.47 5.05C10.27 6.26 9.74 7.97 10.01 9.62Q10.2 10.4 9.63 10.97L3.9 16.7C2.96 17.64 2.96 19.16 3.9 20.1C4.84 21.04 6.36 21.04 7.3 20.1L13.03 14.37Q13.6 13.8 14.38 13.99C16.03 14.26 17.74 13.73 18.95 12.53C20.17 11.34 20.72 9.64 20.48 7.98C20.36 7.46 20.1 7.38 19.71 7.74Z")]);
/// Yen.
pub const YEN: Icon = Icon::line("Yen", "M6 4.5L12 12L18 4.5M12 12V20M7.5 12.5H16.5M7.5 16.2H16.5");
/// Zoom in.
pub const ZOOM_IN: Icon = Icon::line("Zoom in", "M4 10.5A6.5 6.5 0 1 0 17 10.5A6.5 6.5 0 1 0 4 10.5ZM15.4 15.4L20.5 20.5M10.5 7.8V13.2M7.8 10.5H13.2");
/// Zoom out.
pub const ZOOM_OUT: Icon = Icon::line("Zoom out", "M4 10.5A6.5 6.5 0 1 0 17 10.5A6.5 6.5 0 1 0 4 10.5ZM15.4 15.4L20.5 20.5M7.8 10.5H13.2");

/// All icons with their names, sorted by name. A program that uses this holds them all.
pub const ALL: &[(&str, Icon)] = &[
    ("ACCESSIBILITY", ACCESSIBILITY),
    ("AIR_CONDITIONER", AIR_CONDITIONER),
    ("AIR_CONDITIONER_SOLID", AIR_CONDITIONER_SOLID),
    ("AIRPLANE", AIRPLANE),
    ("AIRPLANE_OFF", AIRPLANE_OFF),
    ("ALARM", ALARM),
    ("ALARM_SOLID", ALARM_SOLID),
    ("ALIGN_CENTER", ALIGN_CENTER),
    ("ALIGN_JUSTIFY", ALIGN_JUSTIFY),
    ("ALIGN_LEFT", ALIGN_LEFT),
    ("ALIGN_RIGHT", ALIGN_RIGHT),
    ("ANCHOR", ANCHOR),
    ("ANGRY", ANGRY),
    ("ANGRY_SOLID", ANGRY_SOLID),
    ("APPLE", APPLE),
    ("APPLE_SOLID", APPLE_SOLID),
    ("APPS", APPS),
    ("ARCHIVE", ARCHIVE),
    ("ARCHIVE_SOLID", ARCHIVE_SOLID),
    ("AREA_CHART", AREA_CHART),
    ("AREA_CHART_SOLID", AREA_CHART_SOLID),
    ("ARROW_DOWN", ARROW_DOWN),
    ("ARROW_DOWN_LEFT", ARROW_DOWN_LEFT),
    ("ARROW_DOWN_RIGHT", ARROW_DOWN_RIGHT),
    ("ARROW_LEFT", ARROW_LEFT),
    ("ARROW_RIGHT", ARROW_RIGHT),
    ("ARROW_UP", ARROW_UP),
    ("ARROW_UP_LEFT", ARROW_UP_LEFT),
    ("ARROW_UP_RIGHT", ARROW_UP_RIGHT),
    ("ARROWS_HORIZONTAL", ARROWS_HORIZONTAL),
    ("ARROWS_VERTICAL", ARROWS_VERTICAL),
    ("ASTERISK", ASTERISK),
    ("AT", AT),
    ("ATOM", ATOM),
    ("ATTACH", ATTACH),
    ("AWARD", AWARD),
    ("AWARD_SOLID", AWARD_SOLID),
    ("BACKSPACE", BACKSPACE),
    ("BACKSPACE_SOLID", BACKSPACE_SOLID),
    ("BACKWARD", BACKWARD),
    ("BAG", BAG),
    ("BAG_SOLID", BAG_SOLID),
    ("BAHT", BAHT),
    ("BALANCE", BALANCE),
    ("BALLOON", BALLOON),
    ("BALLOON_SOLID", BALLOON_SOLID),
    ("BAN", BAN),
    ("BANDAGE", BANDAGE),
    ("BANDAGE_SOLID", BANDAGE_SOLID),
    ("BANK", BANK),
    ("BANK_SOLID", BANK_SOLID),
    ("BANKNOTE", BANKNOTE),
    ("BANKNOTE_SOLID", BANKNOTE_SOLID),
    ("BAR_CHART", BAR_CHART),
    ("BARCODE", BARCODE),
    ("BASKET", BASKET),
    ("BASKET_SOLID", BASKET_SOLID),
    ("BASKETBALL", BASKETBALL),
    ("BASKETBALL_SOLID", BASKETBALL_SOLID),
    ("BATH", BATH),
    ("BATH_SOLID", BATH_SOLID),
    ("BATTERY", BATTERY),
    ("BATTERY_CHARGING", BATTERY_CHARGING),
    ("BATTERY_FULL", BATTERY_FULL),
    ("BATTERY_HALF", BATTERY_HALF),
    ("BATTERY_LOW", BATTERY_LOW),
    ("BATTERY_OFF", BATTERY_OFF),
    ("BATTERY_SOLID", BATTERY_SOLID),
    ("BED", BED),
    ("BEER", BEER),
    ("BEER_SOLID", BEER_SOLID),
    ("BELL", BELL),
    ("BELL_ALERT", BELL_ALERT),
    ("BELL_CHECK", BELL_CHECK),
    ("BELL_CLOCK", BELL_CLOCK),
    ("BELL_CLOSE", BELL_CLOSE),
    ("BELL_DOWNLOAD", BELL_DOWNLOAD),
    ("BELL_HEART", BELL_HEART),
    ("BELL_MINUS", BELL_MINUS),
    ("BELL_OFF", BELL_OFF),
    ("BELL_PLUS", BELL_PLUS),
    ("BELL_SEARCH", BELL_SEARCH),
    ("BELL_SHARE", BELL_SHARE),
    ("BELL_SOLID", BELL_SOLID),
    ("BELL_STAR", BELL_STAR),
    ("BELL_UPLOAD", BELL_UPLOAD),
    ("BICYCLE", BICYCLE),
    ("BLUETOOTH", BLUETOOTH),
    ("BLUETOOTH_OFF", BLUETOOTH_OFF),
    ("BOARD", BOARD),
    ("BOARD_SOLID", BOARD_SOLID),
    ("BOLD", BOLD),
    ("BOLT", BOLT),
    ("BOLT_LINE", BOLT_LINE),
    ("BOLT_OFF", BOLT_OFF),
    ("BOOK", BOOK),
    ("BOOK_ALERT", BOOK_ALERT),
    ("BOOK_CHECK", BOOK_CHECK),
    ("BOOK_CLOCK", BOOK_CLOCK),
    ("BOOK_CLOSE", BOOK_CLOSE),
    ("BOOK_DOWNLOAD", BOOK_DOWNLOAD),
    ("BOOK_HEART", BOOK_HEART),
    ("BOOK_MINUS", BOOK_MINUS),
    ("BOOK_OPEN", BOOK_OPEN),
    ("BOOK_OPEN_SOLID", BOOK_OPEN_SOLID),
    ("BOOK_PLUS", BOOK_PLUS),
    ("BOOK_SEARCH", BOOK_SEARCH),
    ("BOOK_SHARE", BOOK_SHARE),
    ("BOOK_SOLID", BOOK_SOLID),
    ("BOOK_STAR", BOOK_STAR),
    ("BOOK_UPLOAD", BOOK_UPLOAD),
    ("BOOKMARK", BOOKMARK),
    ("BOOKMARK_ALERT", BOOKMARK_ALERT),
    ("BOOKMARK_CHECK", BOOKMARK_CHECK),
    ("BOOKMARK_CLOCK", BOOKMARK_CLOCK),
    ("BOOKMARK_CLOSE", BOOKMARK_CLOSE),
    ("BOOKMARK_DOWNLOAD", BOOKMARK_DOWNLOAD),
    ("BOOKMARK_HEART", BOOKMARK_HEART),
    ("BOOKMARK_MINUS", BOOKMARK_MINUS),
    ("BOOKMARK_OFF", BOOKMARK_OFF),
    ("BOOKMARK_PLUS", BOOKMARK_PLUS),
    ("BOOKMARK_SEARCH", BOOKMARK_SEARCH),
    ("BOOKMARK_SHARE", BOOKMARK_SHARE),
    ("BOOKMARK_SOLID", BOOKMARK_SOLID),
    ("BOOKMARK_STAR", BOOKMARK_STAR),
    ("BOOKMARK_UPLOAD", BOOKMARK_UPLOAD),
    ("BOTTLE", BOTTLE),
    ("BOTTLE_SOLID", BOTTLE_SOLID),
    ("BRACES", BRACES),
    ("BRACKETS", BRACKETS),
    ("BRIEFCASE", BRIEFCASE),
    ("BRIEFCASE_SOLID", BRIEFCASE_SOLID),
    ("BROADCAST", BROADCAST),
    ("BROADCAST_SOLID", BROADCAST_SOLID),
    ("BRUSH", BRUSH),
    ("BRUSH_SOLID", BRUSH_SOLID),
    ("BUG", BUG),
    ("BUG_SOLID", BUG_SOLID),
    ("BUILDING", BUILDING),
    ("BUILDING_SOLID", BUILDING_SOLID),
    ("BUS", BUS),
    ("BUS_SOLID", BUS_SOLID),
    ("CAKE", CAKE),
    ("CAKE_SOLID", CAKE_SOLID),
    ("CALCULATOR", CALCULATOR),
    ("CALCULATOR_SOLID", CALCULATOR_SOLID),
    ("CALENDAR", CALENDAR),
    ("CALENDAR_ALERT", CALENDAR_ALERT),
    ("CALENDAR_CHECK", CALENDAR_CHECK),
    ("CALENDAR_CLOCK", CALENDAR_CLOCK),
    ("CALENDAR_CLOSE", CALENDAR_CLOSE),
    ("CALENDAR_DAYS", CALENDAR_DAYS),
    ("CALENDAR_DAYS_SOLID", CALENDAR_DAYS_SOLID),
    ("CALENDAR_DOWNLOAD", CALENDAR_DOWNLOAD),
    ("CALENDAR_HEART", CALENDAR_HEART),
    ("CALENDAR_MINUS", CALENDAR_MINUS),
    ("CALENDAR_OFF", CALENDAR_OFF),
    ("CALENDAR_PLUS", CALENDAR_PLUS),
    ("CALENDAR_SEARCH", CALENDAR_SEARCH),
    ("CALENDAR_SHARE", CALENDAR_SHARE),
    ("CALENDAR_SOLID", CALENDAR_SOLID),
    ("CALENDAR_STAR", CALENDAR_STAR),
    ("CALENDAR_UPLOAD", CALENDAR_UPLOAD),
    ("CALENDAR_WEEK", CALENDAR_WEEK),
    ("CALENDAR_WEEK_SOLID", CALENDAR_WEEK_SOLID),
    ("CAMERA", CAMERA),
    ("CAMERA_OFF", CAMERA_OFF),
    ("CAMERA_SOLID", CAMERA_SOLID),
    ("CANDLES", CANDLES),
    ("CANDLES_SOLID", CANDLES_SOLID),
    ("CAPS_LOCK", CAPS_LOCK),
    ("CAPS_LOCK_SOLID", CAPS_LOCK_SOLID),
    ("CAR", CAR),
    ("CAR_OFF", CAR_OFF),
    ("CAR_SOLID", CAR_SOLID),
    ("CART", CART),
    ("CART_ALERT", CART_ALERT),
    ("CART_CHECK", CART_CHECK),
    ("CART_CLOCK", CART_CLOCK),
    ("CART_CLOSE", CART_CLOSE),
    ("CART_DOWNLOAD", CART_DOWNLOAD),
    ("CART_MINUS", CART_MINUS),
    ("CART_OFF", CART_OFF),
    ("CART_PLUS", CART_PLUS),
    ("CART_SEARCH", CART_SEARCH),
    ("CART_SHARE", CART_SHARE),
    ("CART_UPLOAD", CART_UPLOAD),
    ("CASSETTE", CASSETTE),
    ("CASSETTE_SOLID", CASSETTE_SOLID),
    ("CAST", CAST),
    ("CAT", CAT),
    ("CAT_SOLID", CAT_SOLID),
    ("CHAT", CHAT),
    ("CHAT_ALERT", CHAT_ALERT),
    ("CHAT_CHECK", CHAT_CHECK),
    ("CHAT_CLOCK", CHAT_CLOCK),
    ("CHAT_CLOSE", CHAT_CLOSE),
    ("CHAT_DOTS", CHAT_DOTS),
    ("CHAT_DOTS_SOLID", CHAT_DOTS_SOLID),
    ("CHAT_DOWNLOAD", CHAT_DOWNLOAD),
    ("CHAT_HEART", CHAT_HEART),
    ("CHAT_MINUS", CHAT_MINUS),
    ("CHAT_OFF", CHAT_OFF),
    ("CHAT_PLUS", CHAT_PLUS),
    ("CHAT_SEARCH", CHAT_SEARCH),
    ("CHAT_SHARE", CHAT_SHARE),
    ("CHAT_SOLID", CHAT_SOLID),
    ("CHAT_STAR", CHAT_STAR),
    ("CHAT_TEXT", CHAT_TEXT),
    ("CHAT_TEXT_SOLID", CHAT_TEXT_SOLID),
    ("CHAT_UPLOAD", CHAT_UPLOAD),
    ("CHATS", CHATS),
    ("CHATS_SOLID", CHATS_SOLID),
    ("CHECK", CHECK),
    ("CHECK_LIST", CHECK_LIST),
    ("CHEF_HAT", CHEF_HAT),
    ("CHEF_HAT_SOLID", CHEF_HAT_SOLID),
    ("CHEVRON_DOWN", CHEVRON_DOWN),
    ("CHEVRON_LEFT", CHEVRON_LEFT),
    ("CHEVRON_RIGHT", CHEVRON_RIGHT),
    ("CHEVRON_UP", CHEVRON_UP),
    ("CHEVRON_UP_DOWN", CHEVRON_UP_DOWN),
    ("CHEVRONS_DOWN", CHEVRONS_DOWN),
    ("CHEVRONS_LEFT", CHEVRONS_LEFT),
    ("CHEVRONS_RIGHT", CHEVRONS_RIGHT),
    ("CHEVRONS_UP", CHEVRONS_UP),
    ("CIRCLE", CIRCLE),
    ("CIRCLE_ARROW_DOWN", CIRCLE_ARROW_DOWN),
    ("CIRCLE_ARROW_DOWN_LEFT", CIRCLE_ARROW_DOWN_LEFT),
    ("CIRCLE_ARROW_DOWN_LEFT_SOLID", CIRCLE_ARROW_DOWN_LEFT_SOLID),
    ("CIRCLE_ARROW_DOWN_RIGHT", CIRCLE_ARROW_DOWN_RIGHT),
    ("CIRCLE_ARROW_DOWN_RIGHT_SOLID", CIRCLE_ARROW_DOWN_RIGHT_SOLID),
    ("CIRCLE_ARROW_DOWN_SOLID", CIRCLE_ARROW_DOWN_SOLID),
    ("CIRCLE_ARROW_LEFT", CIRCLE_ARROW_LEFT),
    ("CIRCLE_ARROW_LEFT_SOLID", CIRCLE_ARROW_LEFT_SOLID),
    ("CIRCLE_ARROW_RIGHT", CIRCLE_ARROW_RIGHT),
    ("CIRCLE_ARROW_RIGHT_SOLID", CIRCLE_ARROW_RIGHT_SOLID),
    ("CIRCLE_ARROW_UP", CIRCLE_ARROW_UP),
    ("CIRCLE_ARROW_UP_LEFT", CIRCLE_ARROW_UP_LEFT),
    ("CIRCLE_ARROW_UP_LEFT_SOLID", CIRCLE_ARROW_UP_LEFT_SOLID),
    ("CIRCLE_ARROW_UP_RIGHT", CIRCLE_ARROW_UP_RIGHT),
    ("CIRCLE_ARROW_UP_RIGHT_SOLID", CIRCLE_ARROW_UP_RIGHT_SOLID),
    ("CIRCLE_ARROW_UP_SOLID", CIRCLE_ARROW_UP_SOLID),
    ("CIRCLE_ASTERISK", CIRCLE_ASTERISK),
    ("CIRCLE_ASTERISK_SOLID", CIRCLE_ASTERISK_SOLID),
    ("CIRCLE_BACKWARD", CIRCLE_BACKWARD),
    ("CIRCLE_BACKWARD_SOLID", CIRCLE_BACKWARD_SOLID),
    ("CIRCLE_BAHT", CIRCLE_BAHT),
    ("CIRCLE_BAHT_SOLID", CIRCLE_BAHT_SOLID),
    ("CIRCLE_BOLT", CIRCLE_BOLT),
    ("CIRCLE_BOLT_SOLID", CIRCLE_BOLT_SOLID),
    ("CIRCLE_BOOKMARK", CIRCLE_BOOKMARK),
    ("CIRCLE_BOOKMARK_SOLID", CIRCLE_BOOKMARK_SOLID),
    ("CIRCLE_CHECK", CIRCLE_CHECK),
    ("CIRCLE_CHECK_SOLID", CIRCLE_CHECK_SOLID),
    ("CIRCLE_CHEVRON_DOWN", CIRCLE_CHEVRON_DOWN),
    ("CIRCLE_CHEVRON_DOWN_SOLID", CIRCLE_CHEVRON_DOWN_SOLID),
    ("CIRCLE_CHEVRON_LEFT", CIRCLE_CHEVRON_LEFT),
    ("CIRCLE_CHEVRON_LEFT_SOLID", CIRCLE_CHEVRON_LEFT_SOLID),
    ("CIRCLE_CHEVRON_RIGHT", CIRCLE_CHEVRON_RIGHT),
    ("CIRCLE_CHEVRON_RIGHT_SOLID", CIRCLE_CHEVRON_RIGHT_SOLID),
    ("CIRCLE_CHEVRON_UP", CIRCLE_CHEVRON_UP),
    ("CIRCLE_CHEVRON_UP_SOLID", CIRCLE_CHEVRON_UP_SOLID),
    ("CIRCLE_CLOSE", CIRCLE_CLOSE),
    ("CIRCLE_CLOSE_SOLID", CIRCLE_CLOSE_SOLID),
    ("CIRCLE_CODE", CIRCLE_CODE),
    ("CIRCLE_CODE_SOLID", CIRCLE_CODE_SOLID),
    ("CIRCLE_DOLLAR", CIRCLE_DOLLAR),
    ("CIRCLE_DOLLAR_SOLID", CIRCLE_DOLLAR_SOLID),
    ("CIRCLE_EQUAL", CIRCLE_EQUAL),
    ("CIRCLE_EQUAL_SOLID", CIRCLE_EQUAL_SOLID),
    ("CIRCLE_EURO", CIRCLE_EURO),
    ("CIRCLE_EURO_SOLID", CIRCLE_EURO_SOLID),
    ("CIRCLE_FLAG", CIRCLE_FLAG),
    ("CIRCLE_FLAG_SOLID", CIRCLE_FLAG_SOLID),
    ("CIRCLE_FORWARD", CIRCLE_FORWARD),
    ("CIRCLE_FORWARD_SOLID", CIRCLE_FORWARD_SOLID),
    ("CIRCLE_HASH", CIRCLE_HASH),
    ("CIRCLE_HASH_SOLID", CIRCLE_HASH_SOLID),
    ("CIRCLE_HEART", CIRCLE_HEART),
    ("CIRCLE_HEART_SOLID", CIRCLE_HEART_SOLID),
    ("CIRCLE_HOME", CIRCLE_HOME),
    ("CIRCLE_HOME_SOLID", CIRCLE_HOME_SOLID),
    ("CIRCLE_MENU", CIRCLE_MENU),
    ("CIRCLE_MENU_SOLID", CIRCLE_MENU_SOLID),
    ("CIRCLE_MINUS", CIRCLE_MINUS),
    ("CIRCLE_MINUS_SOLID", CIRCLE_MINUS_SOLID),
    ("CIRCLE_MORE", CIRCLE_MORE),
    ("CIRCLE_MORE_SOLID", CIRCLE_MORE_SOLID),
    ("CIRCLE_MUSIC", CIRCLE_MUSIC),
    ("CIRCLE_MUSIC_SOLID", CIRCLE_MUSIC_SOLID),
    ("CIRCLE_PAUSE", CIRCLE_PAUSE),
    ("CIRCLE_PAUSE_SOLID", CIRCLE_PAUSE_SOLID),
    ("CIRCLE_PERCENT", CIRCLE_PERCENT),
    ("CIRCLE_PERCENT_SOLID", CIRCLE_PERCENT_SOLID),
    ("CIRCLE_PLAY", CIRCLE_PLAY),
    ("CIRCLE_PLAY_SOLID", CIRCLE_PLAY_SOLID),
    ("CIRCLE_PLUS", CIRCLE_PLUS),
    ("CIRCLE_PLUS_SOLID", CIRCLE_PLUS_SOLID),
    ("CIRCLE_POUND", CIRCLE_POUND),
    ("CIRCLE_POUND_SOLID", CIRCLE_POUND_SOLID),
    ("CIRCLE_SOLID", CIRCLE_SOLID),
    ("CIRCLE_STAR", CIRCLE_STAR),
    ("CIRCLE_STAR_SOLID", CIRCLE_STAR_SOLID),
    ("CIRCLE_STOP", CIRCLE_STOP),
    ("CIRCLE_STOP_SOLID", CIRCLE_STOP_SOLID),
    ("CIRCLE_USER", CIRCLE_USER),
    ("CIRCLE_USER_SOLID", CIRCLE_USER_SOLID),
    ("CIRCLE_YEN", CIRCLE_YEN),
    ("CIRCLE_YEN_SOLID", CIRCLE_YEN_SOLID),
    ("CITY", CITY),
    ("CITY_SOLID", CITY_SOLID),
    ("CLAPPERBOARD", CLAPPERBOARD),
    ("CLAPPERBOARD_SOLID", CLAPPERBOARD_SOLID),
    ("CLIPBOARD", CLIPBOARD),
    ("CLIPBOARD_ALERT", CLIPBOARD_ALERT),
    ("CLIPBOARD_CHECK", CLIPBOARD_CHECK),
    ("CLIPBOARD_CLOCK", CLIPBOARD_CLOCK),
    ("CLIPBOARD_CLOSE", CLIPBOARD_CLOSE),
    ("CLIPBOARD_DOWNLOAD", CLIPBOARD_DOWNLOAD),
    ("CLIPBOARD_HEART", CLIPBOARD_HEART),
    ("CLIPBOARD_MINUS", CLIPBOARD_MINUS),
    ("CLIPBOARD_PLUS", CLIPBOARD_PLUS),
    ("CLIPBOARD_SEARCH", CLIPBOARD_SEARCH),
    ("CLIPBOARD_SHARE", CLIPBOARD_SHARE),
    ("CLIPBOARD_SOLID", CLIPBOARD_SOLID),
    ("CLIPBOARD_STAR", CLIPBOARD_STAR),
    ("CLIPBOARD_UPLOAD", CLIPBOARD_UPLOAD),
    ("CLOCK", CLOCK),
    ("CLOCK_SOLID", CLOCK_SOLID),
    ("CLOSE", CLOSE),
    ("CLOUD", CLOUD),
    ("CLOUD_ALERT", CLOUD_ALERT),
    ("CLOUD_CHECK", CLOUD_CHECK),
    ("CLOUD_CLOCK", CLOUD_CLOCK),
    ("CLOUD_CLOSE", CLOUD_CLOSE),
    ("CLOUD_DOWNLOAD", CLOUD_DOWNLOAD),
    ("CLOUD_FOG", CLOUD_FOG),
    ("CLOUD_FOG_SOLID", CLOUD_FOG_SOLID),
    ("CLOUD_HEART", CLOUD_HEART),
    ("CLOUD_LIGHTNING", CLOUD_LIGHTNING),
    ("CLOUD_LIGHTNING_SOLID", CLOUD_LIGHTNING_SOLID),
    ("CLOUD_MINUS", CLOUD_MINUS),
    ("CLOUD_OFF", CLOUD_OFF),
    ("CLOUD_PLUS", CLOUD_PLUS),
    ("CLOUD_RAIN", CLOUD_RAIN),
    ("CLOUD_RAIN_SOLID", CLOUD_RAIN_SOLID),
    ("CLOUD_SEARCH", CLOUD_SEARCH),
    ("CLOUD_SHARE", CLOUD_SHARE),
    ("CLOUD_SNOW", CLOUD_SNOW),
    ("CLOUD_SNOW_SOLID", CLOUD_SNOW_SOLID),
    ("CLOUD_SOLID", CLOUD_SOLID),
    ("CLOUD_STAR", CLOUD_STAR),
    ("CLOUD_SUN", CLOUD_SUN),
    ("CLOUD_SUN_SOLID", CLOUD_SUN_SOLID),
    ("CLOUD_UPLOAD", CLOUD_UPLOAD),
    ("CODE", CODE),
    ("CODE_OFF", CODE_OFF),
    ("COFFEE", COFFEE),
    ("COFFEE_OFF", COFFEE_OFF),
    ("COFFEE_SOLID", COFFEE_SOLID),
    ("COINS", COINS),
    ("COINS_SOLID", COINS_SOLID),
    ("COLLAPSE", COLLAPSE),
    ("COLUMNS", COLUMNS),
    ("COLUMNS_SOLID", COLUMNS_SOLID),
    ("COMMAND", COMMAND),
    ("COMPASS", COMPASS),
    ("COMPASS_SOLID", COMPASS_SOLID),
    ("COPY", COPY),
    ("COPY_SOLID", COPY_SOLID),
    ("CREDIT_CARD", CREDIT_CARD),
    ("CREDIT_CARD_ALERT", CREDIT_CARD_ALERT),
    ("CREDIT_CARD_CHECK", CREDIT_CARD_CHECK),
    ("CREDIT_CARD_CLOCK", CREDIT_CARD_CLOCK),
    ("CREDIT_CARD_CLOSE", CREDIT_CARD_CLOSE),
    ("CREDIT_CARD_DOWNLOAD", CREDIT_CARD_DOWNLOAD),
    ("CREDIT_CARD_MINUS", CREDIT_CARD_MINUS),
    ("CREDIT_CARD_PLUS", CREDIT_CARD_PLUS),
    ("CREDIT_CARD_SEARCH", CREDIT_CARD_SEARCH),
    ("CREDIT_CARD_SHARE", CREDIT_CARD_SHARE),
    ("CREDIT_CARD_SOLID", CREDIT_CARD_SOLID),
    ("CREDIT_CARD_UPLOAD", CREDIT_CARD_UPLOAD),
    ("CROP", CROP),
    ("CROWN", CROWN),
    ("CROWN_SOLID", CROWN_SOLID),
    ("CUBE", CUBE),
    ("CUBE_SOLID", CUBE_SOLID),
    ("CURSOR", CURSOR),
    ("CURSOR_SOLID", CURSOR_SOLID),
    ("CUT", CUT),
    ("DASHBOARD", DASHBOARD),
    ("DASHBOARD_SOLID", DASHBOARD_SOLID),
    ("DATABASE", DATABASE),
    ("DATABASE_ALERT", DATABASE_ALERT),
    ("DATABASE_CHECK", DATABASE_CHECK),
    ("DATABASE_CLOCK", DATABASE_CLOCK),
    ("DATABASE_CLOSE", DATABASE_CLOSE),
    ("DATABASE_DOWNLOAD", DATABASE_DOWNLOAD),
    ("DATABASE_MINUS", DATABASE_MINUS),
    ("DATABASE_OFF", DATABASE_OFF),
    ("DATABASE_PLUS", DATABASE_PLUS),
    ("DATABASE_SEARCH", DATABASE_SEARCH),
    ("DATABASE_SHARE", DATABASE_SHARE),
    ("DATABASE_SOLID", DATABASE_SOLID),
    ("DATABASE_UPLOAD", DATABASE_UPLOAD),
    ("DIAMOND", DIAMOND),
    ("DIAMOND_SOLID", DIAMOND_SOLID),
    ("DICE", DICE),
    ("DICE_SOLID", DICE_SOLID),
    ("DISC", DISC),
    ("DISC_SOLID", DISC_SOLID),
    ("DISCOUNT", DISCOUNT),
    ("DISCOUNT_SOLID", DISCOUNT_SOLID),
    ("DISPLAY", DISPLAY),
    ("DISPLAY_ALERT", DISPLAY_ALERT),
    ("DISPLAY_CHECK", DISPLAY_CHECK),
    ("DISPLAY_CLOCK", DISPLAY_CLOCK),
    ("DISPLAY_CLOSE", DISPLAY_CLOSE),
    ("DISPLAY_DOWNLOAD", DISPLAY_DOWNLOAD),
    ("DISPLAY_MINUS", DISPLAY_MINUS),
    ("DISPLAY_OFF", DISPLAY_OFF),
    ("DISPLAY_PLUS", DISPLAY_PLUS),
    ("DISPLAY_SEARCH", DISPLAY_SEARCH),
    ("DISPLAY_SHARE", DISPLAY_SHARE),
    ("DISPLAY_SOLID", DISPLAY_SOLID),
    ("DISPLAY_UPLOAD", DISPLAY_UPLOAD),
    ("DIVIDE", DIVIDE),
    ("DNA", DNA),
    ("DOCUMENT", DOCUMENT),
    ("DOCUMENT_ALERT", DOCUMENT_ALERT),
    ("DOCUMENT_CHART", DOCUMENT_CHART),
    ("DOCUMENT_CHART_SOLID", DOCUMENT_CHART_SOLID),
    ("DOCUMENT_CHECK", DOCUMENT_CHECK),
    ("DOCUMENT_CLOCK", DOCUMENT_CLOCK),
    ("DOCUMENT_CLOSE", DOCUMENT_CLOSE),
    ("DOCUMENT_CODE", DOCUMENT_CODE),
    ("DOCUMENT_CODE_SOLID", DOCUMENT_CODE_SOLID),
    ("DOCUMENT_DOWNLOAD", DOCUMENT_DOWNLOAD),
    ("DOCUMENT_HEART", DOCUMENT_HEART),
    ("DOCUMENT_LOCK", DOCUMENT_LOCK),
    ("DOCUMENT_LOCK_SOLID", DOCUMENT_LOCK_SOLID),
    ("DOCUMENT_MINUS", DOCUMENT_MINUS),
    ("DOCUMENT_MUSIC", DOCUMENT_MUSIC),
    ("DOCUMENT_MUSIC_SOLID", DOCUMENT_MUSIC_SOLID),
    ("DOCUMENT_OFF", DOCUMENT_OFF),
    ("DOCUMENT_PLUS", DOCUMENT_PLUS),
    ("DOCUMENT_SEARCH", DOCUMENT_SEARCH),
    ("DOCUMENT_SHARE", DOCUMENT_SHARE),
    ("DOCUMENT_SOLID", DOCUMENT_SOLID),
    ("DOCUMENT_STAR", DOCUMENT_STAR),
    ("DOCUMENT_TEXT", DOCUMENT_TEXT),
    ("DOCUMENT_TEXT_SOLID", DOCUMENT_TEXT_SOLID),
    ("DOCUMENT_UPLOAD", DOCUMENT_UPLOAD),
    ("DOCUMENT_ZIP", DOCUMENT_ZIP),
    ("DOCUMENT_ZIP_SOLID", DOCUMENT_ZIP_SOLID),
    ("DOCUMENTS", DOCUMENTS),
    ("DOCUMENTS_SOLID", DOCUMENTS_SOLID),
    ("DOLLAR", DOLLAR),
    ("DONUT_CHART", DONUT_CHART),
    ("DOOR", DOOR),
    ("DOOR_SOLID", DOOR_SOLID),
    ("DOWNLOAD", DOWNLOAD),
    ("DRAG", DRAG),
    ("DRIVE", DRIVE),
    ("DRIVE_SOLID", DRIVE_SOLID),
    ("DROP", DROP),
    ("DROP_LINE", DROP_LINE),
    ("DROP_OFF", DROP_OFF),
    ("DUMBBELL", DUMBBELL),
    ("DUMBBELL_SOLID", DUMBBELL_SOLID),
    ("EJECT", EJECT),
    ("ENTER", ENTER),
    ("EQUAL", EQUAL),
    ("ERASER", ERASER),
    ("ERASER_OFF", ERASER_OFF),
    ("ERASER_SOLID", ERASER_SOLID),
    ("EURO", EURO),
    ("EXPAND", EXPAND),
    ("EXTENSION", EXTENSION),
    ("EXTENSION_SOLID", EXTENSION_SOLID),
    ("EYE", EYE),
    ("EYE_OFF", EYE_OFF),
    ("EYE_SOLID", EYE_SOLID),
    ("FACE_SCAN", FACE_SCAN),
    ("FACTORY", FACTORY),
    ("FACTORY_SOLID", FACTORY_SOLID),
    ("FEATHER", FEATHER),
    ("FEATHER_SOLID", FEATHER_SOLID),
    ("FILM", FILM),
    ("FILM_SOLID", FILM_SOLID),
    ("FILTER", FILTER),
    ("FILTER_OFF", FILTER_OFF),
    ("FILTER_SOLID", FILTER_SOLID),
    ("FINGERPRINT", FINGERPRINT),
    ("FINGERPRINT_OFF", FINGERPRINT_OFF),
    ("FIRST_AID", FIRST_AID),
    ("FIRST_AID_SOLID", FIRST_AID_SOLID),
    ("FISH", FISH),
    ("FISH_SOLID", FISH_SOLID),
    ("FLAG", FLAG),
    ("FLAG_OFF", FLAG_OFF),
    ("FLAG_SOLID", FLAG_SOLID),
    ("FLAME", FLAME),
    ("FLAME_OFF", FLAME_OFF),
    ("FLAME_SOLID", FLAME_SOLID),
    ("FLASK", FLASK),
    ("FLASK_SOLID", FLASK_SOLID),
    ("FOLDER", FOLDER),
    ("FOLDER_ALERT", FOLDER_ALERT),
    ("FOLDER_CHECK", FOLDER_CHECK),
    ("FOLDER_CLOCK", FOLDER_CLOCK),
    ("FOLDER_CLOSE", FOLDER_CLOSE),
    ("FOLDER_DOWNLOAD", FOLDER_DOWNLOAD),
    ("FOLDER_HEART", FOLDER_HEART),
    ("FOLDER_MINUS", FOLDER_MINUS),
    ("FOLDER_OFF", FOLDER_OFF),
    ("FOLDER_OPEN", FOLDER_OPEN),
    ("FOLDER_OPEN_SOLID", FOLDER_OPEN_SOLID),
    ("FOLDER_PLUS", FOLDER_PLUS),
    ("FOLDER_SEARCH", FOLDER_SEARCH),
    ("FOLDER_SHARE", FOLDER_SHARE),
    ("FOLDER_SOLID", FOLDER_SOLID),
    ("FOLDER_STAR", FOLDER_STAR),
    ("FOLDER_UPLOAD", FOLDER_UPLOAD),
    ("FOLDERS", FOLDERS),
    ("FOLDERS_SOLID", FOLDERS_SOLID),
    ("FOOTBALL", FOOTBALL),
    ("FOOTBALL_SOLID", FOOTBALL_SOLID),
    ("FORWARD", FORWARD),
    ("FORWARD_MESSAGE", FORWARD_MESSAGE),
    ("FRAME", FRAME),
    ("FRIDGE", FRIDGE),
    ("FRIDGE_SOLID", FRIDGE_SOLID),
    ("FUEL", FUEL),
    ("FUEL_OFF", FUEL_OFF),
    ("FUEL_SOLID", FUEL_SOLID),
    ("FULL_SCREEN", FULL_SCREEN),
    ("FULL_SCREEN_EXIT", FULL_SCREEN_EXIT),
    ("FUNCTION", FUNCTION),
    ("GAMEPAD", GAMEPAD),
    ("GAMEPAD_OFF", GAMEPAD_OFF),
    ("GAMEPAD_SOLID", GAMEPAD_SOLID),
    ("GAUGE", GAUGE),
    ("GAUGE_SOLID", GAUGE_SOLID),
    ("GEAR", GEAR),
    ("GEAR_OFF", GEAR_OFF),
    ("GEAR_SOLID", GEAR_SOLID),
    ("GEM", GEM),
    ("GEM_SOLID", GEM_SOLID),
    ("GHOST", GHOST),
    ("GHOST_SOLID", GHOST_SOLID),
    ("GIFT", GIFT),
    ("GIFT_SOLID", GIFT_SOLID),
    ("GIT_BRANCH", GIT_BRANCH),
    ("GIT_BRANCH_SOLID", GIT_BRANCH_SOLID),
    ("GIT_COMMIT", GIT_COMMIT),
    ("GIT_COMMIT_SOLID", GIT_COMMIT_SOLID),
    ("GIT_MERGE", GIT_MERGE),
    ("GIT_MERGE_SOLID", GIT_MERGE_SOLID),
    ("GIT_PULL_REQUEST", GIT_PULL_REQUEST),
    ("GIT_PULL_REQUEST_SOLID", GIT_PULL_REQUEST_SOLID),
    ("GLASSES", GLASSES),
    ("GLOBE", GLOBE),
    ("GLOBE_ALERT", GLOBE_ALERT),
    ("GLOBE_CHECK", GLOBE_CHECK),
    ("GLOBE_CLOCK", GLOBE_CLOCK),
    ("GLOBE_CLOSE", GLOBE_CLOSE),
    ("GLOBE_DOWNLOAD", GLOBE_DOWNLOAD),
    ("GLOBE_HEART", GLOBE_HEART),
    ("GLOBE_MINUS", GLOBE_MINUS),
    ("GLOBE_OFF", GLOBE_OFF),
    ("GLOBE_PLUS", GLOBE_PLUS),
    ("GLOBE_SEARCH", GLOBE_SEARCH),
    ("GLOBE_SHARE", GLOBE_SHARE),
    ("GLOBE_SOLID", GLOBE_SOLID),
    ("GLOBE_STAR", GLOBE_STAR),
    ("GLOBE_UPLOAD", GLOBE_UPLOAD),
    ("GOGGLES", GOGGLES),
    ("GOGGLES_SOLID", GOGGLES_SOLID),
    ("GRADUATION_CAP", GRADUATION_CAP),
    ("GRADUATION_CAP_SOLID", GRADUATION_CAP_SOLID),
    ("GRAPHICS_CARD", GRAPHICS_CARD),
    ("GRAPHICS_CARD_SOLID", GRAPHICS_CARD_SOLID),
    ("GRID", GRID),
    ("GRID_LINE", GRID_LINE),
    ("HAMMER", HAMMER),
    ("HAMMER_SOLID", HAMMER_SOLID),
    ("HAND", HAND),
    ("HAND_SOLID", HAND_SOLID),
    ("HASH", HASH),
    ("HEADING", HEADING),
    ("HEADPHONES", HEADPHONES),
    ("HEADPHONES_OFF", HEADPHONES_OFF),
    ("HEADPHONES_SOLID", HEADPHONES_SOLID),
    ("HEART", HEART),
    ("HEART_LINE", HEART_LINE),
    ("HEART_OFF", HEART_OFF),
    ("HELP", HELP),
    ("HELP_SOLID", HELP_SOLID),
    ("HEXAGON", HEXAGON),
    ("HEXAGON_SOLID", HEXAGON_SOLID),
    ("HIGHLIGHTER", HIGHLIGHTER),
    ("HIGHLIGHTER_SOLID", HIGHLIGHTER_SOLID),
    ("HISTORY", HISTORY),
    ("HOME", HOME),
    ("HOME_ALERT", HOME_ALERT),
    ("HOME_CHECK", HOME_CHECK),
    ("HOME_CLOCK", HOME_CLOCK),
    ("HOME_CLOSE", HOME_CLOSE),
    ("HOME_DOWNLOAD", HOME_DOWNLOAD),
    ("HOME_HEART", HOME_HEART),
    ("HOME_LINE", HOME_LINE),
    ("HOME_MINUS", HOME_MINUS),
    ("HOME_PLUS", HOME_PLUS),
    ("HOME_SEARCH", HOME_SEARCH),
    ("HOME_SHARE", HOME_SHARE),
    ("HOME_STAR", HOME_STAR),
    ("HOME_UPLOAD", HOME_UPLOAD),
    ("HOSPITAL", HOSPITAL),
    ("HOSPITAL_SOLID", HOSPITAL_SOLID),
    ("HOURGLASS", HOURGLASS),
    ("HOURGLASS_SOLID", HOURGLASS_SOLID),
    ("ICE_CREAM", ICE_CREAM),
    ("ICE_CREAM_SOLID", ICE_CREAM_SOLID),
    ("ID_CARD", ID_CARD),
    ("ID_CARD_SOLID", ID_CARD_SOLID),
    ("INBOX", INBOX),
    ("INBOX_SOLID", INBOX_SOLID),
    ("INDENT_LESS", INDENT_LESS),
    ("INDENT_MORE", INDENT_MORE),
    ("INFINITY", INFINITY),
    ("INFO", INFO),
    ("INFO_SOLID", INFO_SOLID),
    ("ITALIC", ITALIC),
    ("JOYSTICK", JOYSTICK),
    ("JOYSTICK_SOLID", JOYSTICK_SOLID),
    ("KEY", KEY),
    ("KEY_OFF", KEY_OFF),
    ("KEY_SOLID", KEY_SOLID),
    ("KEYBOARD", KEYBOARD),
    ("KEYBOARD_SOLID", KEYBOARD_SOLID),
    ("LAMP", LAMP),
    ("LAMP_SOLID", LAMP_SOLID),
    ("LAPTOP", LAPTOP),
    ("LAPTOP_SOLID", LAPTOP_SOLID),
    ("LAUGH", LAUGH),
    ("LAUGH_SOLID", LAUGH_SOLID),
    ("LAYERS", LAYERS),
    ("LAYERS_SOLID", LAYERS_SOLID),
    ("LAYOUT", LAYOUT),
    ("LAYOUT_SOLID", LAYOUT_SOLID),
    ("LEAF", LEAF),
    ("LEAF_SOLID", LEAF_SOLID),
    ("LIBRARY", LIBRARY),
    ("LIBRARY_SOLID", LIBRARY_SOLID),
    ("LIFEBUOY", LIFEBUOY),
    ("LIFEBUOY_SOLID", LIFEBUOY_SOLID),
    ("LIGHT_BULB", LIGHT_BULB),
    ("LIGHT_BULB_OFF", LIGHT_BULB_OFF),
    ("LIGHT_BULB_SOLID", LIGHT_BULB_SOLID),
    ("LINE_CHART", LINE_CHART),
    ("LINK", LINK),
    ("LINK_OFF", LINK_OFF),
    ("LIST", LIST),
    ("LIST_ALERT", LIST_ALERT),
    ("LIST_CHECK", LIST_CHECK),
    ("LIST_CLOCK", LIST_CLOCK),
    ("LIST_CLOSE", LIST_CLOSE),
    ("LIST_DOWNLOAD", LIST_DOWNLOAD),
    ("LIST_HEART", LIST_HEART),
    ("LIST_MINUS", LIST_MINUS),
    ("LIST_PLUS", LIST_PLUS),
    ("LIST_SEARCH", LIST_SEARCH),
    ("LIST_SHARE", LIST_SHARE),
    ("LIST_STAR", LIST_STAR),
    ("LIST_UPLOAD", LIST_UPLOAD),
    ("LOADING", LOADING),
    ("LOCATION", LOCATION),
    ("LOCATION_ALERT", LOCATION_ALERT),
    ("LOCATION_CHECK", LOCATION_CHECK),
    ("LOCATION_CLOCK", LOCATION_CLOCK),
    ("LOCATION_CLOSE", LOCATION_CLOSE),
    ("LOCATION_DOWNLOAD", LOCATION_DOWNLOAD),
    ("LOCATION_HEART", LOCATION_HEART),
    ("LOCATION_MINUS", LOCATION_MINUS),
    ("LOCATION_OFF", LOCATION_OFF),
    ("LOCATION_PLUS", LOCATION_PLUS),
    ("LOCATION_SEARCH", LOCATION_SEARCH),
    ("LOCATION_SHARE", LOCATION_SHARE),
    ("LOCATION_SOLID", LOCATION_SOLID),
    ("LOCATION_STAR", LOCATION_STAR),
    ("LOCATION_UPLOAD", LOCATION_UPLOAD),
    ("LOCK", LOCK),
    ("LOCK_OFF", LOCK_OFF),
    ("LOCK_SOLID", LOCK_SOLID),
    ("LOUDSPEAKER", LOUDSPEAKER),
    ("LOUDSPEAKER_SOLID", LOUDSPEAKER_SOLID),
    ("LUGGAGE", LUGGAGE),
    ("LUGGAGE_SOLID", LUGGAGE_SOLID),
    ("MAGNET", MAGNET),
    ("MAGNET_SOLID", MAGNET_SOLID),
    ("MAIL", MAIL),
    ("MAIL_ALERT", MAIL_ALERT),
    ("MAIL_CHECK", MAIL_CHECK),
    ("MAIL_CLOCK", MAIL_CLOCK),
    ("MAIL_CLOSE", MAIL_CLOSE),
    ("MAIL_DOWNLOAD", MAIL_DOWNLOAD),
    ("MAIL_HEART", MAIL_HEART),
    ("MAIL_MINUS", MAIL_MINUS),
    ("MAIL_OFF", MAIL_OFF),
    ("MAIL_OPEN", MAIL_OPEN),
    ("MAIL_OPEN_SOLID", MAIL_OPEN_SOLID),
    ("MAIL_PLUS", MAIL_PLUS),
    ("MAIL_SEARCH", MAIL_SEARCH),
    ("MAIL_SHARE", MAIL_SHARE),
    ("MAIL_SOLID", MAIL_SOLID),
    ("MAIL_STAR", MAIL_STAR),
    ("MAIL_UPLOAD", MAIL_UPLOAD),
    ("MAP", MAP),
    ("MAP_SOLID", MAP_SOLID),
    ("MAXIMIZE", MAXIMIZE),
    ("MAXIMIZE_SOLID", MAXIMIZE_SOLID),
    ("MEDAL", MEDAL),
    ("MEDAL_SOLID", MEDAL_SOLID),
    ("MEGAPHONE", MEGAPHONE),
    ("MEGAPHONE_SOLID", MEGAPHONE_SOLID),
    ("MEMORY", MEMORY),
    ("MEMORY_SOLID", MEMORY_SOLID),
    ("MENU", MENU),
    ("MERGE", MERGE),
    ("MICROPHONE", MICROPHONE),
    ("MICROPHONE_OFF", MICROPHONE_OFF),
    ("MICROPHONE_SOLID", MICROPHONE_SOLID),
    ("MINUS", MINUS),
    ("MIXER", MIXER),
    ("MOBILE", MOBILE),
    ("MOBILE_ALERT", MOBILE_ALERT),
    ("MOBILE_CHECK", MOBILE_CHECK),
    ("MOBILE_CLOCK", MOBILE_CLOCK),
    ("MOBILE_CLOSE", MOBILE_CLOSE),
    ("MOBILE_DOWNLOAD", MOBILE_DOWNLOAD),
    ("MOBILE_MINUS", MOBILE_MINUS),
    ("MOBILE_OFF", MOBILE_OFF),
    ("MOBILE_PLUS", MOBILE_PLUS),
    ("MOBILE_SEARCH", MOBILE_SEARCH),
    ("MOBILE_SHARE", MOBILE_SHARE),
    ("MOBILE_SOLID", MOBILE_SOLID),
    ("MOBILE_UPLOAD", MOBILE_UPLOAD),
    ("MOON", MOON),
    ("MOON_LINE", MOON_LINE),
    ("MORE", MORE),
    ("MORE_VERTICAL", MORE_VERTICAL),
    ("MOUNTAIN", MOUNTAIN),
    ("MOUNTAIN_SOLID", MOUNTAIN_SOLID),
    ("MOUSE", MOUSE),
    ("MOUSE_SOLID", MOUSE_SOLID),
    ("MOVE", MOVE),
    ("MUSIC", MUSIC),
    ("MUSIC_OFF", MUSIC_OFF),
    ("NETWORK", NETWORK),
    ("NETWORK_SOLID", NETWORK_SOLID),
    ("NEUTRAL", NEUTRAL),
    ("NEUTRAL_SOLID", NEUTRAL_SOLID),
    ("NEWSPAPER", NEWSPAPER),
    ("NEWSPAPER_SOLID", NEWSPAPER_SOLID),
    ("NODES", NODES),
    ("NODES_SOLID", NODES_SOLID),
    ("NOTE", NOTE),
    ("NOTE_ALERT", NOTE_ALERT),
    ("NOTE_CHECK", NOTE_CHECK),
    ("NOTE_CLOCK", NOTE_CLOCK),
    ("NOTE_CLOSE", NOTE_CLOSE),
    ("NOTE_DOWNLOAD", NOTE_DOWNLOAD),
    ("NOTE_HEART", NOTE_HEART),
    ("NOTE_MINUS", NOTE_MINUS),
    ("NOTE_PLUS", NOTE_PLUS),
    ("NOTE_SEARCH", NOTE_SEARCH),
    ("NOTE_SHARE", NOTE_SHARE),
    ("NOTE_SOLID", NOTE_SOLID),
    ("NOTE_STAR", NOTE_STAR),
    ("NOTE_UPLOAD", NOTE_UPLOAD),
    ("NOTEBOOK", NOTEBOOK),
    ("NOTEBOOK_SOLID", NOTEBOOK_SOLID),
    ("NUMBERED_LIST", NUMBERED_LIST),
    ("OCTAGON", OCTAGON),
    ("OCTAGON_SOLID", OCTAGON_SOLID),
    ("OPEN_OUTSIDE", OPEN_OUTSIDE),
    ("PACKAGE", PACKAGE),
    ("PACKAGE_ALERT", PACKAGE_ALERT),
    ("PACKAGE_CHECK", PACKAGE_CHECK),
    ("PACKAGE_CLOCK", PACKAGE_CLOCK),
    ("PACKAGE_CLOSE", PACKAGE_CLOSE),
    ("PACKAGE_DOWNLOAD", PACKAGE_DOWNLOAD),
    ("PACKAGE_HEART", PACKAGE_HEART),
    ("PACKAGE_MINUS", PACKAGE_MINUS),
    ("PACKAGE_PLUS", PACKAGE_PLUS),
    ("PACKAGE_SEARCH", PACKAGE_SEARCH),
    ("PACKAGE_SHARE", PACKAGE_SHARE),
    ("PACKAGE_SOLID", PACKAGE_SOLID),
    ("PACKAGE_STAR", PACKAGE_STAR),
    ("PACKAGE_UPLOAD", PACKAGE_UPLOAD),
    ("PAINT_BUCKET", PAINT_BUCKET),
    ("PAINT_BUCKET_SOLID", PAINT_BUCKET_SOLID),
    ("PAINT_ROLLER", PAINT_ROLLER),
    ("PAINT_ROLLER_SOLID", PAINT_ROLLER_SOLID),
    ("PALETTE", PALETTE),
    ("PALETTE_SOLID", PALETTE_SOLID),
    ("PANEL_BOTTOM", PANEL_BOTTOM),
    ("PANEL_BOTTOM_SOLID", PANEL_BOTTOM_SOLID),
    ("PARAGRAPH", PARAGRAPH),
    ("PASSPORT", PASSPORT),
    ("PASSPORT_SOLID", PASSPORT_SOLID),
    ("PASSWORD", PASSWORD),
    ("PASSWORD_SOLID", PASSWORD_SOLID),
    ("PASTE", PASTE),
    ("PASTE_SOLID", PASTE_SOLID),
    ("PAUSE", PAUSE),
    ("PAW", PAW),
    ("PEN", PEN),
    ("PEN_SOLID", PEN_SOLID),
    ("PENCIL", PENCIL),
    ("PENCIL_SOLID", PENCIL_SOLID),
    ("PENTAGON", PENTAGON),
    ("PENTAGON_SOLID", PENTAGON_SOLID),
    ("PERCENT", PERCENT),
    ("PHONE", PHONE),
    ("PHONE_ALERT", PHONE_ALERT),
    ("PHONE_CALL", PHONE_CALL),
    ("PHONE_CALL_SOLID", PHONE_CALL_SOLID),
    ("PHONE_CHECK", PHONE_CHECK),
    ("PHONE_CLOCK", PHONE_CLOCK),
    ("PHONE_CLOSE", PHONE_CLOSE),
    ("PHONE_DOWNLOAD", PHONE_DOWNLOAD),
    ("PHONE_HEART", PHONE_HEART),
    ("PHONE_MINUS", PHONE_MINUS),
    ("PHONE_OFF", PHONE_OFF),
    ("PHONE_PLUS", PHONE_PLUS),
    ("PHONE_SEARCH", PHONE_SEARCH),
    ("PHONE_SHARE", PHONE_SHARE),
    ("PHONE_SOLID", PHONE_SOLID),
    ("PHONE_STAR", PHONE_STAR),
    ("PHONE_UPLOAD", PHONE_UPLOAD),
    ("PHOTO", PHOTO),
    ("PHOTO_ALERT", PHOTO_ALERT),
    ("PHOTO_CHECK", PHOTO_CHECK),
    ("PHOTO_CLOCK", PHOTO_CLOCK),
    ("PHOTO_CLOSE", PHOTO_CLOSE),
    ("PHOTO_DOWNLOAD", PHOTO_DOWNLOAD),
    ("PHOTO_HEART", PHOTO_HEART),
    ("PHOTO_MINUS", PHOTO_MINUS),
    ("PHOTO_OFF", PHOTO_OFF),
    ("PHOTO_PLUS", PHOTO_PLUS),
    ("PHOTO_SEARCH", PHOTO_SEARCH),
    ("PHOTO_SHARE", PHOTO_SHARE),
    ("PHOTO_SOLID", PHOTO_SOLID),
    ("PHOTO_STAR", PHOTO_STAR),
    ("PHOTO_UPLOAD", PHOTO_UPLOAD),
    ("PHOTOS", PHOTOS),
    ("PHOTOS_SOLID", PHOTOS_SOLID),
    ("PI", PI),
    ("PIANO", PIANO),
    ("PIANO_SOLID", PIANO_SOLID),
    ("PICTURE_IN_PICTURE", PICTURE_IN_PICTURE),
    ("PICTURE_IN_PICTURE_SOLID", PICTURE_IN_PICTURE_SOLID),
    ("PIE_CHART", PIE_CHART),
    ("PIE_CHART_SOLID", PIE_CHART_SOLID),
    ("PILL", PILL),
    ("PILL_SOLID", PILL_SOLID),
    ("PIN", PIN),
    ("PIN_OFF", PIN_OFF),
    ("PIPETTE", PIPETTE),
    ("PIZZA", PIZZA),
    ("PIZZA_SOLID", PIZZA_SOLID),
    ("PLAY", PLAY),
    ("PLAY_LINE", PLAY_LINE),
    ("PLAYLIST", PLAYLIST),
    ("PLUG", PLUG),
    ("PLUG_OFF", PLUG_OFF),
    ("PLUG_SOLID", PLUG_SOLID),
    ("PLUS", PLUS),
    ("PODCAST", PODCAST),
    ("PODCAST_SOLID", PODCAST_SOLID),
    ("POINTING_HAND", POINTING_HAND),
    ("POINTING_HAND_SOLID", POINTING_HAND_SOLID),
    ("POUND", POUND),
    ("POWER", POWER),
    ("POWER_OFF", POWER_OFF),
    ("PRINT", PRINT),
    ("PRINT_OFF", PRINT_OFF),
    ("PRINT_SOLID", PRINT_SOLID),
    ("PROCESSOR", PROCESSOR),
    ("PROCESSOR_SOLID", PROCESSOR_SOLID),
    ("PULSE", PULSE),
    ("QR_CODE", QR_CODE),
    ("QUOTE", QUOTE),
    ("RADIO", RADIO),
    ("RADIO_SOLID", RADIO_SOLID),
    ("RAINBOW", RAINBOW),
    ("RECEIPT", RECEIPT),
    ("RECEIPT_SOLID", RECEIPT_SOLID),
    ("RECORD", RECORD),
    ("RECORD_SOLID", RECORD_SOLID),
    ("REDO", REDO),
    ("REFRESH", REFRESH),
    ("REMOTE", REMOTE),
    ("REMOTE_SOLID", REMOTE_SOLID),
    ("REPEAT", REPEAT),
    ("REPLY", REPLY),
    ("REPLY_ALL", REPLY_ALL),
    ("RESTAURANT", RESTAURANT),
    ("RESTAURANT_OFF", RESTAURANT_OFF),
    ("ROBOT", ROBOT),
    ("ROBOT_OFF", ROBOT_OFF),
    ("ROBOT_SOLID", ROBOT_SOLID),
    ("ROCKET", ROCKET),
    ("ROCKET_SOLID", ROCKET_SOLID),
    ("ROTATE_LEFT", ROTATE_LEFT),
    ("ROUTE", ROUTE),
    ("ROUTE_SOLID", ROUTE_SOLID),
    ("ROUTER", ROUTER),
    ("ROUTER_OFF", ROUTER_OFF),
    ("ROUTER_SOLID", ROUTER_SOLID),
    ("ROWS", ROWS),
    ("ROWS_SOLID", ROWS_SOLID),
    ("RSS", RSS),
    ("RULER", RULER),
    ("RULER_SOLID", RULER_SOLID),
    ("SAD", SAD),
    ("SAD_SOLID", SAD_SOLID),
    ("SAFE", SAFE),
    ("SAFE_SOLID", SAFE_SOLID),
    ("SAVE", SAVE),
    ("SAVE_SOLID", SAVE_SOLID),
    ("SCAN", SCAN),
    ("SCATTER_CHART", SCATTER_CHART),
    ("SD_CARD", SD_CARD),
    ("SD_CARD_SOLID", SD_CARD_SOLID),
    ("SEARCH", SEARCH),
    ("SEND", SEND),
    ("SEND_SOLID", SEND_SOLID),
    ("SERVER", SERVER),
    ("SERVER_ALERT", SERVER_ALERT),
    ("SERVER_CHECK", SERVER_CHECK),
    ("SERVER_CLOCK", SERVER_CLOCK),
    ("SERVER_CLOSE", SERVER_CLOSE),
    ("SERVER_DOWNLOAD", SERVER_DOWNLOAD),
    ("SERVER_MINUS", SERVER_MINUS),
    ("SERVER_OFF", SERVER_OFF),
    ("SERVER_PLUS", SERVER_PLUS),
    ("SERVER_SEARCH", SERVER_SEARCH),
    ("SERVER_SHARE", SERVER_SHARE),
    ("SERVER_SOLID", SERVER_SOLID),
    ("SERVER_UPLOAD", SERVER_UPLOAD),
    ("SHAPES", SHAPES),
    ("SHAPES_SOLID", SHAPES_SOLID),
    ("SHARE", SHARE),
    ("SHIELD", SHIELD),
    ("SHIELD_ALERT", SHIELD_ALERT),
    ("SHIELD_ALERT_SOLID", SHIELD_ALERT_SOLID),
    ("SHIELD_BLANK", SHIELD_BLANK),
    ("SHIELD_BLANK_SOLID", SHIELD_BLANK_SOLID),
    ("SHIELD_CHECK", SHIELD_CHECK),
    ("SHIELD_CLOCK", SHIELD_CLOCK),
    ("SHIELD_CLOSE", SHIELD_CLOSE),
    ("SHIELD_DOWNLOAD", SHIELD_DOWNLOAD),
    ("SHIELD_MINUS", SHIELD_MINUS),
    ("SHIELD_OFF", SHIELD_OFF),
    ("SHIELD_PLUS", SHIELD_PLUS),
    ("SHIELD_SEARCH", SHIELD_SEARCH),
    ("SHIELD_SHARE", SHIELD_SHARE),
    ("SHIELD_SOLID", SHIELD_SOLID),
    ("SHIELD_UPLOAD", SHIELD_UPLOAD),
    ("SHIP", SHIP),
    ("SHIP_SOLID", SHIP_SOLID),
    ("SHIRT", SHIRT),
    ("SHIRT_SOLID", SHIRT_SOLID),
    ("SHUFFLE", SHUFFLE),
    ("SIDEBAR", SIDEBAR),
    ("SIDEBAR_RIGHT", SIDEBAR_RIGHT),
    ("SIDEBAR_RIGHT_SOLID", SIDEBAR_RIGHT_SOLID),
    ("SIDEBAR_SOLID", SIDEBAR_SOLID),
    ("SIGMA", SIGMA),
    ("SIGN_IN", SIGN_IN),
    ("SIGN_OUT", SIGN_OUT),
    ("SIGNAL", SIGNAL),
    ("SIGNATURE", SIGNATURE),
    ("SIGNPOST", SIGNPOST),
    ("SIGNPOST_SOLID", SIGNPOST_SOLID),
    ("SIREN", SIREN),
    ("SIREN_SOLID", SIREN_SOLID),
    ("SKIP_NEXT", SKIP_NEXT),
    ("SKIP_PREVIOUS", SKIP_PREVIOUS),
    ("SKULL", SKULL),
    ("SKULL_SOLID", SKULL_SOLID),
    ("SLIDERS", SLIDERS),
    ("SMILE", SMILE),
    ("SMILE_SOLID", SMILE_SOLID),
    ("SNOWFLAKE", SNOWFLAKE),
    ("SOFA", SOFA),
    ("SOFA_SOLID", SOFA_SOLID),
    ("SORT", SORT),
    ("SOUND_WAVE", SOUND_WAVE),
    ("SOUP", SOUP),
    ("SOUP_SOLID", SOUP_SOLID),
    ("SPACE", SPACE),
    ("SPARKLES", SPARKLES),
    ("SPARKLES_SOLID", SPARKLES_SOLID),
    ("SPEAKER", SPEAKER),
    ("SPEAKER_LOW", SPEAKER_LOW),
    ("SPEAKER_LOW_SOLID", SPEAKER_LOW_SOLID),
    ("SPEAKER_MUTE", SPEAKER_MUTE),
    ("SPEAKER_MUTE_SOLID", SPEAKER_MUTE_SOLID),
    ("SPEAKER_OFF", SPEAKER_OFF),
    ("SPEAKER_SOLID", SPEAKER_SOLID),
    ("SPLIT", SPLIT),
    ("SPROUT", SPROUT),
    ("SPROUT_SOLID", SPROUT_SOLID),
    ("SQUARE", SQUARE),
    ("SQUARE_ARROW_DOWN", SQUARE_ARROW_DOWN),
    ("SQUARE_ARROW_DOWN_LEFT", SQUARE_ARROW_DOWN_LEFT),
    ("SQUARE_ARROW_DOWN_LEFT_SOLID", SQUARE_ARROW_DOWN_LEFT_SOLID),
    ("SQUARE_ARROW_DOWN_RIGHT", SQUARE_ARROW_DOWN_RIGHT),
    ("SQUARE_ARROW_DOWN_RIGHT_SOLID", SQUARE_ARROW_DOWN_RIGHT_SOLID),
    ("SQUARE_ARROW_DOWN_SOLID", SQUARE_ARROW_DOWN_SOLID),
    ("SQUARE_ARROW_LEFT", SQUARE_ARROW_LEFT),
    ("SQUARE_ARROW_LEFT_SOLID", SQUARE_ARROW_LEFT_SOLID),
    ("SQUARE_ARROW_RIGHT", SQUARE_ARROW_RIGHT),
    ("SQUARE_ARROW_RIGHT_SOLID", SQUARE_ARROW_RIGHT_SOLID),
    ("SQUARE_ARROW_UP", SQUARE_ARROW_UP),
    ("SQUARE_ARROW_UP_LEFT", SQUARE_ARROW_UP_LEFT),
    ("SQUARE_ARROW_UP_LEFT_SOLID", SQUARE_ARROW_UP_LEFT_SOLID),
    ("SQUARE_ARROW_UP_RIGHT", SQUARE_ARROW_UP_RIGHT),
    ("SQUARE_ARROW_UP_RIGHT_SOLID", SQUARE_ARROW_UP_RIGHT_SOLID),
    ("SQUARE_ARROW_UP_SOLID", SQUARE_ARROW_UP_SOLID),
    ("SQUARE_ASTERISK", SQUARE_ASTERISK),
    ("SQUARE_ASTERISK_SOLID", SQUARE_ASTERISK_SOLID),
    ("SQUARE_BACKWARD", SQUARE_BACKWARD),
    ("SQUARE_BACKWARD_SOLID", SQUARE_BACKWARD_SOLID),
    ("SQUARE_BAHT", SQUARE_BAHT),
    ("SQUARE_BAHT_SOLID", SQUARE_BAHT_SOLID),
    ("SQUARE_BOLT", SQUARE_BOLT),
    ("SQUARE_BOLT_SOLID", SQUARE_BOLT_SOLID),
    ("SQUARE_BOOKMARK", SQUARE_BOOKMARK),
    ("SQUARE_BOOKMARK_SOLID", SQUARE_BOOKMARK_SOLID),
    ("SQUARE_CHECK", SQUARE_CHECK),
    ("SQUARE_CHECK_SOLID", SQUARE_CHECK_SOLID),
    ("SQUARE_CHEVRON_DOWN", SQUARE_CHEVRON_DOWN),
    ("SQUARE_CHEVRON_DOWN_SOLID", SQUARE_CHEVRON_DOWN_SOLID),
    ("SQUARE_CHEVRON_LEFT", SQUARE_CHEVRON_LEFT),
    ("SQUARE_CHEVRON_LEFT_SOLID", SQUARE_CHEVRON_LEFT_SOLID),
    ("SQUARE_CHEVRON_RIGHT", SQUARE_CHEVRON_RIGHT),
    ("SQUARE_CHEVRON_RIGHT_SOLID", SQUARE_CHEVRON_RIGHT_SOLID),
    ("SQUARE_CHEVRON_UP", SQUARE_CHEVRON_UP),
    ("SQUARE_CHEVRON_UP_SOLID", SQUARE_CHEVRON_UP_SOLID),
    ("SQUARE_CLOSE", SQUARE_CLOSE),
    ("SQUARE_CLOSE_SOLID", SQUARE_CLOSE_SOLID),
    ("SQUARE_CODE", SQUARE_CODE),
    ("SQUARE_CODE_SOLID", SQUARE_CODE_SOLID),
    ("SQUARE_DOLLAR", SQUARE_DOLLAR),
    ("SQUARE_DOLLAR_SOLID", SQUARE_DOLLAR_SOLID),
    ("SQUARE_EQUAL", SQUARE_EQUAL),
    ("SQUARE_EQUAL_SOLID", SQUARE_EQUAL_SOLID),
    ("SQUARE_EURO", SQUARE_EURO),
    ("SQUARE_EURO_SOLID", SQUARE_EURO_SOLID),
    ("SQUARE_FLAG", SQUARE_FLAG),
    ("SQUARE_FLAG_SOLID", SQUARE_FLAG_SOLID),
    ("SQUARE_FORWARD", SQUARE_FORWARD),
    ("SQUARE_FORWARD_SOLID", SQUARE_FORWARD_SOLID),
    ("SQUARE_HASH", SQUARE_HASH),
    ("SQUARE_HASH_SOLID", SQUARE_HASH_SOLID),
    ("SQUARE_HEART", SQUARE_HEART),
    ("SQUARE_HEART_SOLID", SQUARE_HEART_SOLID),
    ("SQUARE_HOME", SQUARE_HOME),
    ("SQUARE_HOME_SOLID", SQUARE_HOME_SOLID),
    ("SQUARE_MENU", SQUARE_MENU),
    ("SQUARE_MENU_SOLID", SQUARE_MENU_SOLID),
    ("SQUARE_MINUS", SQUARE_MINUS),
    ("SQUARE_MINUS_SOLID", SQUARE_MINUS_SOLID),
    ("SQUARE_MORE", SQUARE_MORE),
    ("SQUARE_MORE_SOLID", SQUARE_MORE_SOLID),
    ("SQUARE_MUSIC", SQUARE_MUSIC),
    ("SQUARE_MUSIC_SOLID", SQUARE_MUSIC_SOLID),
    ("SQUARE_PAUSE", SQUARE_PAUSE),
    ("SQUARE_PAUSE_SOLID", SQUARE_PAUSE_SOLID),
    ("SQUARE_PERCENT", SQUARE_PERCENT),
    ("SQUARE_PERCENT_SOLID", SQUARE_PERCENT_SOLID),
    ("SQUARE_PLAY", SQUARE_PLAY),
    ("SQUARE_PLAY_SOLID", SQUARE_PLAY_SOLID),
    ("SQUARE_PLUS", SQUARE_PLUS),
    ("SQUARE_PLUS_SOLID", SQUARE_PLUS_SOLID),
    ("SQUARE_POUND", SQUARE_POUND),
    ("SQUARE_POUND_SOLID", SQUARE_POUND_SOLID),
    ("SQUARE_ROOT", SQUARE_ROOT),
    ("SQUARE_SOLID", SQUARE_SOLID),
    ("SQUARE_STAR", SQUARE_STAR),
    ("SQUARE_STAR_SOLID", SQUARE_STAR_SOLID),
    ("SQUARE_STOP", SQUARE_STOP),
    ("SQUARE_STOP_SOLID", SQUARE_STOP_SOLID),
    ("SQUARE_USER", SQUARE_USER),
    ("SQUARE_USER_SOLID", SQUARE_USER_SOLID),
    ("SQUARE_YEN", SQUARE_YEN),
    ("SQUARE_YEN_SOLID", SQUARE_YEN_SOLID),
    ("STAIRS", STAIRS),
    ("STAR", STAR),
    ("STAR_LINE", STAR_LINE),
    ("STAR_OFF", STAR_OFF),
    ("STETHOSCOPE", STETHOSCOPE),
    ("STOP", STOP),
    ("STOP_LINE", STOP_LINE),
    ("STORE", STORE),
    ("STORE_SOLID", STORE_SOLID),
    ("STRIKETHROUGH", STRIKETHROUGH),
    ("SUBTITLES", SUBTITLES),
    ("SUBTITLES_OFF", SUBTITLES_OFF),
    ("SUBTITLES_SOLID", SUBTITLES_SOLID),
    ("SUN", SUN),
    ("SUN_OFF", SUN_OFF),
    ("SUN_SOLID", SUN_SOLID),
    ("SUNRISE", SUNRISE),
    ("SUNSET", SUNSET),
    ("SURPRISED", SURPRISED),
    ("SURPRISED_SOLID", SURPRISED_SOLID),
    ("SWAP", SWAP),
    ("SYNC", SYNC),
    ("TABLE", TABLE),
    ("TABLE_ALERT", TABLE_ALERT),
    ("TABLE_CHECK", TABLE_CHECK),
    ("TABLE_CLOCK", TABLE_CLOCK),
    ("TABLE_CLOSE", TABLE_CLOSE),
    ("TABLE_DOWNLOAD", TABLE_DOWNLOAD),
    ("TABLE_MINUS", TABLE_MINUS),
    ("TABLE_PLUS", TABLE_PLUS),
    ("TABLE_SEARCH", TABLE_SEARCH),
    ("TABLE_SHARE", TABLE_SHARE),
    ("TABLE_SOLID", TABLE_SOLID),
    ("TABLE_UPLOAD", TABLE_UPLOAD),
    ("TABLET", TABLET),
    ("TABLET_SOLID", TABLET_SOLID),
    ("TAG", TAG),
    ("TAG_ALERT", TAG_ALERT),
    ("TAG_CHECK", TAG_CHECK),
    ("TAG_CLOCK", TAG_CLOCK),
    ("TAG_CLOSE", TAG_CLOSE),
    ("TAG_DOWNLOAD", TAG_DOWNLOAD),
    ("TAG_MINUS", TAG_MINUS),
    ("TAG_OFF", TAG_OFF),
    ("TAG_PLUS", TAG_PLUS),
    ("TAG_SEARCH", TAG_SEARCH),
    ("TAG_SHARE", TAG_SHARE),
    ("TAG_SOLID", TAG_SOLID),
    ("TAG_UPLOAD", TAG_UPLOAD),
    ("TARGET", TARGET),
    ("TEAM", TEAM),
    ("TELEVISION", TELEVISION),
    ("TELEVISION_SOLID", TELEVISION_SOLID),
    ("TENT", TENT),
    ("TENT_SOLID", TENT_SOLID),
    ("TERMINAL", TERMINAL),
    ("TERMINAL_SOLID", TERMINAL_SOLID),
    ("TEXT", TEXT),
    ("TEXT_SIZE", TEXT_SIZE),
    ("THERMOMETER", THERMOMETER),
    ("THERMOMETER_SOLID", THERMOMETER_SOLID),
    ("THUMBS_DOWN", THUMBS_DOWN),
    ("THUMBS_DOWN_SOLID", THUMBS_DOWN_SOLID),
    ("THUMBS_UP", THUMBS_UP),
    ("THUMBS_UP_SOLID", THUMBS_UP_SOLID),
    ("TICKET", TICKET),
    ("TICKET_SOLID", TICKET_SOLID),
    ("TIMER", TIMER),
    ("TIMER_SOLID", TIMER_SOLID),
    ("TOGGLE", TOGGLE),
    ("TOGGLE_SOLID", TOGGLE_SOLID),
    ("TOOLBOX", TOOLBOX),
    ("TOOLBOX_SOLID", TOOLBOX_SOLID),
    ("TOOTH", TOOTH),
    ("TOOTH_SOLID", TOOTH_SOLID),
    ("TORNADO", TORNADO),
    ("TRAFFIC_LIGHT", TRAFFIC_LIGHT),
    ("TRAFFIC_LIGHT_SOLID", TRAFFIC_LIGHT_SOLID),
    ("TRAIN", TRAIN),
    ("TRAIN_SOLID", TRAIN_SOLID),
    ("TRANSLATE", TRANSLATE),
    ("TRASH", TRASH),
    ("TRASH_SOLID", TRASH_SOLID),
    ("TREE", TREE),
    ("TREE_SOLID", TREE_SOLID),
    ("TREND_DOWN", TREND_DOWN),
    ("TREND_UP", TREND_UP),
    ("TRIANGLE", TRIANGLE),
    ("TRIANGLE_SOLID", TRIANGLE_SOLID),
    ("TROPHY", TROPHY),
    ("TROPHY_SOLID", TROPHY_SOLID),
    ("TRUCK", TRUCK),
    ("TRUCK_SOLID", TRUCK_SOLID),
    ("UMBRELLA", UMBRELLA),
    ("UMBRELLA_SOLID", UMBRELLA_SOLID),
    ("UNDERLINE", UNDERLINE),
    ("UNDO", UNDO),
    ("UNLOCK", UNLOCK),
    ("UNLOCK_SOLID", UNLOCK_SOLID),
    ("UPLOAD", UPLOAD),
    ("USB_DRIVE", USB_DRIVE),
    ("USB_DRIVE_SOLID", USB_DRIVE_SOLID),
    ("USER", USER),
    ("USER_ALERT", USER_ALERT),
    ("USER_CHECK", USER_CHECK),
    ("USER_CLOCK", USER_CLOCK),
    ("USER_CLOSE", USER_CLOSE),
    ("USER_DOWNLOAD", USER_DOWNLOAD),
    ("USER_HEART", USER_HEART),
    ("USER_LINE", USER_LINE),
    ("USER_MINUS", USER_MINUS),
    ("USER_OFF", USER_OFF),
    ("USER_PLUS", USER_PLUS),
    ("USER_SEARCH", USER_SEARCH),
    ("USER_SHARE", USER_SHARE),
    ("USER_STAR", USER_STAR),
    ("USER_UPLOAD", USER_UPLOAD),
    ("VIDEO", VIDEO),
    ("VIDEO_ALERT", VIDEO_ALERT),
    ("VIDEO_CHECK", VIDEO_CHECK),
    ("VIDEO_CLOCK", VIDEO_CLOCK),
    ("VIDEO_CLOSE", VIDEO_CLOSE),
    ("VIDEO_DOWNLOAD", VIDEO_DOWNLOAD),
    ("VIDEO_HEART", VIDEO_HEART),
    ("VIDEO_MINUS", VIDEO_MINUS),
    ("VIDEO_OFF", VIDEO_OFF),
    ("VIDEO_PLUS", VIDEO_PLUS),
    ("VIDEO_SEARCH", VIDEO_SEARCH),
    ("VIDEO_SHARE", VIDEO_SHARE),
    ("VIDEO_SOLID", VIDEO_SOLID),
    ("VIDEO_STAR", VIDEO_STAR),
    ("VIDEO_UPLOAD", VIDEO_UPLOAD),
    ("VIRUS", VIRUS),
    ("VIRUS_SOLID", VIRUS_SOLID),
    ("VOICEMAIL", VOICEMAIL),
    ("WALK", WALK),
    ("WALLET", WALLET),
    ("WALLET_SOLID", WALLET_SOLID),
    ("WAND", WAND),
    ("WAND_SOLID", WAND_SOLID),
    ("WARNING", WARNING),
    ("WARNING_SOLID", WARNING_SOLID),
    ("WASHING_MACHINE", WASHING_MACHINE),
    ("WASHING_MACHINE_SOLID", WASHING_MACHINE_SOLID),
    ("WATCH", WATCH),
    ("WATCH_SOLID", WATCH_SOLID),
    ("WAVES", WAVES),
    ("WEBCAM", WEBCAM),
    ("WEBCAM_OFF", WEBCAM_OFF),
    ("WEBCAM_SOLID", WEBCAM_SOLID),
    ("WHEELCHAIR", WHEELCHAIR),
    ("WIFI", WIFI),
    ("WIFI_OFF", WIFI_OFF),
    ("WIND", WIND),
    ("WINDOW", WINDOW),
    ("WINDOW_ALERT", WINDOW_ALERT),
    ("WINDOW_CHECK", WINDOW_CHECK),
    ("WINDOW_CLOCK", WINDOW_CLOCK),
    ("WINDOW_CLOSE", WINDOW_CLOSE),
    ("WINDOW_DOWNLOAD", WINDOW_DOWNLOAD),
    ("WINDOW_MINUS", WINDOW_MINUS),
    ("WINDOW_PLUS", WINDOW_PLUS),
    ("WINDOW_SEARCH", WINDOW_SEARCH),
    ("WINDOW_SHARE", WINDOW_SHARE),
    ("WINDOW_SOLID", WINDOW_SOLID),
    ("WINDOW_UPLOAD", WINDOW_UPLOAD),
    ("WINE", WINE),
    ("WINE_SOLID", WINE_SOLID),
    ("WINK", WINK),
    ("WINK_SOLID", WINK_SOLID),
    ("WRENCH", WRENCH),
    ("WRENCH_SOLID", WRENCH_SOLID),
    ("YEN", YEN),
    ("ZOOM_IN", ZOOM_IN),
    ("ZOOM_OUT", ZOOM_OUT),
];
