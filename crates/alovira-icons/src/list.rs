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
pub const AIRPLANE_OFF: Icon = Icon::layers("Airplane mode, off", &[Layer::solid("M11.55 1.4L12.45 1.4Q13.8 1.4 13.8 2.75L13.8 7.45Q13.8 8.8 14.96 9.49L21.09 13.14Q22.2 13.8 22.2 15.09L22.2 15.31Q22.2 16.6 20.95 16.27L15.11 14.74Q13.8 14.4 13.73 15.75L13.67 17.05Q13.6 18.4 14.74 19.13L15.55 19.65Q16.4 20.2 16.4 21.21L16.4 21.39Q16.4 22.4 15.42 22.13L13.3 21.56Q12 21.2 10.7 21.56L8.58 22.13Q7.6 22.4 7.6 21.39L7.6 21.21Q7.6 20.2 8.45 19.65L9.26 19.13Q10.4 18.4 10.33 17.05L10.27 15.75Q10.2 14.4 8.89 14.74L3.05 16.27Q1.8 16.6 1.8 15.31L1.8 15.09Q1.8 13.8 2.91 13.14L9.04 9.49Q10.2 8.8 10.2 7.45L10.2 2.75Q10.2 1.4 11.55 1.4Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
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
/// Almost equal.
pub const ALMOST_EQUAL: Icon = Icon::line("Almost equal", "M4.5 9.7Q8.3 6 12 8.7T19.5 7.7M4.5 16.3Q8.3 12.6 12 15.3T19.5 14.3");
/// Ambulance.
pub const AMBULANCE: Icon = Icon::layers("Ambulance", &[Layer::line("M3 7.5Q3 6 4.5 6H14.7Q15.8 6 16.5 6.8L20 11.2Q21 12.3 21 13.6V15.7Q21 17.2 19.5 17.2H4.5Q3 17.2 3 15.7ZM9 8.3V13.3M6.5 10.8H11.5M15 9.3V12H20"), Layer::solid("M4.55 17.2A2.95 2.95 0 1 0 10.45 17.2A2.95 2.95 0 1 0 4.55 17.2Z").cut(), Layer::solid("M13.55 17.2A2.95 2.95 0 1 0 19.45 17.2A2.95 2.95 0 1 0 13.55 17.2Z").cut(), Layer::line("M5.5 17.2A2 2 0 1 0 9.5 17.2A2 2 0 1 0 5.5 17.2ZM14.5 17.2A2 2 0 1 0 18.5 17.2A2 2 0 1 0 14.5 17.2ZM8.5 3.2H10.5")]);
/// Ambulance, filled.
pub const AMBULANCE_SOLID: Icon = Icon::layers("Ambulance, filled", &[Layer::solid("M3 7.5Q3 6 4.5 6H14.7Q15.8 6 16.5 6.8L20 11.2Q21 12.3 21 13.6V15.7Q21 17.2 19.5 17.2H4.5Q3 17.2 3 15.7Z"), Layer::line("M3 7.5Q3 6 4.5 6H14.7Q15.8 6 16.5 6.8L20 11.2Q21 12.3 21 13.6V15.7Q21 17.2 19.5 17.2H4.5Q3 17.2 3 15.7Z"), Layer::line("M9 8.3V13.3M6.5 10.8H11.5M15 9.3V12H20").width(1.8).cut(), Layer::solid("M3.3 17.2A4.2 4.2 0 1 0 11.7 17.2A4.2 4.2 0 1 0 3.3 17.2Z").cut(), Layer::solid("M12.3 17.2A4.2 4.2 0 1 0 20.7 17.2A4.2 4.2 0 1 0 12.3 17.2Z").cut(), Layer::line("M5.5 17.2A2 2 0 1 0 9.5 17.2A2 2 0 1 0 5.5 17.2ZM14.5 17.2A2 2 0 1 0 18.5 17.2A2 2 0 1 0 14.5 17.2ZM8.5 3.2H10.5")]);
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
/// To the bottom.
pub const ARROW_TO_BOTTOM: Icon = Icon::line("To the bottom", "M19 20.3L5 20.3M12 3.5L12 15.7M17.2 10.7L12 16L6.8 10.7");
/// To the left.
pub const ARROW_TO_LEFT: Icon = Icon::line("To the left", "M3.7 19L3.7 5M20.5 12L8.3 12M13.3 17.2L8 12L13.3 6.8");
/// To the right.
pub const ARROW_TO_RIGHT: Icon = Icon::line("To the right", "M20.3 5L20.3 19M3.5 12L15.7 12M10.7 6.8L16 12L10.7 17.2");
/// To the top.
pub const ARROW_TO_TOP: Icon = Icon::line("To the top", "M5 3.7L19 3.7M12 20.5L12 8.3M6.8 13.3L12 8L17.2 13.3");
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
/// Avocado.
pub const AVOCADO: Icon = Icon::line("Avocado", "M12 3.3C9.3 3.3 8.6 6 7.6 8.6C6.6 11.1 5.4 12.4 5.4 14.9C5.4 18.4 8.3 20.8 12 20.8C15.7 20.8 18.6 18.4 18.6 14.9C18.6 12.4 17.4 11.1 16.4 8.6C15.4 6 14.7 3.3 12 3.3ZM9.5 14.9A2.5 2.5 0 1 0 14.5 14.9A2.5 2.5 0 1 0 9.5 14.9Z");
/// Avocado, filled.
pub const AVOCADO_SOLID: Icon = Icon::layers("Avocado, filled", &[Layer::solid("M12 3.3C9.3 3.3 8.6 6 7.6 8.6C6.6 11.1 5.4 12.4 5.4 14.9C5.4 18.4 8.3 20.8 12 20.8C15.7 20.8 18.6 18.4 18.6 14.9C18.6 12.4 17.4 11.1 16.4 8.6C15.4 6 14.7 3.3 12 3.3Z"), Layer::line("M12 3.3C9.3 3.3 8.6 6 7.6 8.6C6.6 11.1 5.4 12.4 5.4 14.9C5.4 18.4 8.3 20.8 12 20.8C15.7 20.8 18.6 18.4 18.6 14.9C18.6 12.4 17.4 11.1 16.4 8.6C15.4 6 14.7 3.3 12 3.3Z"), Layer::solid("M9.5 14.9A2.5 2.5 0 1 0 14.5 14.9A2.5 2.5 0 1 0 9.5 14.9Z").cut()]);
/// Award.
pub const AWARD: Icon = Icon::line("Award", "M6 9A6 6 0 1 0 18 9A6 6 0 1 0 6 9ZM8.5 14L7 21L12 18.3L17 21L15.5 14M10 9A2 2 0 1 0 14 9A2 2 0 1 0 10 9Z");
/// Award, filled.
pub const AWARD_SOLID: Icon = Icon::layers("Award, filled", &[Layer::solid("M6 9A6 6 0 1 0 18 9A6 6 0 1 0 6 9Z"), Layer::line("M6 9A6 6 0 1 0 18 9A6 6 0 1 0 6 9Z"), Layer::line("M10 9A2 2 0 1 0 14 9A2 2 0 1 0 10 9Z").width(1.8).cut(), Layer::line("M8.5 14L7 21L12 18.3L17 21L15.5 14")]);
/// Axe.
pub const AXE: Icon = Icon::line("Axe", "M16.97 7.26L15 5.72Q13.16 4.02 13.32 1.86C9.86 2.72 7.4 5.87 7.41 9.43Q9.46 8.75 11.56 10.13L13.53 11.67ZM18.63 5.63L7.3 20.13");
/// Axe, filled.
pub const AXE_SOLID: Icon = Icon::layers("Axe, filled", &[Layer::solid("M16.97 7.26L15 5.72Q13.16 4.02 13.32 1.86C9.86 2.72 7.4 5.87 7.41 9.43Q9.46 8.75 11.56 10.13L13.53 11.67Z"), Layer::line("M16.97 7.26L15 5.72Q13.16 4.02 13.32 1.86C9.86 2.72 7.4 5.87 7.41 9.43Q9.46 8.75 11.56 10.13L13.53 11.67Z"), Layer::line("M18.63 5.63L7.3 20.13")]);
/// Baby.
pub const BABY: Icon = Icon::line("Baby", "M3.7 12.7A8.3 8.3 0 1 0 20.3 12.7A8.3 8.3 0 1 0 3.7 12.7ZM9 12.3H9.1M14.9 12.3H15M9.3 16Q12 18 14.7 16M12 4.4Q14.4 5.5 12.8 7.7");
/// Baby bottle.
pub const BABY_BOTTLE: Icon = Icon::line("Baby bottle", "M8 10.3H16V18Q16 20.7 13.3 20.7H10.7Q8 20.7 8 18ZM13 13.7H16M13 16.9H16M8 10.3V7.8H16V10.3M10.2 7.8Q10.2 5 12 3.2Q13.8 5 13.8 7.8");
/// Baby bottle, filled.
pub const BABY_BOTTLE_SOLID: Icon = Icon::layers("Baby bottle, filled", &[Layer::solid("M8 10.3H16V18Q16 20.7 13.3 20.7H10.7Q8 20.7 8 18Z"), Layer::line("M8 10.3H16V18Q16 20.7 13.3 20.7H10.7Q8 20.7 8 18Z"), Layer::line("M13 13.7H16M13 16.9H16").width(1.8).cut(), Layer::line("M8 10.3V7.8H16V10.3M10.2 7.8Q10.2 5 12 3.2Q13.8 5 13.8 7.8")]);
/// Baby, filled.
pub const BABY_SOLID: Icon = Icon::layers("Baby, filled", &[Layer::solid("M3.7 12.7A8.3 8.3 0 1 0 20.3 12.7A8.3 8.3 0 1 0 3.7 12.7Z"), Layer::line("M3.7 12.7A8.3 8.3 0 1 0 20.3 12.7A8.3 8.3 0 1 0 3.7 12.7Z"), Layer::line("M9 12.3H9.1M14.9 12.3H15M9.3 16Q12 18 14.7 16M12 4.4Q14.4 5.5 12.8 7.7").width(1.8).cut()]);
/// Backpack.
pub const BACKPACK: Icon = Icon::line("Backpack", "M5.5 12.5C5.5 8.5 8 6.3 12 6.3C16 6.3 18.5 8.5 18.5 12.5V18.5Q18.5 20.7 16.3 20.7H7.7Q5.5 20.7 5.5 18.5ZM9 20.7V15.8H15V20.7M10 10.8H14M9.3 6.5V5.2Q9.3 3.2 12 3.2T14.7 5.2V6.5");
/// Backpack, filled.
pub const BACKPACK_SOLID: Icon = Icon::layers("Backpack, filled", &[Layer::solid("M5.5 12.5C5.5 8.5 8 6.3 12 6.3C16 6.3 18.5 8.5 18.5 12.5V18.5Q18.5 20.7 16.3 20.7H7.7Q5.5 20.7 5.5 18.5Z"), Layer::line("M5.5 12.5C5.5 8.5 8 6.3 12 6.3C16 6.3 18.5 8.5 18.5 12.5V18.5Q18.5 20.7 16.3 20.7H7.7Q5.5 20.7 5.5 18.5Z"), Layer::line("M9 20.7V15.8H15V20.7M10 10.8H14").width(1.8).cut(), Layer::line("M9.3 6.5V5.2Q9.3 3.2 12 3.2T14.7 5.2V6.5")]);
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
/// Banana.
pub const BANANA: Icon = Icon::line("Banana", "M5 5.5L7.2 4.3C7.6 10.5 12.3 14.5 19.3 14.3L20.7 16.4C17.8 19.5 12.5 20.4 8.8 17.6C5.6 15.2 4.2 10.5 5 5.5Z");
/// Banana, filled.
pub const BANANA_SOLID: Icon = Icon::layers("Banana, filled", &[Layer::solid("M5 5.5L7.2 4.3C7.6 10.5 12.3 14.5 19.3 14.3L20.7 16.4C17.8 19.5 12.5 20.4 8.8 17.6C5.6 15.2 4.2 10.5 5 5.5Z"), Layer::line("M5 5.5L7.2 4.3C7.6 10.5 12.3 14.5 19.3 14.3L20.7 16.4C17.8 19.5 12.5 20.4 8.8 17.6C5.6 15.2 4.2 10.5 5 5.5Z")]);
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
/// Baseball.
pub const BASEBALL: Icon = Icon::line("Baseball", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM6 5.4Q9.6 12 6 18.6M18 5.4Q14.4 12 18 18.6");
/// Baseball, filled.
pub const BASEBALL_SOLID: Icon = Icon::layers("Baseball, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M6 5.4Q9.6 12 6 18.6M18 5.4Q14.4 12 18 18.6").width(1.8).cut()]);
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
pub const BATTERY_OFF: Icon = Icon::layers("Battery, off", &[Layer::line("M5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7ZM21.8 10.5V13.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Battery, filled.
pub const BATTERY_SOLID: Icon = Icon::layers("Battery, filled", &[Layer::solid("M5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7Z"), Layer::line("M5 7H16.5Q19 7 19 9.5V14.5Q19 17 16.5 17H5Q2.5 17 2.5 14.5V9.5Q2.5 7 5 7Z"), Layer::line("M21.8 10.5V13.5")]);
/// Bear.
pub const BEAR: Icon = Icon::line("Bear", "M8.3 5.9C7.7 4.4 5.9 3.7 4.5 4.5C2.9 5.4 2.6 7.6 4.3 9.1C3.7 10.3 3.4 11.6 3.4 12.9C3.4 17.4 7.2 20.3 12 20.3C16.8 20.3 20.6 17.4 20.6 12.9C20.6 11.6 20.3 10.3 19.7 9.1C21.4 7.6 21.1 5.4 19.5 4.5C18.1 3.7 16.3 4.4 15.7 5.9C14.6 5.4 13.3 5.2 12 5.2C10.7 5.2 9.4 5.4 8.3 5.9ZM8.3 11H8.4M15.6 11H15.7M10.8 13.7H13.2L12 14.9ZM9.6 16.9Q12 18 14.4 16.9");
/// Bear, filled.
pub const BEAR_SOLID: Icon = Icon::layers("Bear, filled", &[Layer::solid("M8.3 5.9C7.7 4.4 5.9 3.7 4.5 4.5C2.9 5.4 2.6 7.6 4.3 9.1C3.7 10.3 3.4 11.6 3.4 12.9C3.4 17.4 7.2 20.3 12 20.3C16.8 20.3 20.6 17.4 20.6 12.9C20.6 11.6 20.3 10.3 19.7 9.1C21.4 7.6 21.1 5.4 19.5 4.5C18.1 3.7 16.3 4.4 15.7 5.9C14.6 5.4 13.3 5.2 12 5.2C10.7 5.2 9.4 5.4 8.3 5.9Z"), Layer::line("M8.3 5.9C7.7 4.4 5.9 3.7 4.5 4.5C2.9 5.4 2.6 7.6 4.3 9.1C3.7 10.3 3.4 11.6 3.4 12.9C3.4 17.4 7.2 20.3 12 20.3C16.8 20.3 20.6 17.4 20.6 12.9C20.6 11.6 20.3 10.3 19.7 9.1C21.4 7.6 21.1 5.4 19.5 4.5C18.1 3.7 16.3 4.4 15.7 5.9C14.6 5.4 13.3 5.2 12 5.2C10.7 5.2 9.4 5.4 8.3 5.9Z"), Layer::line("M8.3 11H8.4M15.6 11H15.7M10.8 13.7H13.2L12 14.9ZM9.6 16.9Q12 18 14.4 16.9").width(1.8).cut()]);
/// Bed.
pub const BED: Icon = Icon::line("Bed", "M3 5V19M3 16H21M21 19V13Q21 10.5 18.5 10.5H11V16M5.3 11.7A1.7 1.7 0 1 0 8.7 11.7A1.7 1.7 0 1 0 5.3 11.7Z");
/// Bee.
pub const BEE: Icon = Icon::line("Bee", "M5.2 14.4A6.8 4.9 0 1 0 18.8 14.4A6.8 4.9 0 1 0 5.2 14.4ZM10 9.9V18.9M14 9.9V18.9M11.4 9.3C8.3 8.8 7 3.7 9.5 3.5C11.3 3.4 12 6.5 12 9.3C12 6.5 12.7 3.4 14.5 3.5C17 3.7 15.7 8.8 12.6 9.3");
/// Bee, filled.
pub const BEE_SOLID: Icon = Icon::layers("Bee, filled", &[Layer::solid("M5.2 14.4A6.8 4.9 0 1 0 18.8 14.4A6.8 4.9 0 1 0 5.2 14.4Z"), Layer::line("M5.2 14.4A6.8 4.9 0 1 0 18.8 14.4A6.8 4.9 0 1 0 5.2 14.4Z"), Layer::line("M10 9.9V18.9M14 9.9V18.9").width(1.8).cut(), Layer::line("M11.4 9.3C8.3 8.8 7 3.7 9.5 3.5C11.3 3.4 12 6.5 12 9.3C12 6.5 12.7 3.4 14.5 3.5C17 3.7 15.7 8.8 12.6 9.3")]);
/// Beer.
pub const BEER: Icon = Icon::line("Beer", "M5 7.5Q4.5 4.3 8 4.3Q10 2.5 12.5 4.2Q16.3 4 16 7.5V18.5Q16 20.5 14 20.5H7Q5 20.5 5 18.5ZM8.8 11V17M12.3 11V17M5 7.5H16M16 10H18Q20 10 20 12V15Q20 17 18 17H16");
/// Beer, filled.
pub const BEER_SOLID: Icon = Icon::layers("Beer, filled", &[Layer::solid("M5 7.5Q4.5 4.3 8 4.3Q10 2.5 12.5 4.2Q16.3 4 16 7.5V18.5Q16 20.5 14 20.5H7Q5 20.5 5 18.5Z"), Layer::line("M5 7.5Q4.5 4.3 8 4.3Q10 2.5 12.5 4.2Q16.3 4 16 7.5V18.5Q16 20.5 14 20.5H7Q5 20.5 5 18.5Z"), Layer::line("M8.8 11V17M12.3 11V17M5 7.5H16").width(1.8).cut(), Layer::line("M16 10H18Q20 10 20 12V15Q20 17 18 17H16")]);
/// Notifications.
pub const BELL: Icon = Icon::line("Notifications", "M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2");
/// Notifications, problem.
pub const BELL_ALERT: Icon = Icon::layers("Notifications, problem", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Notifications, fast.
pub const BELL_BOLT: Icon = Icon::layers("Notifications, fast", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Notifications, done.
pub const BELL_CHECK: Icon = Icon::layers("Notifications, done", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Notifications, later.
pub const BELL_CLOCK: Icon = Icon::layers("Notifications, later", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Notifications, discard.
pub const BELL_CLOSE: Icon = Icon::layers("Notifications, discard", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Notifications, download.
pub const BELL_DOWNLOAD: Icon = Icon::layers("Notifications, download", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Notifications, edit.
pub const BELL_EDIT: Icon = Icon::layers("Notifications, edit", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Notifications, settings.
pub const BELL_GEAR: Icon = Icon::layers("Notifications, settings", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Notifications, favorite.
pub const BELL_HEART: Icon = Icon::layers("Notifications, favorite", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Notifications, help.
pub const BELL_HELP: Icon = Icon::layers("Notifications, help", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Notifications, link.
pub const BELL_LINK: Icon = Icon::layers("Notifications, link", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Notifications, locked.
pub const BELL_LOCK: Icon = Icon::layers("Notifications, locked", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Notifications, remove.
pub const BELL_MINUS: Icon = Icon::layers("Notifications, remove", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Notifications, off.
pub const BELL_OFF: Icon = Icon::layers("Notifications, off", &[Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5ZM9.8 20.2Q12 21.8 14.2 20.2"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Notifications, add.
pub const BELL_PLUS: Icon = Icon::layers("Notifications, add", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Notifications, refresh.
pub const BELL_REFRESH: Icon = Icon::layers("Notifications, refresh", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Notifications, search.
pub const BELL_SEARCH: Icon = Icon::layers("Notifications, search", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Notifications, share.
pub const BELL_SHARE: Icon = Icon::layers("Notifications, share", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Notifications, filled.
pub const BELL_SOLID: Icon = Icon::layers("Notifications, filled", &[Layer::solid("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5Z"), Layer::line("M12 3.5C8.4 3.5 6.3 6.2 6.3 9.6C6.3 14 4.5 15.2 4.5 17H19.5C19.5 15.2 17.7 14 17.7 9.6C17.7 6.2 15.6 3.5 12 3.5Z"), Layer::line("M9.8 20.2Q12 21.8 14.2 20.2")]);
/// Notifications, smart.
pub const BELL_SPARKLE: Icon = Icon::layers("Notifications, smart", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Notifications, with a star.
pub const BELL_STAR: Icon = Icon::layers("Notifications, with a star", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Notifications, upload.
pub const BELL_UPLOAD: Icon = Icon::layers("Notifications, upload", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Notifications, person.
pub const BELL_USER: Icon = Icon::layers("Notifications, person", &[Layer::line("M8.8 2.5C5.78 2.5 4.01 4.77 4.01 7.62C4.01 11.32 2.5 12.33 2.5 13.84L15.1 13.84C15.1 12.33 13.59 11.32 13.59 7.62C13.59 4.77 11.82 2.5 8.8 2.5ZM6.95 16.53Q8.8 17.87 10.65 16.53"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Bicycle.
pub const BICYCLE: Icon = Icon::line("Bicycle", "M2.3 16A3.7 3.7 0 1 0 9.7 16A3.7 3.7 0 1 0 2.3 16ZM14.3 16A3.7 3.7 0 1 0 21.7 16A3.7 3.7 0 1 0 14.3 16ZM6 16L9 9.5H15L11.5 16H6M13.2 6H15L18 16M7.3 7H10.2");
/// Big arrow down.
pub const BIG_ARROW_DOWN: Icon = Icon::line("Big arrow down", "M13 19.7Q12 20.7 11 19.7L4 12.7Q3 11.5 4.5 11.5L8.3 11.5L8.3 5Q8.3 3.5 9.8 3.5L14.2 3.5Q15.7 3.5 15.7 5L15.7 11.5L19.5 11.5Q21 11.5 20 12.7Z");
/// Big arrow down, filled.
pub const BIG_ARROW_DOWN_SOLID: Icon = Icon::layers("Big arrow down, filled", &[Layer::solid("M13 19.7Q12 20.7 11 19.7L4 12.7Q3 11.5 4.5 11.5L8.3 11.5L8.3 5Q8.3 3.5 9.8 3.5L14.2 3.5Q15.7 3.5 15.7 5L15.7 11.5L19.5 11.5Q21 11.5 20 12.7Z"), Layer::line("M13 19.7Q12 20.7 11 19.7L4 12.7Q3 11.5 4.5 11.5L8.3 11.5L8.3 5Q8.3 3.5 9.8 3.5L14.2 3.5Q15.7 3.5 15.7 5L15.7 11.5L19.5 11.5Q21 11.5 20 12.7Z")]);
/// Big arrow left.
pub const BIG_ARROW_LEFT: Icon = Icon::line("Big arrow left", "M4.3 13Q3.3 12 4.3 11L11.3 4Q12.5 3 12.5 4.5L12.5 8.3L19 8.3Q20.5 8.3 20.5 9.8L20.5 14.2Q20.5 15.7 19 15.7L12.5 15.7L12.5 19.5Q12.5 21 11.3 20Z");
/// Big arrow left, filled.
pub const BIG_ARROW_LEFT_SOLID: Icon = Icon::layers("Big arrow left, filled", &[Layer::solid("M4.3 13Q3.3 12 4.3 11L11.3 4Q12.5 3 12.5 4.5L12.5 8.3L19 8.3Q20.5 8.3 20.5 9.8L20.5 14.2Q20.5 15.7 19 15.7L12.5 15.7L12.5 19.5Q12.5 21 11.3 20Z"), Layer::line("M4.3 13Q3.3 12 4.3 11L11.3 4Q12.5 3 12.5 4.5L12.5 8.3L19 8.3Q20.5 8.3 20.5 9.8L20.5 14.2Q20.5 15.7 19 15.7L12.5 15.7L12.5 19.5Q12.5 21 11.3 20Z")]);
/// Big arrow right.
pub const BIG_ARROW_RIGHT: Icon = Icon::line("Big arrow right", "M19.7 11Q20.7 12 19.7 13L12.7 20Q11.5 21 11.5 19.5L11.5 15.7L5 15.7Q3.5 15.7 3.5 14.2L3.5 9.8Q3.5 8.3 5 8.3L11.5 8.3L11.5 4.5Q11.5 3 12.7 4Z");
/// Big arrow right, filled.
pub const BIG_ARROW_RIGHT_SOLID: Icon = Icon::layers("Big arrow right, filled", &[Layer::solid("M19.7 11Q20.7 12 19.7 13L12.7 20Q11.5 21 11.5 19.5L11.5 15.7L5 15.7Q3.5 15.7 3.5 14.2L3.5 9.8Q3.5 8.3 5 8.3L11.5 8.3L11.5 4.5Q11.5 3 12.7 4Z"), Layer::line("M19.7 11Q20.7 12 19.7 13L12.7 20Q11.5 21 11.5 19.5L11.5 15.7L5 15.7Q3.5 15.7 3.5 14.2L3.5 9.8Q3.5 8.3 5 8.3L11.5 8.3L11.5 4.5Q11.5 3 12.7 4Z")]);
/// Big arrow up.
pub const BIG_ARROW_UP: Icon = Icon::line("Big arrow up", "M11 4.3Q12 3.3 13 4.3L20 11.3Q21 12.5 19.5 12.5L15.7 12.5L15.7 19Q15.7 20.5 14.2 20.5L9.8 20.5Q8.3 20.5 8.3 19L8.3 12.5L4.5 12.5Q3 12.5 4 11.3Z");
/// Big arrow up, filled.
pub const BIG_ARROW_UP_SOLID: Icon = Icon::layers("Big arrow up, filled", &[Layer::solid("M11 4.3Q12 3.3 13 4.3L20 11.3Q21 12.5 19.5 12.5L15.7 12.5L15.7 19Q15.7 20.5 14.2 20.5L9.8 20.5Q8.3 20.5 8.3 19L8.3 12.5L4.5 12.5Q3 12.5 4 11.3Z"), Layer::line("M11 4.3Q12 3.3 13 4.3L20 11.3Q21 12.5 19.5 12.5L15.7 12.5L15.7 19Q15.7 20.5 14.2 20.5L9.8 20.5Q8.3 20.5 8.3 19L8.3 12.5L4.5 12.5Q3 12.5 4 11.3Z")]);
/// Bird.
pub const BIRD: Icon = Icon::line("Bird", "M20.8 8.2L18.6 7.4C18 5.5 16.4 4.2 14.5 4.2C12 4.2 10.1 6.2 10.1 8.7V9.6C7.8 10.2 5.6 9.7 3.4 8.2C3.4 14.2 7 18.2 12.2 18.2C16 18.2 18.7 15.2 18.7 11.5V10ZM14.6 8.3H14.7M10.5 18.2V21M14 18V21");
/// Bird, filled.
pub const BIRD_SOLID: Icon = Icon::layers("Bird, filled", &[Layer::solid("M20.8 8.2L18.6 7.4C18 5.5 16.4 4.2 14.5 4.2C12 4.2 10.1 6.2 10.1 8.7V9.6C7.8 10.2 5.6 9.7 3.4 8.2C3.4 14.2 7 18.2 12.2 18.2C16 18.2 18.7 15.2 18.7 11.5V10Z"), Layer::line("M20.8 8.2L18.6 7.4C18 5.5 16.4 4.2 14.5 4.2C12 4.2 10.1 6.2 10.1 8.7V9.6C7.8 10.2 5.6 9.7 3.4 8.2C3.4 14.2 7 18.2 12.2 18.2C16 18.2 18.7 15.2 18.7 11.5V10Z"), Layer::line("M14.6 8.3H14.7").width(1.8).cut(), Layer::line("M10.5 18.2V21M14 18V21")]);
/// Blood.
pub const BLOOD: Icon = Icon::line("Blood", "M10.54 4.47C8.48 7.19 5.7 11.39 5.7 14.43C5.7 17.91 8.52 20.73 12 20.73C15.48 20.73 18.3 17.91 18.3 14.43C18.3 11.39 15.52 7.19 13.46 4.47Q12 2.64 10.54 4.47ZM12 11.3V16.7M9.3 14H14.7");
/// Blood, filled.
pub const BLOOD_SOLID: Icon = Icon::layers("Blood, filled", &[Layer::solid("M10.54 4.47C8.48 7.19 5.7 11.39 5.7 14.43C5.7 17.91 8.52 20.73 12 20.73C15.48 20.73 18.3 17.91 18.3 14.43C18.3 11.39 15.52 7.19 13.46 4.47Q12 2.64 10.54 4.47Z"), Layer::line("M10.54 4.47C8.48 7.19 5.7 11.39 5.7 14.43C5.7 17.91 8.52 20.73 12 20.73C15.48 20.73 18.3 17.91 18.3 14.43C18.3 11.39 15.52 7.19 13.46 4.47Q12 2.64 10.54 4.47Z"), Layer::line("M12 11.3V16.7M9.3 14H14.7").width(1.8).cut()]);
/// Bluetooth.
pub const BLUETOOTH: Icon = Icon::line("Bluetooth", "M7 7.5L17 16.5L12 21V3L17 7.5L7 16.5");
/// Bluetooth, off.
pub const BLUETOOTH_OFF: Icon = Icon::layers("Bluetooth, off", &[Layer::line("M7 7.5L17 16.5L12 21V3L17 7.5L7 16.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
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
pub const BOLT_OFF: Icon = Icon::layers("Power, off", &[Layer::solid("M12.17 3.43L5.99 11.27C4.84 12.73 5.36 13.8 7.22 13.8L7.78 13.8Q11 13.8 10.54 16.99L10.12 19.84C9.94 21.05 11.07 21.54 11.83 20.57L18.01 12.73C19.16 11.27 18.64 10.2 16.78 10.2L16.22 10.2Q13 10.2 13.46 7.01L13.88 4.16C14.06 2.95 12.93 2.46 12.17 3.43Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Bomb.
pub const BOMB: Icon = Icon::line("Bomb", "M3.7 14A6.8 6.8 0 1 0 17.3 14A6.8 6.8 0 1 0 3.7 14ZM7.2 14Q7.2 10.7 10.5 10.7M15.5 9L17.3 7.2Q18.7 5.8 20.5 7.5M18.3 3.3H18.4");
/// Bomb, filled.
pub const BOMB_SOLID: Icon = Icon::layers("Bomb, filled", &[Layer::solid("M3.7 14A6.8 6.8 0 1 0 17.3 14A6.8 6.8 0 1 0 3.7 14Z"), Layer::line("M3.7 14A6.8 6.8 0 1 0 17.3 14A6.8 6.8 0 1 0 3.7 14Z"), Layer::line("M7.2 14Q7.2 10.7 10.5 10.7").width(1.8).cut(), Layer::line("M15.5 9L17.3 7.2Q18.7 5.8 20.5 7.5M18.3 3.3H18.4")]);
/// Bone.
pub const BONE: Icon = Icon::line("Bone", "M7.55 13.63L13.63 7.55C11.65 6.41 11.29 4.22 13.06 3.3C14.69 2.52 16.1 3.51 16.24 5.21Q16.88 7.12 18.79 7.76C20.49 7.9 21.48 9.31 20.7 10.94C19.78 12.71 17.59 12.35 16.45 10.37L10.37 16.45C12.35 17.59 12.71 19.78 10.94 20.7C9.31 21.48 7.9 20.49 7.76 18.79Q7.12 16.88 5.21 16.24C3.51 16.1 2.52 14.69 3.3 13.06C4.22 11.29 6.41 11.65 7.55 13.63Z");
/// Bone, filled.
pub const BONE_SOLID: Icon = Icon::layers("Bone, filled", &[Layer::solid("M7.55 13.63L13.63 7.55C11.65 6.41 11.29 4.22 13.06 3.3C14.69 2.52 16.1 3.51 16.24 5.21Q16.88 7.12 18.79 7.76C20.49 7.9 21.48 9.31 20.7 10.94C19.78 12.71 17.59 12.35 16.45 10.37L10.37 16.45C12.35 17.59 12.71 19.78 10.94 20.7C9.31 21.48 7.9 20.49 7.76 18.79Q7.12 16.88 5.21 16.24C3.51 16.1 2.52 14.69 3.3 13.06C4.22 11.29 6.41 11.65 7.55 13.63Z"), Layer::line("M7.55 13.63L13.63 7.55C11.65 6.41 11.29 4.22 13.06 3.3C14.69 2.52 16.1 3.51 16.24 5.21Q16.88 7.12 18.79 7.76C20.49 7.9 21.48 9.31 20.7 10.94C19.78 12.71 17.59 12.35 16.45 10.37L10.37 16.45C12.35 17.59 12.71 19.78 10.94 20.7C9.31 21.48 7.9 20.49 7.76 18.79Q7.12 16.88 5.21 16.24C3.51 16.1 2.52 14.69 3.3 13.06C4.22 11.29 6.41 11.65 7.55 13.63Z")]);
/// Book.
pub const BOOK: Icon = Icon::line("Book", "M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5ZM5 18.5Q5 16.5 7 16.5H19");
/// Book, problem.
pub const BOOK_ALERT: Icon = Icon::layers("Book, problem", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Book, fast.
pub const BOOK_BOLT: Icon = Icon::layers("Book, fast", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Book, done.
pub const BOOK_CHECK: Icon = Icon::layers("Book, done", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Book, later.
pub const BOOK_CLOCK: Icon = Icon::layers("Book, later", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Book, discard.
pub const BOOK_CLOSE: Icon = Icon::layers("Book, discard", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Book, download.
pub const BOOK_DOWNLOAD: Icon = Icon::layers("Book, download", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Book, edit.
pub const BOOK_EDIT: Icon = Icon::layers("Book, edit", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Book, settings.
pub const BOOK_GEAR: Icon = Icon::layers("Book, settings", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Book, favorite.
pub const BOOK_HEART: Icon = Icon::layers("Book, favorite", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Book, help.
pub const BOOK_HELP: Icon = Icon::layers("Book, help", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Book, link.
pub const BOOK_LINK: Icon = Icon::layers("Book, link", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Book, locked.
pub const BOOK_LOCK: Icon = Icon::layers("Book, locked", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Book, remove.
pub const BOOK_MINUS: Icon = Icon::layers("Book, remove", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Open book.
pub const BOOK_OPEN: Icon = Icon::line("Open book", "M12 6.5Q9 4.5 3.5 4.5Q2.5 4.5 2.5 5.5V17Q2.5 18 3.5 18Q9 18 12 20Q15 18 20.5 18Q21.5 18 21.5 17V5.5Q21.5 4.5 20.5 4.5Q15 4.5 12 6.5ZM12 7V19.5");
/// Open book, filled.
pub const BOOK_OPEN_SOLID: Icon = Icon::layers("Open book, filled", &[Layer::solid("M12 6.5Q9 4.5 3.5 4.5Q2.5 4.5 2.5 5.5V17Q2.5 18 3.5 18Q9 18 12 20Q15 18 20.5 18Q21.5 18 21.5 17V5.5Q21.5 4.5 20.5 4.5Q15 4.5 12 6.5Z"), Layer::line("M12 6.5Q9 4.5 3.5 4.5Q2.5 4.5 2.5 5.5V17Q2.5 18 3.5 18Q9 18 12 20Q15 18 20.5 18Q21.5 18 21.5 17V5.5Q21.5 4.5 20.5 4.5Q15 4.5 12 6.5Z"), Layer::line("M12 7V19.5").width(1.8).cut()]);
/// Book, add.
pub const BOOK_PLUS: Icon = Icon::layers("Book, add", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Book, refresh.
pub const BOOK_REFRESH: Icon = Icon::layers("Book, refresh", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Book, search.
pub const BOOK_SEARCH: Icon = Icon::layers("Book, search", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Book, share.
pub const BOOK_SHARE: Icon = Icon::layers("Book, share", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Book, filled.
pub const BOOK_SOLID: Icon = Icon::layers("Book, filled", &[Layer::solid("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5Z"), Layer::line("M5 5.5Q5 3.5 7 3.5L18 3.5Q19 3.5 19 4.5L19 19.5Q19 20.5 18 20.5L7 20.5Q5 20.5 5 18.5L5 5.5Z"), Layer::line("M5 18.5Q5 16.5 7 16.5H19").width(1.8).cut()]);
/// Book, smart.
pub const BOOK_SPARKLE: Icon = Icon::layers("Book, smart", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Book, with a star.
pub const BOOK_STAR: Icon = Icon::layers("Book, with a star", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Book, upload.
pub const BOOK_UPLOAD: Icon = Icon::layers("Book, upload", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Book, person.
pub const BOOK_USER: Icon = Icon::layers("Book, person", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L13.42 2.5Q14.26 2.5 14.26 3.34L14.26 15.94Q14.26 16.78 13.42 16.78L4.18 16.78Q2.5 16.78 2.5 15.1L2.5 4.18ZM2.5 15.1Q2.5 13.42 4.18 13.42L14.26 13.42"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Bookmark.
pub const BOOKMARK: Icon = Icon::line("Bookmark", "M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z");
/// Bookmark, problem.
pub const BOOKMARK_ALERT: Icon = Icon::layers("Bookmark, problem", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Bookmark, fast.
pub const BOOKMARK_BOLT: Icon = Icon::layers("Bookmark, fast", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Bookmark, done.
pub const BOOKMARK_CHECK: Icon = Icon::layers("Bookmark, done", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Bookmark, later.
pub const BOOKMARK_CLOCK: Icon = Icon::layers("Bookmark, later", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Bookmark, discard.
pub const BOOKMARK_CLOSE: Icon = Icon::layers("Bookmark, discard", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Bookmark, download.
pub const BOOKMARK_DOWNLOAD: Icon = Icon::layers("Bookmark, download", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Bookmark, edit.
pub const BOOKMARK_EDIT: Icon = Icon::layers("Bookmark, edit", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Bookmark, settings.
pub const BOOKMARK_GEAR: Icon = Icon::layers("Bookmark, settings", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Bookmark, favorite.
pub const BOOKMARK_HEART: Icon = Icon::layers("Bookmark, favorite", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Bookmark, help.
pub const BOOKMARK_HELP: Icon = Icon::layers("Bookmark, help", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Bookmark, link.
pub const BOOKMARK_LINK: Icon = Icon::layers("Bookmark, link", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Bookmark, locked.
pub const BOOKMARK_LOCK: Icon = Icon::layers("Bookmark, locked", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Bookmark, remove.
pub const BOOKMARK_MINUS: Icon = Icon::layers("Bookmark, remove", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Bookmark, off.
pub const BOOKMARK_OFF: Icon = Icon::layers("Bookmark, off", &[Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Bookmark, add.
pub const BOOKMARK_PLUS: Icon = Icon::layers("Bookmark, add", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Bookmark, refresh.
pub const BOOKMARK_REFRESH: Icon = Icon::layers("Bookmark, refresh", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Bookmark, search.
pub const BOOKMARK_SEARCH: Icon = Icon::layers("Bookmark, search", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Bookmark, share.
pub const BOOKMARK_SHARE: Icon = Icon::layers("Bookmark, share", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Bookmark, filled.
pub const BOOKMARK_SOLID: Icon = Icon::layers("Bookmark, filled", &[Layer::solid("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z"), Layer::line("M7.5 3.5L16.5 3.5Q18 3.5 18 5L18 19.3C18 20.01 17.61 20.21 17.04 19.78L12.96 16.72Q12 16 11.04 16.72L6.96 19.78C6.39 20.21 6 20.01 6 19.3L6 5Q6 3.5 7.5 3.5Z")]);
/// Bookmark, smart.
pub const BOOKMARK_SPARKLE: Icon = Icon::layers("Bookmark, smart", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Bookmark, with a star.
pub const BOOKMARK_STAR: Icon = Icon::layers("Bookmark, with a star", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Bookmark, upload.
pub const BOOKMARK_UPLOAD: Icon = Icon::layers("Bookmark, upload", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Bookmark, person.
pub const BOOKMARK_USER: Icon = Icon::layers("Bookmark, person", &[Layer::line("M3.76 2.5L11.32 2.5Q12.58 2.5 12.58 3.76L12.58 15.77C12.58 16.37 12.25 16.54 11.77 16.18L8.35 13.6Q7.54 13 6.73 13.6L3.31 16.18C2.83 16.54 2.5 16.37 2.5 15.77L2.5 3.76Q2.5 2.5 3.76 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Bookshelf.
pub const BOOKSHELF: Icon = Icon::line("Bookshelf", "M6 3.5H18Q20 3.5 20 5.5V18.5Q20 20.5 18 20.5H6Q4 20.5 4 18.5V5.5Q4 3.5 6 3.5ZM4 12H20M8.4 7V12M12 7V12M12.4 15.3V20.5M15.9 15.3V20.5");
/// Bookshelf, filled.
pub const BOOKSHELF_SOLID: Icon = Icon::layers("Bookshelf, filled", &[Layer::solid("M6 3.5H18Q20 3.5 20 5.5V18.5Q20 20.5 18 20.5H6Q4 20.5 4 18.5V5.5Q4 3.5 6 3.5Z"), Layer::line("M6 3.5H18Q20 3.5 20 5.5V18.5Q20 20.5 18 20.5H6Q4 20.5 4 18.5V5.5Q4 3.5 6 3.5Z"), Layer::line("M4 12H20M8.4 7V12M12 7V12M12.4 15.3V20.5M15.9 15.3V20.5").width(1.8).cut()]);
/// Bottle.
pub const BOTTLE: Icon = Icon::line("Bottle", "M10.8 3L13.2 3Q14 3 14 3.8L14 6.7Q14 7.5 14.46 8.15L16.04 10.35Q16.5 11 16.5 11.8L16.5 19.5Q16.5 21 15 21L9 21Q7.5 21 7.5 19.5L7.5 11.8Q7.5 11 7.96 10.35L9.54 8.15Q10 7.5 10 6.7L10 3.8Q10 3 10.8 3ZM7.5 14H16.5");
/// Bottle, filled.
pub const BOTTLE_SOLID: Icon = Icon::layers("Bottle, filled", &[Layer::solid("M10.8 3L13.2 3Q14 3 14 3.8L14 6.7Q14 7.5 14.46 8.15L16.04 10.35Q16.5 11 16.5 11.8L16.5 19.5Q16.5 21 15 21L9 21Q7.5 21 7.5 19.5L7.5 11.8Q7.5 11 7.96 10.35L9.54 8.15Q10 7.5 10 6.7L10 3.8Q10 3 10.8 3Z"), Layer::line("M10.8 3L13.2 3Q14 3 14 3.8L14 6.7Q14 7.5 14.46 8.15L16.04 10.35Q16.5 11 16.5 11.8L16.5 19.5Q16.5 21 15 21L9 21Q7.5 21 7.5 19.5L7.5 11.8Q7.5 11 7.96 10.35L9.54 8.15Q10 7.5 10 6.7L10 3.8Q10 3 10.8 3Z"), Layer::line("M7.5 14H16.5").width(1.8).cut()]);
/// Bowling.
pub const BOWLING: Icon = Icon::line("Bowling", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12.7 7.5H12.8M16.3 8.7H16.4M13.2 11.3H13.3");
/// Bowling, filled.
pub const BOWLING_SOLID: Icon = Icon::layers("Bowling, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12.7 7.5H12.8M16.3 8.7H16.4M13.2 11.3H13.3").width(1.8).cut()]);
/// Braces.
pub const BRACES: Icon = Icon::line("Braces", "M9 3.5Q6 3.5 6 6.5V9.5Q6 12 3.5 12Q6 12 6 14.5V17.5Q6 20.5 9 20.5M15 3.5Q18 3.5 18 6.5V9.5Q18 12 20.5 12Q18 12 18 14.5V17.5Q18 20.5 15 20.5");
/// Brackets.
pub const BRACKETS: Icon = Icon::line("Brackets", "M8.5 4H5V20H8.5M15.5 4H19V20H15.5");
/// Brain.
pub const BRAIN: Icon = Icon::line("Brain", "M12 5.4A2.75 2.75 0 1 1 16.67 7.33A2.75 2.75 0 1 1 18.6 12A2.75 2.75 0 1 1 16.67 16.67A2.75 2.75 0 1 1 12 18.6A2.75 2.75 0 1 1 7.33 16.67A2.75 2.75 0 1 1 5.4 12A2.75 2.75 0 1 1 7.33 7.33A2.75 2.75 0 1 1 12 5.4ZM12 5.4V18.6M8 9.7Q9 11.3 8 12.9M16 9.7Q15 11.3 16 12.9");
/// Brain, filled.
pub const BRAIN_SOLID: Icon = Icon::layers("Brain, filled", &[Layer::solid("M12 5.4A2.75 2.75 0 1 1 16.67 7.33A2.75 2.75 0 1 1 18.6 12A2.75 2.75 0 1 1 16.67 16.67A2.75 2.75 0 1 1 12 18.6A2.75 2.75 0 1 1 7.33 16.67A2.75 2.75 0 1 1 5.4 12A2.75 2.75 0 1 1 7.33 7.33A2.75 2.75 0 1 1 12 5.4Z"), Layer::line("M12 5.4A2.75 2.75 0 1 1 16.67 7.33A2.75 2.75 0 1 1 18.6 12A2.75 2.75 0 1 1 16.67 16.67A2.75 2.75 0 1 1 12 18.6A2.75 2.75 0 1 1 7.33 16.67A2.75 2.75 0 1 1 5.4 12A2.75 2.75 0 1 1 7.33 7.33A2.75 2.75 0 1 1 12 5.4Z"), Layer::line("M12 5.4V18.6M8 9.7Q9 11.3 8 12.9M16 9.7Q15 11.3 16 12.9").width(1.8).cut()]);
/// Bread.
pub const BREAD: Icon = Icon::line("Bread", "M7 4.5H17C19.2 4.5 20.7 5.9 20.7 7.8C20.7 9.3 19.9 10.4 18.7 10.9V18Q18.7 19.5 17.2 19.5H6.8Q5.3 19.5 5.3 18V10.9C4.1 10.4 3.3 9.3 3.3 7.8C3.3 5.9 4.8 4.5 7 4.5ZM9.8 10.3V14.3M14.2 10.3V14.3");
/// Bread, filled.
pub const BREAD_SOLID: Icon = Icon::layers("Bread, filled", &[Layer::solid("M7 4.5H17C19.2 4.5 20.7 5.9 20.7 7.8C20.7 9.3 19.9 10.4 18.7 10.9V18Q18.7 19.5 17.2 19.5H6.8Q5.3 19.5 5.3 18V10.9C4.1 10.4 3.3 9.3 3.3 7.8C3.3 5.9 4.8 4.5 7 4.5Z"), Layer::line("M7 4.5H17C19.2 4.5 20.7 5.9 20.7 7.8C20.7 9.3 19.9 10.4 18.7 10.9V18Q18.7 19.5 17.2 19.5H6.8Q5.3 19.5 5.3 18V10.9C4.1 10.4 3.3 9.3 3.3 7.8C3.3 5.9 4.8 4.5 7 4.5Z"), Layer::line("M9.8 10.3V14.3M14.2 10.3V14.3").width(1.8).cut()]);
/// Bridge.
pub const BRIDGE: Icon = Icon::line("Bridge", "M3 16.5H21M7 20V6M17 20V6M7 7Q12 16.5 17 7M3 12.5Q6.3 11.5 7 7M21 12.5Q17.7 11.5 17 7");
/// Work.
pub const BRIEFCASE: Icon = Icon::line("Work", "M5 7.5H19Q21 7.5 21 9.5V18Q21 20 19 20H5Q3 20 3 18V9.5Q3 7.5 5 7.5ZM8.5 7.5V5.5Q8.5 4 10 4H14Q15.5 4 15.5 5.5V7.5M3 13H21");
/// Work, problem.
pub const BRIEFCASE_ALERT: Icon = Icon::layers("Work, problem", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Work, fast.
pub const BRIEFCASE_BOLT: Icon = Icon::layers("Work, fast", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Work, done.
pub const BRIEFCASE_CHECK: Icon = Icon::layers("Work, done", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Work, later.
pub const BRIEFCASE_CLOCK: Icon = Icon::layers("Work, later", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Work, discard.
pub const BRIEFCASE_CLOSE: Icon = Icon::layers("Work, discard", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Work, download.
pub const BRIEFCASE_DOWNLOAD: Icon = Icon::layers("Work, download", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Work, edit.
pub const BRIEFCASE_EDIT: Icon = Icon::layers("Work, edit", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Work, settings.
pub const BRIEFCASE_GEAR: Icon = Icon::layers("Work, settings", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Work, favorite.
pub const BRIEFCASE_HEART: Icon = Icon::layers("Work, favorite", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Work, help.
pub const BRIEFCASE_HELP: Icon = Icon::layers("Work, help", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Work, link.
pub const BRIEFCASE_LINK: Icon = Icon::layers("Work, link", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Work, locked.
pub const BRIEFCASE_LOCK: Icon = Icon::layers("Work, locked", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Work, remove.
pub const BRIEFCASE_MINUS: Icon = Icon::layers("Work, remove", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Work, add.
pub const BRIEFCASE_PLUS: Icon = Icon::layers("Work, add", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Work, refresh.
pub const BRIEFCASE_REFRESH: Icon = Icon::layers("Work, refresh", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Work, search.
pub const BRIEFCASE_SEARCH: Icon = Icon::layers("Work, search", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Work, share.
pub const BRIEFCASE_SHARE: Icon = Icon::layers("Work, share", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Work, filled.
pub const BRIEFCASE_SOLID: Icon = Icon::layers("Work, filled", &[Layer::solid("M5 7.5H19Q21 7.5 21 9.5V18Q21 20 19 20H5Q3 20 3 18V9.5Q3 7.5 5 7.5Z"), Layer::line("M5 7.5H19Q21 7.5 21 9.5V18Q21 20 19 20H5Q3 20 3 18V9.5Q3 7.5 5 7.5Z"), Layer::line("M3 13H21").width(1.8).cut(), Layer::line("M8.5 7.5V5.5Q8.5 4 10 4H14Q15.5 4 15.5 5.5V7.5")]);
/// Work, smart.
pub const BRIEFCASE_SPARKLE: Icon = Icon::layers("Work, smart", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Work, with a star.
pub const BRIEFCASE_STAR: Icon = Icon::layers("Work, with a star", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Work, upload.
pub const BRIEFCASE_UPLOAD: Icon = Icon::layers("Work, upload", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Work, person.
pub const BRIEFCASE_USER: Icon = Icon::layers("Work, person", &[Layer::line("M4.18 5.44L15.94 5.44Q17.62 5.44 17.62 7.12L17.62 14.26Q17.62 15.94 15.94 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 7.12Q2.5 5.44 4.18 5.44ZM7.12 5.44L7.12 3.76Q7.12 2.5 8.38 2.5L11.74 2.5Q13 2.5 13 3.76L13 5.44M2.5 10.06L17.62 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Broadcast.
pub const BROADCAST: Icon = Icon::line("Broadcast", "M10.3 12A1.7 1.7 0 1 0 13.7 12A1.7 1.7 0 1 0 10.3 12ZM8.2 15.8A5.4 5.4 0 0 1 8.2 8.2M15.8 8.2A5.4 5.4 0 0 1 15.8 15.8M5.3 18.7A9.5 9.5 0 0 1 5.3 5.3M18.7 5.3A9.5 9.5 0 0 1 18.7 18.7");
/// Broadcast, filled.
pub const BROADCAST_SOLID: Icon = Icon::layers("Broadcast, filled", &[Layer::solid("M10.3 12A1.7 1.7 0 1 0 13.7 12A1.7 1.7 0 1 0 10.3 12Z"), Layer::line("M10.3 12A1.7 1.7 0 1 0 13.7 12A1.7 1.7 0 1 0 10.3 12Z"), Layer::line("M8.2 15.8A5.4 5.4 0 0 1 8.2 8.2M15.8 8.2A5.4 5.4 0 0 1 15.8 15.8M5.3 18.7A9.5 9.5 0 0 1 5.3 5.3M18.7 5.3A9.5 9.5 0 0 1 18.7 18.7")]);
/// Broom.
pub const BROOM: Icon = Icon::line("Broom", "M9.3 12.5H14.7L17.5 20.5H6.5ZM10.5 16.7V20.5M13.5 16.7V20.5M12 12.5V3.2");
/// Broom, filled.
pub const BROOM_SOLID: Icon = Icon::layers("Broom, filled", &[Layer::solid("M9.3 12.5H14.7L17.5 20.5H6.5Z"), Layer::line("M9.3 12.5H14.7L17.5 20.5H6.5Z"), Layer::line("M10.5 16.7V20.5M13.5 16.7V20.5").width(1.8).cut(), Layer::line("M12 12.5V3.2")]);
/// Brush.
pub const BRUSH: Icon = Icon::line("Brush", "M19.38 4.1Q13.68 6.69 9.9 11.5Q9.3 12.3 10.01 13.01L11.29 14.29Q12 15 12.78 14.37Q17.51 10.43 19.93 4.63C20.12 4.16 19.85 3.9 19.38 4.1ZM7.5 13.56Q5 13.95 5 17Q5 18.59 3.86 19.55C3.55 19.76 3.62 20.06 3.99 20.11Q10.22 20.85 10.75 16.8Q10.8 16 10.23 15.43L8.87 14.07Q8.3 13.5 7.5 13.56Z");
/// Brush, filled.
pub const BRUSH_SOLID: Icon = Icon::layers("Brush, filled", &[Layer::solid("M19.38 4.1Q13.68 6.69 9.9 11.5Q9.3 12.3 10.01 13.01L11.29 14.29Q12 15 12.78 14.37Q17.51 10.43 19.93 4.63C20.12 4.16 19.85 3.9 19.38 4.1ZM7.5 13.56Q5 13.95 5 17Q5 18.59 3.86 19.55C3.55 19.76 3.62 20.06 3.99 20.11Q10.22 20.85 10.75 16.8Q10.8 16 10.23 15.43L8.87 14.07Q8.3 13.5 7.5 13.56Z"), Layer::line("M19.38 4.1Q13.68 6.69 9.9 11.5Q9.3 12.3 10.01 13.01L11.29 14.29Q12 15 12.78 14.37Q17.51 10.43 19.93 4.63C20.12 4.16 19.85 3.9 19.38 4.1ZM7.5 13.56Q5 13.95 5 17Q5 18.59 3.86 19.55C3.55 19.76 3.62 20.06 3.99 20.11Q10.22 20.85 10.75 16.8Q10.8 16 10.23 15.43L8.87 14.07Q8.3 13.5 7.5 13.56Z")]);
/// Bucket.
pub const BUCKET: Icon = Icon::line("Bucket", "M5 8.5H19L17.4 19.2Q17.2 20.7 15.7 20.7H8.3Q6.8 20.7 6.6 19.2ZM5 8.5Q5 3.4 12 3.4T19 8.5");
/// Bucket, filled.
pub const BUCKET_SOLID: Icon = Icon::layers("Bucket, filled", &[Layer::solid("M5 8.5H19L17.4 19.2Q17.2 20.7 15.7 20.7H8.3Q6.8 20.7 6.6 19.2Z"), Layer::line("M5 8.5H19L17.4 19.2Q17.2 20.7 15.7 20.7H8.3Q6.8 20.7 6.6 19.2Z"), Layer::line("M5 8.5Q5 3.4 12 3.4T19 8.5")]);
/// Bug.
pub const BUG: Icon = Icon::line("Bug", "M8.5 8.5A3.5 3.5 0 0 1 15.5 8.5M8 8.5H16Q17.5 8.5 17.5 10V14.5A5.5 5.5 0 0 1 6.5 14.5V10Q6.5 8.5 8 8.5ZM12 12.5V20M6.5 13.5H3M17.5 13.5H21M6.7 10.5L4 7.5M17.3 10.5L20 7.5M7.5 17.5L4.5 20.5M16.5 17.5L19.5 20.5");
/// Bug, filled.
pub const BUG_SOLID: Icon = Icon::layers("Bug, filled", &[Layer::solid("M8 8.5H16Q17.5 8.5 17.5 10V14.5A5.5 5.5 0 0 1 6.5 14.5V10Q6.5 8.5 8 8.5Z"), Layer::line("M8 8.5H16Q17.5 8.5 17.5 10V14.5A5.5 5.5 0 0 1 6.5 14.5V10Q6.5 8.5 8 8.5Z"), Layer::line("M12 12.5V20").width(1.8).cut(), Layer::line("M8.5 8.5A3.5 3.5 0 0 1 15.5 8.5M6.5 13.5H3M17.5 13.5H21M6.7 10.5L4 7.5M17.3 10.5L20 7.5M7.5 17.5L4.5 20.5M16.5 17.5L19.5 20.5")]);
/// Building.
pub const BUILDING: Icon = Icon::line("Building", "M7.3 3H16.7Q18.5 3 18.5 4.8V19.2Q18.5 21 16.7 21H7.3Q5.5 21 5.5 19.2V4.8Q5.5 3 7.3 3ZM9.5 7.3H9.6M14.5 7.3H14.6M9.5 11.3H9.6M14.5 11.3H14.6M10 20.5V16H14V20.5");
/// Building, filled.
pub const BUILDING_SOLID: Icon = Icon::layers("Building, filled", &[Layer::solid("M7.3 3H16.7Q18.5 3 18.5 4.8V19.2Q18.5 21 16.7 21H7.3Q5.5 21 5.5 19.2V4.8Q5.5 3 7.3 3Z"), Layer::line("M7.3 3H16.7Q18.5 3 18.5 4.8V19.2Q18.5 21 16.7 21H7.3Q5.5 21 5.5 19.2V4.8Q5.5 3 7.3 3Z"), Layer::line("M9.5 7.3H9.6M14.5 7.3H14.6M9.5 11.3H9.6M14.5 11.3H14.6M10 20.5V16H14V20.5").width(1.8).cut()]);
/// Burger.
pub const BURGER: Icon = Icon::line("Burger", "M4 10.5C4 6.8 7.5 4 12 4C16.5 4 20 6.8 20 10.5Q20 11 19.5 11H4.5Q4 11 4 10.5ZM4 17.3H20V17.8Q20 20.3 17.5 20.3H6.5Q4 20.3 4 17.8ZM3.3 14.2H20.7");
/// Burger, filled.
pub const BURGER_SOLID: Icon = Icon::layers("Burger, filled", &[Layer::solid("M4 10.5C4 6.8 7.5 4 12 4C16.5 4 20 6.8 20 10.5Q20 11 19.5 11H4.5Q4 11 4 10.5ZM4 17.3H20V17.8Q20 20.3 17.5 20.3H6.5Q4 20.3 4 17.8Z"), Layer::line("M4 10.5C4 6.8 7.5 4 12 4C16.5 4 20 6.8 20 10.5Q20 11 19.5 11H4.5Q4 11 4 10.5ZM4 17.3H20V17.8Q20 20.3 17.5 20.3H6.5Q4 20.3 4 17.8Z"), Layer::line("M3.3 14.2H20.7")]);
/// Bus.
pub const BUS: Icon = Icon::line("Bus", "M7 3.5H17Q19.5 3.5 19.5 6V15.5Q19.5 18 17 18H7Q4.5 18 4.5 15.5V6Q4.5 3.5 7 3.5ZM4.5 11.5H19.5M8 15H8.1M16 15H16.1M7.5 18V20.5M16.5 18V20.5");
/// Bus, filled.
pub const BUS_SOLID: Icon = Icon::layers("Bus, filled", &[Layer::solid("M7 3.5H17Q19.5 3.5 19.5 6V15.5Q19.5 18 17 18H7Q4.5 18 4.5 15.5V6Q4.5 3.5 7 3.5Z"), Layer::line("M7 3.5H17Q19.5 3.5 19.5 6V15.5Q19.5 18 17 18H7Q4.5 18 4.5 15.5V6Q4.5 3.5 7 3.5Z"), Layer::line("M4.5 11.5H19.5M8 15H8.1M16 15H16.1").width(1.8).cut(), Layer::line("M7.5 18V20.5M16.5 18V20.5")]);
/// Butterfly.
pub const BUTTERFLY: Icon = Icon::line("Butterfly", "M12 8C10.5 5 7.5 3.6 4.8 4C2.7 4.4 3 9.5 5.5 11.7C4 13 4.3 17.8 7 19C9.5 19.8 11.6 17 12 14.5C12.4 17 14.5 19.8 17 19C19.7 17.8 20 13 18.5 11.7C21 9.5 21.3 4.4 19.2 4C16.5 3.6 13.5 5 12 8ZM12 8V14.5");
/// Butterfly, filled.
pub const BUTTERFLY_SOLID: Icon = Icon::layers("Butterfly, filled", &[Layer::solid("M12 8C10.5 5 7.5 3.6 4.8 4C2.7 4.4 3 9.5 5.5 11.7C4 13 4.3 17.8 7 19C9.5 19.8 11.6 17 12 14.5C12.4 17 14.5 19.8 17 19C19.7 17.8 20 13 18.5 11.7C21 9.5 21.3 4.4 19.2 4C16.5 3.6 13.5 5 12 8Z"), Layer::line("M12 8C10.5 5 7.5 3.6 4.8 4C2.7 4.4 3 9.5 5.5 11.7C4 13 4.3 17.8 7 19C9.5 19.8 11.6 17 12 14.5C12.4 17 14.5 19.8 17 19C19.7 17.8 20 13 18.5 11.7C21 9.5 21.3 4.4 19.2 4C16.5 3.6 13.5 5 12 8Z"), Layer::line("M12 8V14.5").width(1.8).cut()]);
/// Cable car.
pub const CABLE_CAR: Icon = Icon::line("Cable car", "M8 10H16Q19 10 19 13V17.5Q19 20.5 16 20.5H8Q5 20.5 5 17.5V13Q5 10 8 10ZM5 15H19M12 10V15M3 6L21 3M12 4.5V10");
/// Cable car, filled.
pub const CABLE_CAR_SOLID: Icon = Icon::layers("Cable car, filled", &[Layer::solid("M8 10H16Q19 10 19 13V17.5Q19 20.5 16 20.5H8Q5 20.5 5 17.5V13Q5 10 8 10Z"), Layer::line("M8 10H16Q19 10 19 13V17.5Q19 20.5 16 20.5H8Q5 20.5 5 17.5V13Q5 10 8 10Z"), Layer::line("M5 15H19M12 10V15").width(1.8).cut(), Layer::line("M3 6L21 3M12 4.5V10")]);
/// Cactus.
pub const CACTUS: Icon = Icon::line("Cactus", "M9.7 20.5V5.5A2.3 2.3 0 0 1 14.3 5.5V20.5ZM9.7 14.5H8Q5.3 14.5 5.3 11.8V9M14.3 12.5H16Q18.7 12.5 18.7 9.8V7M6 20.5H18");
/// Cactus, filled.
pub const CACTUS_SOLID: Icon = Icon::layers("Cactus, filled", &[Layer::solid("M9.7 20.5V5.5A2.3 2.3 0 0 1 14.3 5.5V20.5Z"), Layer::line("M9.7 20.5V5.5A2.3 2.3 0 0 1 14.3 5.5V20.5Z"), Layer::line("M9.7 14.5H8Q5.3 14.5 5.3 11.8V9M14.3 12.5H16Q18.7 12.5 18.7 9.8V7M6 20.5H18")]);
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
pub const CALENDAR_ALERT: Icon = Icon::layers("Calendar, problem", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Calendar, fast.
pub const CALENDAR_BOLT: Icon = Icon::layers("Calendar, fast", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Calendar, done.
pub const CALENDAR_CHECK: Icon = Icon::layers("Calendar, done", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Calendar, later.
pub const CALENDAR_CLOCK: Icon = Icon::layers("Calendar, later", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Calendar, discard.
pub const CALENDAR_CLOSE: Icon = Icon::layers("Calendar, discard", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Month.
pub const CALENDAR_DAYS: Icon = Icon::line("Month", "M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5M8 13.7H8.1M12 13.7H12.1M16 13.7H16.1M8 17H8.1M12 17H12.1M16 17H16.1");
/// Month, filled.
pub const CALENDAR_DAYS_SOLID: Icon = Icon::layers("Month, filled", &[Layer::solid("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M3 10H21M8 13.7H8.1M12 13.7H12.1M16 13.7H16.1M8 17H8.1M12 17H12.1M16 17H16.1").width(1.8).cut(), Layer::line("M8 3V6.5M16 3V6.5").width(4.6).cut(), Layer::line("M8 3V6.5M16 3V6.5")]);
/// Calendar, download.
pub const CALENDAR_DOWNLOAD: Icon = Icon::layers("Calendar, download", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Calendar, edit.
pub const CALENDAR_EDIT: Icon = Icon::layers("Calendar, edit", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Calendar, settings.
pub const CALENDAR_GEAR: Icon = Icon::layers("Calendar, settings", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Calendar, favorite.
pub const CALENDAR_HEART: Icon = Icon::layers("Calendar, favorite", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Calendar, help.
pub const CALENDAR_HELP: Icon = Icon::layers("Calendar, help", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Calendar, link.
pub const CALENDAR_LINK: Icon = Icon::layers("Calendar, link", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Calendar, locked.
pub const CALENDAR_LOCK: Icon = Icon::layers("Calendar, locked", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Calendar, remove.
pub const CALENDAR_MINUS: Icon = Icon::layers("Calendar, remove", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Calendar, off.
pub const CALENDAR_OFF: Icon = Icon::layers("Calendar, off", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M8 3V6.5M16 3V6.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Calendar, add.
pub const CALENDAR_PLUS: Icon = Icon::layers("Calendar, add", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Calendar, refresh.
pub const CALENDAR_REFRESH: Icon = Icon::layers("Calendar, refresh", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Calendar, search.
pub const CALENDAR_SEARCH: Icon = Icon::layers("Calendar, search", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Calendar, share.
pub const CALENDAR_SHARE: Icon = Icon::layers("Calendar, share", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Calendar, filled.
pub const CALENDAR_SOLID: Icon = Icon::layers("Calendar, filled", &[Layer::solid("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M3 10H21").width(1.8).cut(), Layer::line("M8 3V6.5M16 3V6.5").width(4.6).cut(), Layer::line("M8 3V6.5M16 3V6.5")]);
/// Calendar, smart.
pub const CALENDAR_SPARKLE: Icon = Icon::layers("Calendar, smart", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Calendar, with a star.
pub const CALENDAR_STAR: Icon = Icon::layers("Calendar, with a star", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Calendar, upload.
pub const CALENDAR_UPLOAD: Icon = Icon::layers("Calendar, upload", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Calendar, person.
pub const CALENDAR_USER: Icon = Icon::layers("Calendar, person", &[Layer::line("M4.6 4.18L15.52 4.18Q17.62 4.18 17.62 6.28L17.62 15.1Q17.62 17.2 15.52 17.2L4.6 17.2Q2.5 17.2 2.5 15.1L2.5 6.28Q2.5 4.18 4.6 4.18ZM2.5 8.38L17.62 8.38M6.7 2.5L6.7 5.44M13.42 2.5L13.42 5.44"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Week.
pub const CALENDAR_WEEK: Icon = Icon::line("Week", "M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5ZM3 10H21M7.5 15.3H16.5M8 3V6.5M16 3V6.5");
/// Week, filled.
pub const CALENDAR_WEEK_SOLID: Icon = Icon::layers("Week, filled", &[Layer::solid("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M5.5 5H18.5Q21 5 21 7.5V18Q21 20.5 18.5 20.5H5.5Q3 20.5 3 18V7.5Q3 5 5.5 5Z"), Layer::line("M3 10H21M7.5 15.3H16.5").width(1.8).cut(), Layer::line("M8 3V6.5M16 3V6.5").width(4.6).cut(), Layer::line("M8 3V6.5M16 3V6.5")]);
/// Camera.
pub const CAMERA: Icon = Icon::line("Camera", "M8.5 5.5L9.7 3.8H14.3L15.5 5.5H19Q21.5 5.5 21.5 8V17Q21.5 19.5 19 19.5H5Q2.5 19.5 2.5 17V8Q2.5 5.5 5 5.5ZM8 12.5A4 4 0 1 0 16 12.5A4 4 0 1 0 8 12.5Z");
/// Camera, off.
pub const CAMERA_OFF: Icon = Icon::layers("Camera, off", &[Layer::line("M8.5 5.5L9.7 3.8H14.3L15.5 5.5H19Q21.5 5.5 21.5 8V17Q21.5 19.5 19 19.5H5Q2.5 19.5 2.5 17V8Q2.5 5.5 5 5.5ZM8 12.5A4 4 0 1 0 16 12.5A4 4 0 1 0 8 12.5Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Camera, filled.
pub const CAMERA_SOLID: Icon = Icon::layers("Camera, filled", &[Layer::solid("M8.5 5.5L9.7 3.8H14.3L15.5 5.5H19Q21.5 5.5 21.5 8V17Q21.5 19.5 19 19.5H5Q2.5 19.5 2.5 17V8Q2.5 5.5 5 5.5Z"), Layer::line("M8.5 5.5L9.7 3.8H14.3L15.5 5.5H19Q21.5 5.5 21.5 8V17Q21.5 19.5 19 19.5H5Q2.5 19.5 2.5 17V8Q2.5 5.5 5 5.5Z"), Layer::line("M8 12.5A4 4 0 1 0 16 12.5A4 4 0 1 0 8 12.5Z").width(1.8).cut()]);
/// Campfire.
pub const CAMPFIRE: Icon = Icon::line("Campfire", "M12 3.2C12.5 6 16.7 7.4 16.7 11.2C16.7 13.7 14.6 15.3 12 15.3C9.4 15.3 7.3 13.7 7.3 11.2C7.3 9.6 8.3 8.4 9.2 7.7C10 8.5 11.7 6.7 12 3.2ZM4.5 17.4L19.5 21M19.5 17.4L4.5 21");
/// Campfire, filled.
pub const CAMPFIRE_SOLID: Icon = Icon::layers("Campfire, filled", &[Layer::solid("M12 3.2C12.5 6 16.7 7.4 16.7 11.2C16.7 13.7 14.6 15.3 12 15.3C9.4 15.3 7.3 13.7 7.3 11.2C7.3 9.6 8.3 8.4 9.2 7.7C10 8.5 11.7 6.7 12 3.2Z"), Layer::line("M12 3.2C12.5 6 16.7 7.4 16.7 11.2C16.7 13.7 14.6 15.3 12 15.3C9.4 15.3 7.3 13.7 7.3 11.2C7.3 9.6 8.3 8.4 9.2 7.7C10 8.5 11.7 6.7 12 3.2Z"), Layer::line("M4.5 17.4L19.5 21M19.5 17.4L4.5 21")]);
/// Candle.
pub const CANDLE: Icon = Icon::line("Candle", "M9.8 12H14.2Q15.7 12 15.7 13.5V19.3Q15.7 20.8 14.2 20.8H9.8Q8.3 20.8 8.3 19.3V13.5Q8.3 12 9.8 12ZM12 12V9.7M12 3C10.5 4.9 9.8 5.8 9.8 7A2.2 2.2 0 0 0 14.2 7C14.2 5.8 13.5 4.9 12 3Z");
/// Candle, filled.
pub const CANDLE_SOLID: Icon = Icon::layers("Candle, filled", &[Layer::solid("M9.8 12H14.2Q15.7 12 15.7 13.5V19.3Q15.7 20.8 14.2 20.8H9.8Q8.3 20.8 8.3 19.3V13.5Q8.3 12 9.8 12Z"), Layer::line("M9.8 12H14.2Q15.7 12 15.7 13.5V19.3Q15.7 20.8 14.2 20.8H9.8Q8.3 20.8 8.3 19.3V13.5Q8.3 12 9.8 12Z"), Layer::line("M12 12V9.7M12 3C10.5 4.9 9.8 5.8 9.8 7A2.2 2.2 0 0 0 14.2 7C14.2 5.8 13.5 4.9 12 3Z")]);
/// Prices.
pub const CANDLES: Icon = Icon::line("Prices", "M6 7H8Q9 7 9 8V13Q9 14 8 14H6Q5 14 5 13V8Q5 7 6 7ZM7 3.5V7M7 14V18M16 9H18Q19 9 19 10V15Q19 16 18 16H16Q15 16 15 15V10Q15 9 16 9ZM17 5.5V9M17 16V20.5");
/// Prices, filled.
pub const CANDLES_SOLID: Icon = Icon::layers("Prices, filled", &[Layer::solid("M6 7H8Q9 7 9 8V13Q9 14 8 14H6Q5 14 5 13V8Q5 7 6 7ZM16 9H18Q19 9 19 10V15Q19 16 18 16H16Q15 16 15 15V10Q15 9 16 9Z"), Layer::line("M6 7H8Q9 7 9 8V13Q9 14 8 14H6Q5 14 5 13V8Q5 7 6 7ZM16 9H18Q19 9 19 10V15Q19 16 18 16H16Q15 16 15 15V10Q15 9 16 9Z"), Layer::line("M7 3.5V7M7 14V18M17 5.5V9M17 16V20.5")]);
/// Candy.
pub const CANDY: Icon = Icon::line("Candy", "M7.8 12A4.2 4.2 0 1 0 16.2 12A4.2 4.2 0 1 0 7.8 12ZM8.1 10.6L3.7 7.5V16.5L8.1 13.4M15.9 10.6L20.3 7.5V16.5L15.9 13.4");
/// Candy, filled.
pub const CANDY_SOLID: Icon = Icon::layers("Candy, filled", &[Layer::solid("M7.8 12A4.2 4.2 0 1 0 16.2 12A4.2 4.2 0 1 0 7.8 12Z"), Layer::line("M7.8 12A4.2 4.2 0 1 0 16.2 12A4.2 4.2 0 1 0 7.8 12Z"), Layer::line("M8.1 10.6L3.7 7.5V16.5L8.1 13.4M15.9 10.6L20.3 7.5V16.5L15.9 13.4")]);
/// Cap.
pub const CAP: Icon = Icon::line("Cap", "M3.3 16.5V13.7C3.3 9.7 6.3 6.7 10 6.7C13.8 6.7 16.6 9.4 16.7 13.2H18.3Q20.8 13.2 20.8 15.5Q20.8 16.5 19.8 16.5ZM9.3 16.5Q10.3 13.2 16.7 13.2");
/// Cap, filled.
pub const CAP_SOLID: Icon = Icon::layers("Cap, filled", &[Layer::solid("M3.3 16.5V13.7C3.3 9.7 6.3 6.7 10 6.7C13.8 6.7 16.6 9.4 16.7 13.2H18.3Q20.8 13.2 20.8 15.5Q20.8 16.5 19.8 16.5Z"), Layer::line("M3.3 16.5V13.7C3.3 9.7 6.3 6.7 10 6.7C13.8 6.7 16.6 9.4 16.7 13.2H18.3Q20.8 13.2 20.8 15.5Q20.8 16.5 19.8 16.5Z"), Layer::line("M9.3 16.5Q10.3 13.2 16.7 13.2").width(1.8).cut()]);
/// Capital letters.
pub const CAPS_LOCK: Icon = Icon::line("Capital letters", "M12.85 3.85L20.15 11.15C20.58 11.58 20.41 12 19.8 12L17.2 12Q16 12 16 13.2L16 16.3Q16 17.5 14.8 17.5L9.2 17.5Q8 17.5 8 16.3L8 13.2Q8 12 6.8 12L4.2 12C3.59 12 3.42 11.58 3.85 11.15L11.15 3.85Q12 3 12.85 3.85ZM8 21H16");
/// Capital letters, filled.
pub const CAPS_LOCK_SOLID: Icon = Icon::layers("Capital letters, filled", &[Layer::solid("M12.85 3.85L20.15 11.15C20.58 11.58 20.41 12 19.8 12L17.2 12Q16 12 16 13.2L16 16.3Q16 17.5 14.8 17.5L9.2 17.5Q8 17.5 8 16.3L8 13.2Q8 12 6.8 12L4.2 12C3.59 12 3.42 11.58 3.85 11.15L11.15 3.85Q12 3 12.85 3.85Z"), Layer::line("M12.85 3.85L20.15 11.15C20.58 11.58 20.41 12 19.8 12L17.2 12Q16 12 16 13.2L16 16.3Q16 17.5 14.8 17.5L9.2 17.5Q8 17.5 8 16.3L8 13.2Q8 12 6.8 12L4.2 12C3.59 12 3.42 11.58 3.85 11.15L11.15 3.85Q12 3 12.85 3.85Z"), Layer::line("M8 21H16")]);
/// Car.
pub const CAR: Icon = Icon::line("Car", "M3 13.5Q3 12 4.2 11.3L4.96 10.95Q5.5 10.7 5.72 10.14L7 6.8Q7.6 5.5 9 5.5L15 5.5Q16.4 5.5 17 6.8L18.28 10.14Q18.5 10.7 19.04 10.95L19.8 11.3Q21 12 21 13.5L21 16.4Q21 17 20.4 17L3.6 17Q3 17 3 16.4L3 13.5ZM7 14H7.1M17 14H17.1M6 10.7H18M5.5 17V19.5M18.5 17V19.5");
/// Car, off.
pub const CAR_OFF: Icon = Icon::layers("Car, off", &[Layer::line("M3 13.5Q3 12 4.2 11.3L4.96 10.95Q5.5 10.7 5.72 10.14L7 6.8Q7.6 5.5 9 5.5L15 5.5Q16.4 5.5 17 6.8L18.28 10.14Q18.5 10.7 19.04 10.95L19.8 11.3Q21 12 21 13.5L21 16.4Q21 17 20.4 17L3.6 17Q3 17 3 16.4L3 13.5ZM7 14H7.1M17 14H17.1M6 10.7H18M5.5 17V19.5M18.5 17V19.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Car, filled.
pub const CAR_SOLID: Icon = Icon::layers("Car, filled", &[Layer::solid("M3 13.5Q3 12 4.2 11.3L4.96 10.95Q5.5 10.7 5.72 10.14L7 6.8Q7.6 5.5 9 5.5L15 5.5Q16.4 5.5 17 6.8L18.28 10.14Q18.5 10.7 19.04 10.95L19.8 11.3Q21 12 21 13.5L21 16.4Q21 17 20.4 17L3.6 17Q3 17 3 16.4L3 13.5Z"), Layer::line("M3 13.5Q3 12 4.2 11.3L4.96 10.95Q5.5 10.7 5.72 10.14L7 6.8Q7.6 5.5 9 5.5L15 5.5Q16.4 5.5 17 6.8L18.28 10.14Q18.5 10.7 19.04 10.95L19.8 11.3Q21 12 21 13.5L21 16.4Q21 17 20.4 17L3.6 17Q3 17 3 16.4L3 13.5Z"), Layer::line("M7 14H7.1M17 14H17.1M6 10.7H18").width(1.8).cut(), Layer::line("M5.5 17V19.5M18.5 17V19.5")]);
/// Carrot.
pub const CARROT: Icon = Icon::line("Carrot", "M14.2 6.6C16.6 7.2 17 8 17.6 9.8C18.3 12 16 14 12.3 16.7L4.6 20.4Q3.3 20.8 3.6 19.4L7.3 11.7C10 8 12 5.9 14.2 6.6ZM10 10.6L12 12.6M7.7 14.5L9.4 16.2M16.6 7.4V3.4M16.6 7.4H20.6M16.6 7.4L20 4");
/// Carrot, filled.
pub const CARROT_SOLID: Icon = Icon::layers("Carrot, filled", &[Layer::solid("M14.2 6.6C16.6 7.2 17 8 17.6 9.8C18.3 12 16 14 12.3 16.7L4.6 20.4Q3.3 20.8 3.6 19.4L7.3 11.7C10 8 12 5.9 14.2 6.6Z"), Layer::line("M14.2 6.6C16.6 7.2 17 8 17.6 9.8C18.3 12 16 14 12.3 16.7L4.6 20.4Q3.3 20.8 3.6 19.4L7.3 11.7C10 8 12 5.9 14.2 6.6Z"), Layer::line("M10 10.6L12 12.6M7.7 14.5L9.4 16.2").width(1.8).cut(), Layer::line("M16.6 7.4V3.4M16.6 7.4H20.6M16.6 7.4L20 4")]);
/// Cart.
pub const CART: Icon = Icon::line("Cart", "M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z");
/// Cart, problem.
pub const CART_ALERT: Icon = Icon::layers("Cart, problem", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Cart, fast.
pub const CART_BOLT: Icon = Icon::layers("Cart, fast", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Cart, done.
pub const CART_CHECK: Icon = Icon::layers("Cart, done", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Cart, later.
pub const CART_CLOCK: Icon = Icon::layers("Cart, later", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Cart, discard.
pub const CART_CLOSE: Icon = Icon::layers("Cart, discard", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Cart, download.
pub const CART_DOWNLOAD: Icon = Icon::layers("Cart, download", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Cart, edit.
pub const CART_EDIT: Icon = Icon::layers("Cart, edit", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Cart, settings.
pub const CART_GEAR: Icon = Icon::layers("Cart, settings", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Cart, help.
pub const CART_HELP: Icon = Icon::layers("Cart, help", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Cart, link.
pub const CART_LINK: Icon = Icon::layers("Cart, link", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Cart, locked.
pub const CART_LOCK: Icon = Icon::layers("Cart, locked", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Cart, remove.
pub const CART_MINUS: Icon = Icon::layers("Cart, remove", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Cart, off.
pub const CART_OFF: Icon = Icon::layers("Cart, off", &[Layer::line("M2.5 3.8L4.2 3.8Q5.2 3.8 5.4 4.8L7.3 14Q7.5 15 8.5 15L17.2 15Q18.2 15 18.5 14L20.07 8.07Q20.3 7.2 19.4 7.2L5.9 7.2M7.6 19.3C7.6 19.91 8.09 20.4 8.7 20.4C9.31 20.4 9.8 19.91 9.8 19.3C9.8 18.69 9.31 18.2 8.7 18.2C8.09 18.2 7.6 18.69 7.6 19.3ZM15.8 19.3C15.8 19.91 16.29 20.4 16.9 20.4C17.51 20.4 18 19.91 18 19.3C18 18.69 17.51 18.2 16.9 18.2C16.29 18.2 15.8 18.69 15.8 19.3Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Cart, add.
pub const CART_PLUS: Icon = Icon::layers("Cart, add", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Cart, refresh.
pub const CART_REFRESH: Icon = Icon::layers("Cart, refresh", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Cart, search.
pub const CART_SEARCH: Icon = Icon::layers("Cart, search", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Cart, share.
pub const CART_SHARE: Icon = Icon::layers("Cart, share", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Cart, smart.
pub const CART_SPARKLE: Icon = Icon::layers("Cart, smart", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Cart, upload.
pub const CART_UPLOAD: Icon = Icon::layers("Cart, upload", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Cart, person.
pub const CART_USER: Icon = Icon::layers("Cart, person", &[Layer::line("M2.5 2.5L3.84 2.5Q4.63 2.5 4.79 3.29L6.29 10.56Q6.45 11.35 7.24 11.35L14.11 11.35Q14.9 11.35 15.14 10.56L16.38 5.87Q16.56 5.19 15.85 5.19L5.19 5.19M6.53 14.75C6.53 15.23 6.92 15.61 7.4 15.61C7.88 15.61 8.27 15.23 8.27 14.75C8.27 14.26 7.88 13.88 7.4 13.88C6.92 13.88 6.53 14.26 6.53 14.75ZM13.01 14.75C13.01 15.23 13.39 15.61 13.88 15.61C14.36 15.61 14.75 15.23 14.75 14.75C14.75 14.26 14.36 13.88 13.88 13.88C13.39 13.88 13.01 14.26 13.01 14.75Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Cassette.
pub const CASSETTE: Icon = Icon::line("Cassette", "M4.7 5.5H19.3Q21.5 5.5 21.5 7.7V16.3Q21.5 18.5 19.3 18.5H4.7Q2.5 18.5 2.5 16.3V7.7Q2.5 5.5 4.7 5.5ZM6.2 11A1.8 1.8 0 1 0 9.8 11A1.8 1.8 0 1 0 6.2 11ZM14.2 11A1.8 1.8 0 1 0 17.8 11A1.8 1.8 0 1 0 14.2 11ZM8 15.3H16");
/// Cassette, filled.
pub const CASSETTE_SOLID: Icon = Icon::layers("Cassette, filled", &[Layer::solid("M4.7 5.5H19.3Q21.5 5.5 21.5 7.7V16.3Q21.5 18.5 19.3 18.5H4.7Q2.5 18.5 2.5 16.3V7.7Q2.5 5.5 4.7 5.5Z"), Layer::line("M4.7 5.5H19.3Q21.5 5.5 21.5 7.7V16.3Q21.5 18.5 19.3 18.5H4.7Q2.5 18.5 2.5 16.3V7.7Q2.5 5.5 4.7 5.5Z"), Layer::line("M6.2 11A1.8 1.8 0 1 0 9.8 11A1.8 1.8 0 1 0 6.2 11ZM14.2 11A1.8 1.8 0 1 0 17.8 11A1.8 1.8 0 1 0 14.2 11ZM8 15.3H16").width(1.8).cut()]);
/// Cast.
pub const CAST: Icon = Icon::line("Cast", "M3 9V7Q3 5 5 5H19Q21 5 21 7V17Q21 19 19 19H14M3 13A6 6 0 0 1 9 19M3.5 18.6H3.6");
/// Castle.
pub const CASTLE: Icon = Icon::line("Castle", "M4 5Q4 4.3 4.7 4.3L6.9 4.3Q7.3 4.3 7.3 4.7L7.3 6.6Q7.3 7 7.7 7L9.8 7Q10.2 7 10.2 6.6L10.2 4.7Q10.2 4.3 10.6 4.3L13.4 4.3Q13.8 4.3 13.8 4.7L13.8 6.6Q13.8 7 14.2 7L16.3 7Q16.7 7 16.7 6.6L16.7 4.7Q16.7 4.3 17.1 4.3L19.3 4.3Q20 4.3 20 5L20 19.5Q20 20.5 19 20.5L5 20.5Q4 20.5 4 19.5ZM9.3 20.5V16.2A2.7 2.7 0 0 1 14.7 16.2V20.5M4 11H20");
/// Castle, filled.
pub const CASTLE_SOLID: Icon = Icon::layers("Castle, filled", &[Layer::solid("M4 5Q4 4.3 4.7 4.3L6.9 4.3Q7.3 4.3 7.3 4.7L7.3 6.6Q7.3 7 7.7 7L9.8 7Q10.2 7 10.2 6.6L10.2 4.7Q10.2 4.3 10.6 4.3L13.4 4.3Q13.8 4.3 13.8 4.7L13.8 6.6Q13.8 7 14.2 7L16.3 7Q16.7 7 16.7 6.6L16.7 4.7Q16.7 4.3 17.1 4.3L19.3 4.3Q20 4.3 20 5L20 19.5Q20 20.5 19 20.5L5 20.5Q4 20.5 4 19.5Z"), Layer::line("M4 5Q4 4.3 4.7 4.3L6.9 4.3Q7.3 4.3 7.3 4.7L7.3 6.6Q7.3 7 7.7 7L9.8 7Q10.2 7 10.2 6.6L10.2 4.7Q10.2 4.3 10.6 4.3L13.4 4.3Q13.8 4.3 13.8 4.7L13.8 6.6Q13.8 7 14.2 7L16.3 7Q16.7 7 16.7 6.6L16.7 4.7Q16.7 4.3 17.1 4.3L19.3 4.3Q20 4.3 20 5L20 19.5Q20 20.5 19 20.5L5 20.5Q4 20.5 4 19.5Z"), Layer::line("M9.3 20.5V16.2A2.7 2.7 0 0 1 14.7 16.2V20.5M4 11H20").width(1.8).cut()]);
/// Cat.
pub const CAT: Icon = Icon::line("Cat", "M6 4.67L8.2 6.13Q9.2 6.8 10.38 6.6Q12 6.4 13.62 6.6Q14.8 6.8 15.8 6.13L18 4.67C18.62 4.25 19 4.45 19 5.2L19 13C19 16.87 15.87 20 12 20C8.13 20 5 16.87 5 13L5 5.2C5 4.45 5.38 4.25 6 4.67ZM9 12H9.1M15 12H15.1M11.3 15.7H12.7");
/// Cat, filled.
pub const CAT_SOLID: Icon = Icon::layers("Cat, filled", &[Layer::solid("M6 4.67L8.2 6.13Q9.2 6.8 10.38 6.6Q12 6.4 13.62 6.6Q14.8 6.8 15.8 6.13L18 4.67C18.62 4.25 19 4.45 19 5.2L19 13C19 16.87 15.87 20 12 20C8.13 20 5 16.87 5 13L5 5.2C5 4.45 5.38 4.25 6 4.67Z"), Layer::line("M6 4.67L8.2 6.13Q9.2 6.8 10.38 6.6Q12 6.4 13.62 6.6Q14.8 6.8 15.8 6.13L18 4.67C18.62 4.25 19 4.45 19 5.2L19 13C19 16.87 15.87 20 12 20C8.13 20 5 16.87 5 13L5 5.2C5 4.45 5.38 4.25 6 4.67Z"), Layer::line("M9 12H9.1M15 12H15.1M11.3 15.7H12.7").width(1.8).cut()]);
/// Cent.
pub const CENT: Icon = Icon::line("Cent", "M16.7 8A6 6 0 1 0 16.7 16M12 3.3V20.7");
/// Chair.
pub const CHAIR: Icon = Icon::line("Chair", "M9 3.3H15Q17 3.3 17 5.3V9.8Q17 11.8 15 11.8H9Q7 11.8 7 9.8V5.3Q7 3.3 9 3.3ZM5.5 15H18.5M7 15V20.7M17 15V20.7");
/// Chair, filled.
pub const CHAIR_SOLID: Icon = Icon::layers("Chair, filled", &[Layer::solid("M9 3.3H15Q17 3.3 17 5.3V9.8Q17 11.8 15 11.8H9Q7 11.8 7 9.8V5.3Q7 3.3 9 3.3Z"), Layer::line("M9 3.3H15Q17 3.3 17 5.3V9.8Q17 11.8 15 11.8H9Q7 11.8 7 9.8V5.3Q7 3.3 9 3.3Z"), Layer::line("M5.5 15H18.5M7 15V20.7M17 15V20.7")]);
/// Charging station.
pub const CHARGING_STATION: Icon = Icon::line("Charging station", "M5 20.5V6Q5 3.5 7.5 3.5H12Q14.5 3.5 14.5 6V20.5ZM10.4 7.5L8.1 11.8H11.4L9.2 16M3 20.5H16.5M14.5 12H16Q17.5 12 17.5 13.5V16A1.7 1.7 0 0 0 20.9 16V9.5L18 6.5");
/// Charging station, filled.
pub const CHARGING_STATION_SOLID: Icon = Icon::layers("Charging station, filled", &[Layer::solid("M5 20.5V6Q5 3.5 7.5 3.5H12Q14.5 3.5 14.5 6V20.5Z"), Layer::line("M5 20.5V6Q5 3.5 7.5 3.5H12Q14.5 3.5 14.5 6V20.5Z"), Layer::line("M10.4 7.5L8.1 11.8H11.4L9.2 16").width(1.8).cut(), Layer::line("M3 20.5H16.5M14.5 12H16Q17.5 12 17.5 13.5V16A1.7 1.7 0 0 0 20.9 16V9.5L18 6.5")]);
/// Messages.
pub const CHAT: Icon = Icon::line("Messages", "M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z");
/// Messages, problem.
pub const CHAT_ALERT: Icon = Icon::layers("Messages, problem", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Messages, fast.
pub const CHAT_BOLT: Icon = Icon::layers("Messages, fast", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Messages, done.
pub const CHAT_CHECK: Icon = Icon::layers("Messages, done", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Messages, later.
pub const CHAT_CLOCK: Icon = Icon::layers("Messages, later", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Messages, discard.
pub const CHAT_CLOSE: Icon = Icon::layers("Messages, discard", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Someone writes.
pub const CHAT_DOTS: Icon = Icon::line("Someone writes", "M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4ZM8 11.5H8.1M12 11.5H12.1M16 11.5H16.1");
/// Someone writes, filled.
pub const CHAT_DOTS_SOLID: Icon = Icon::layers("Someone writes, filled", &[Layer::solid("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M8 11.5H8.1M12 11.5H12.1M16 11.5H16.1").width(1.8).cut()]);
/// Messages, download.
pub const CHAT_DOWNLOAD: Icon = Icon::layers("Messages, download", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Messages, edit.
pub const CHAT_EDIT: Icon = Icon::layers("Messages, edit", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Messages, settings.
pub const CHAT_GEAR: Icon = Icon::layers("Messages, settings", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Messages, favorite.
pub const CHAT_HEART: Icon = Icon::layers("Messages, favorite", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Messages, help.
pub const CHAT_HELP: Icon = Icon::layers("Messages, help", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Messages, link.
pub const CHAT_LINK: Icon = Icon::layers("Messages, link", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Messages, locked.
pub const CHAT_LOCK: Icon = Icon::layers("Messages, locked", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Messages, remove.
pub const CHAT_MINUS: Icon = Icon::layers("Messages, remove", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Messages, off.
pub const CHAT_OFF: Icon = Icon::layers("Messages, off", &[Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Messages, add.
pub const CHAT_PLUS: Icon = Icon::layers("Messages, add", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Messages, refresh.
pub const CHAT_REFRESH: Icon = Icon::layers("Messages, refresh", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Messages, search.
pub const CHAT_SEARCH: Icon = Icon::layers("Messages, search", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Messages, share.
pub const CHAT_SHARE: Icon = Icon::layers("Messages, share", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Messages, filled.
pub const CHAT_SOLID: Icon = Icon::layers("Messages, filled", &[Layer::solid("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z")]);
/// Messages, smart.
pub const CHAT_SPARKLE: Icon = Icon::layers("Messages, smart", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Messages, with a star.
pub const CHAT_STAR: Icon = Icon::layers("Messages, with a star", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Message with text.
pub const CHAT_TEXT: Icon = Icon::line("Message with text", "M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4ZM8 9.8H16M8 13.5H13");
/// Message with text, filled.
pub const CHAT_TEXT_SOLID: Icon = Icon::layers("Message with text, filled", &[Layer::solid("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M12 4C6.8 4 3 7.3 3 11.5C3 13.64 3.95 15.41 5.41 16.69Q6.2 17.3 6.01 18.28L5.69 20.02C5.58 20.58 5.88 20.8 6.38 20.53L8.72 19.27Q9.6 18.8 10.59 18.93Q11.3 19 12 19C17.2 19 21 15.7 21 11.5C21 7.3 17.2 4 12 4Z"), Layer::line("M8 9.8H16M8 13.5H13").width(1.8).cut()]);
/// Messages, upload.
pub const CHAT_UPLOAD: Icon = Icon::layers("Messages, upload", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Messages, person.
pub const CHAT_USER: Icon = Icon::layers("Messages, person", &[Layer::line("M10.06 2.5C5.69 2.5 2.5 5.27 2.5 8.8C2.5 10.6 3.3 12.08 4.52 13.16Q5.19 13.67 5.03 14.5L4.76 15.96C4.67 16.43 4.92 16.61 5.34 16.39L7.3 15.33Q8.04 14.93 8.88 15.04Q9.47 15.1 10.06 15.1C14.43 15.1 17.62 12.33 17.62 8.8C17.62 5.27 14.43 2.5 10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Conversation.
pub const CHATS: Icon = Icon::line("Conversation", "M5 3.5L14 3.5Q16 3.5 16 5.5L16 10.5Q16 12.5 14 12.5L9.3 12.5Q8.5 12.5 7.89 13.02L5.61 14.98C5.27 15.27 5 15.14 5 14.7L5 13.3Q5 12.5 4.21 12.4Q3 12.05 3 10.5L3 5.5Q3 3.5 5 3.5ZM19.5 8.5Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5V20.5L15.5 17.5H11");
/// Conversation, filled.
pub const CHATS_SOLID: Icon = Icon::layers("Conversation, filled", &[Layer::solid("M5 3.5L14 3.5Q16 3.5 16 5.5L16 10.5Q16 12.5 14 12.5L9.3 12.5Q8.5 12.5 7.89 13.02L5.61 14.98C5.27 15.27 5 15.14 5 14.7L5 13.3Q5 12.5 4.21 12.4Q3 12.05 3 10.5L3 5.5Q3 3.5 5 3.5Z"), Layer::line("M5 3.5L14 3.5Q16 3.5 16 5.5L16 10.5Q16 12.5 14 12.5L9.3 12.5Q8.5 12.5 7.89 13.02L5.61 14.98C5.27 15.27 5 15.14 5 14.7L5 13.3Q5 12.5 4.21 12.4Q3 12.05 3 10.5L3 5.5Q3 3.5 5 3.5Z"), Layer::line("M19.5 8.5Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5V20.5L15.5 17.5H11")]);
/// Done.
pub const CHECK: Icon = Icon::line("Done", "M5 12.8L10 17.5L19 7");
/// Check list.
pub const CHECK_LIST: Icon = Icon::line("Check list", "M3.5 7L5 8.5L8 5.5M3.5 16.5L5 18L8 15M12 7H20.5M12 17H20.5");
/// All done.
pub const CHECKS: Icon = Icon::line("All done", "M2.8 12.7L6.8 16.7L15 7.7M11.3 16.1L11.9 16.7L21 7.7");
/// Cheese.
pub const CHEESE: Icon = Icon::line("Cheese", "M3.3 12.5Q3.3 11.5 4.18 11.02L14.62 5.28Q15.5 4.8 16.11 5.59L20.09 10.71Q20.7 11.5 20.7 12.5L20.7 18.2Q20.7 19.2 19.7 19.2L4.3 19.2Q3.3 19.2 3.3 18.2ZM3.3 11.5H20.7M8.3 15H8.4M13.7 16.2H13.8");
/// Cheese, filled.
pub const CHEESE_SOLID: Icon = Icon::layers("Cheese, filled", &[Layer::solid("M3.3 12.5Q3.3 11.5 4.18 11.02L14.62 5.28Q15.5 4.8 16.11 5.59L20.09 10.71Q20.7 11.5 20.7 12.5L20.7 18.2Q20.7 19.2 19.7 19.2L4.3 19.2Q3.3 19.2 3.3 18.2Z"), Layer::line("M3.3 12.5Q3.3 11.5 4.18 11.02L14.62 5.28Q15.5 4.8 16.11 5.59L20.09 10.71Q20.7 11.5 20.7 12.5L20.7 18.2Q20.7 19.2 19.7 19.2L4.3 19.2Q3.3 19.2 3.3 18.2Z"), Layer::line("M3.3 11.5H20.7M8.3 15H8.4M13.7 16.2H13.8").width(1.8).cut()]);
/// Cooking.
pub const CHEF_HAT: Icon = Icon::line("Cooking", "M7 14V20.5H17V14Q21 13 20.5 9.5Q19.5 6.3 16.3 6.8Q15 3.5 12 3.5T7.7 6.8Q4.5 6.3 3.5 9.5Q3 13 7 14ZM7 17H17");
/// Cooking, filled.
pub const CHEF_HAT_SOLID: Icon = Icon::layers("Cooking, filled", &[Layer::solid("M7 14V20.5H17V14Q21 13 20.5 9.5Q19.5 6.3 16.3 6.8Q15 3.5 12 3.5T7.7 6.8Q4.5 6.3 3.5 9.5Q3 13 7 14Z"), Layer::line("M7 14V20.5H17V14Q21 13 20.5 9.5Q19.5 6.3 16.3 6.8Q15 3.5 12 3.5T7.7 6.8Q4.5 6.3 3.5 9.5Q3 13 7 14Z"), Layer::line("M7 17H17").width(1.8).cut()]);
/// Cherry.
pub const CHERRY: Icon = Icon::line("Cherry", "M3.5 16.5A4 4 0 1 0 11.5 16.5A4 4 0 1 0 3.5 16.5ZM13 15.5A4 4 0 1 0 21 15.5A4 4 0 1 0 13 15.5ZM8.2 12.5Q9.5 7.5 14.5 3.7Q14.5 8 16.3 11.5M14.5 3.7Q18 2.9 20.3 5.4Q17.5 7.8 14.5 3.7");
/// Cherry, filled.
pub const CHERRY_SOLID: Icon = Icon::layers("Cherry, filled", &[Layer::solid("M3.5 16.5A4 4 0 1 0 11.5 16.5A4 4 0 1 0 3.5 16.5ZM13 15.5A4 4 0 1 0 21 15.5A4 4 0 1 0 13 15.5Z"), Layer::line("M3.5 16.5A4 4 0 1 0 11.5 16.5A4 4 0 1 0 3.5 16.5ZM13 15.5A4 4 0 1 0 21 15.5A4 4 0 1 0 13 15.5Z"), Layer::line("M8.2 12.5Q9.5 7.5 14.5 3.7Q14.5 8 16.3 11.5M14.5 3.7Q18 2.9 20.3 5.4Q17.5 7.8 14.5 3.7")]);
/// Chess.
pub const CHESS: Icon = Icon::line("Chess", "M12 3.2A3.7 3.7 0 0 1 14.4 9.7H15.7V12H14L15.5 17.2H17.5V20.7H6.5V17.2H8.5L10 12H8.3V9.7H9.6A3.7 3.7 0 0 1 12 3.2ZM8.5 17.2H15.5");
/// Chess, filled.
pub const CHESS_SOLID: Icon = Icon::layers("Chess, filled", &[Layer::solid("M12 3.2A3.7 3.7 0 0 1 14.4 9.7H15.7V12H14L15.5 17.2H17.5V20.7H6.5V17.2H8.5L10 12H8.3V9.7H9.6A3.7 3.7 0 0 1 12 3.2Z"), Layer::line("M12 3.2A3.7 3.7 0 0 1 14.4 9.7H15.7V12H14L15.5 17.2H17.5V20.7H6.5V17.2H8.5L10 12H8.3V9.7H9.6A3.7 3.7 0 0 1 12 3.2Z"), Layer::line("M8.5 17.2H15.5").width(1.8).cut()]);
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
/// Chili.
pub const CHILI: Icon = Icon::line("Chili", "M16.6 7.3C18.9 8 19.8 9.8 19.3 12.4C18.3 17.2 12.3 20.5 4.2 20.3Q3 20.2 4 19.6C8.2 17.5 9.7 14.5 10.4 11.5C11.1 8.4 13.5 6.4 16.6 7.3ZM16.4 7.1Q16.5 4.3 19.2 3.4");
/// Chili, filled.
pub const CHILI_SOLID: Icon = Icon::layers("Chili, filled", &[Layer::solid("M16.6 7.3C18.9 8 19.8 9.8 19.3 12.4C18.3 17.2 12.3 20.5 4.2 20.3Q3 20.2 4 19.6C8.2 17.5 9.7 14.5 10.4 11.5C11.1 8.4 13.5 6.4 16.6 7.3Z"), Layer::line("M16.6 7.3C18.9 8 19.8 9.8 19.3 12.4C18.3 17.2 12.3 20.5 4.2 20.3Q3 20.2 4 19.6C8.2 17.5 9.7 14.5 10.4 11.5C11.1 8.4 13.5 6.4 16.6 7.3Z"), Layer::line("M16.4 7.1Q16.5 4.3 19.2 3.4")]);
/// Cigarette.
pub const CIGARETTE: Icon = Icon::line("Cigarette", "M4 14.5H16.3Q17.3 14.5 17.3 15.5V17.5Q17.3 18.5 16.3 18.5H4Q3 18.5 3 17.5V15.5Q3 14.5 4 14.5ZM12.7 14.5V18.5M20.7 14.5V18.5M16.7 11.3Q16.7 8.8 18.7 8.8T20.7 6.8V5.5");
/// Cigarette, off.
pub const CIGARETTE_OFF: Icon = Icon::layers("Cigarette, off", &[Layer::line("M4 14.5H16.3Q17.3 14.5 17.3 15.5V17.5Q17.3 18.5 16.3 18.5H4Q3 18.5 3 17.5V15.5Q3 14.5 4 14.5ZM12.7 14.5V18.5M20.7 14.5V18.5M16.7 11.3Q16.7 8.8 18.7 8.8T20.7 6.8V5.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Cigarette, filled.
pub const CIGARETTE_SOLID: Icon = Icon::layers("Cigarette, filled", &[Layer::solid("M4 14.5H16.3Q17.3 14.5 17.3 15.5V17.5Q17.3 18.5 16.3 18.5H4Q3 18.5 3 17.5V15.5Q3 14.5 4 14.5Z"), Layer::line("M4 14.5H16.3Q17.3 14.5 17.3 15.5V17.5Q17.3 18.5 16.3 18.5H4Q3 18.5 3 17.5V15.5Q3 14.5 4 14.5Z"), Layer::line("M12.7 14.5V18.5").width(1.8).cut(), Layer::line("M20.7 14.5V18.5M16.7 11.3Q16.7 8.8 18.7 8.8T20.7 6.8V5.5")]);
/// Circle.
pub const CIRCLE: Icon = Icon::line("Circle", "M3.5 12A8.5 8.5 0 1 0 20.5 12A8.5 8.5 0 1 0 3.5 12Z");
/// Almost equal in a circle.
pub const CIRCLE_ALMOST_EQUAL: Icon = Icon::layers("Almost equal in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M7.35 10.57Q9.71 8.28 12 9.95T16.65 9.33M7.35 14.67Q9.71 12.37 12 14.05T16.65 13.43")]);
/// Almost equal in a full circle.
pub const CIRCLE_ALMOST_EQUAL_SOLID: Icon = Icon::layers("Almost equal in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M7.35 10.57Q9.71 8.28 12 9.95T16.65 9.33M7.35 14.67Q9.71 12.37 12 14.05T16.65 13.43").cut()]);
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
/// Cent in a circle.
pub const CIRCLE_CENT: Icon = Icon::layers("Cent in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M14.91 9.52A3.72 3.72 0 1 0 14.91 14.48M12 6.61L12 17.39")]);
/// Cent in a full circle.
pub const CIRCLE_CENT_SOLID: Icon = Icon::layers("Cent in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M14.91 9.52A3.72 3.72 0 1 0 14.91 14.48M12 6.61L12 17.39").cut()]);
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
/// Dashed circle.
pub const CIRCLE_DASHED: Icon = Icon::line("Dashed circle", "M12 3A9 9 0 0 1 15.77 3.83M18.36 5.64A9 9 0 0 1 20.44 8.88M21 12A9 9 0 0 1 20.17 15.77M18.36 18.36A9 9 0 0 1 15.12 20.44M12 21A9 9 0 0 1 8.23 20.17M5.64 18.36A9 9 0 0 1 3.56 15.12M3 12A9 9 0 0 1 3.83 8.23M5.64 5.64A9 9 0 0 1 8.88 3.56");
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
/// Greater than in a circle.
pub const CIRCLE_GREATER_THAN: Icon = Icon::layers("Greater than in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.28 7.66L15.72 12L8.28 16.34")]);
/// Greater than in a full circle.
pub const CIRCLE_GREATER_THAN_SOLID: Icon = Icon::layers("Greater than in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.28 7.66L15.72 12L8.28 16.34").cut()]);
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
/// Less than in a circle.
pub const CIRCLE_LESS_THAN: Icon = Icon::layers("Less than in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15.72 7.66L8.28 12L15.72 16.34")]);
/// Less than in a full circle.
pub const CIRCLE_LESS_THAN_SOLID: Icon = Icon::layers("Less than in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M15.72 7.66L8.28 12L15.72 16.34").cut()]);
/// Link in a circle.
pub const CIRCLE_LINK: Icon = Icon::layers("Link in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M10.76 13.24A2.6 2.6 0 0 0 14.48 13.24L16.59 11.13A2.6 2.6 0 0 0 12.87 7.41L12 8.28M13.24 10.76A2.6 2.6 0 0 0 9.52 10.76L7.41 12.87A2.6 2.6 0 0 0 11.13 16.59L12 15.72")]);
/// Link in a full circle.
pub const CIRCLE_LINK_SOLID: Icon = Icon::layers("Link in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M10.76 13.24A2.6 2.6 0 0 0 14.48 13.24L16.59 11.13A2.6 2.6 0 0 0 12.87 7.41L12 8.28M13.24 10.76A2.6 2.6 0 0 0 9.52 10.76L7.41 12.87A2.6 2.6 0 0 0 11.13 16.59L12 15.72").cut()]);
/// Lira in a circle.
pub const CIRCLE_LIRA: Icon = Icon::layers("Lira in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M10.45 6.92L10.45 17.08Q15.72 16.77 15.72 12.31M8.16 11.57L13.86 8.9M8.16 14.29L13.86 11.63").width(1.5)]);
/// Lira in a full circle.
pub const CIRCLE_LIRA_SOLID: Icon = Icon::layers("Lira in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M10.45 6.92L10.45 17.08Q15.72 16.77 15.72 12.31M8.16 11.57L13.86 8.9M8.16 14.29L13.86 11.63").width(1.5).cut()]);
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
/// Not equal in a circle.
pub const CIRCLE_NOT_EQUAL: Icon = Icon::layers("Not equal in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M7.66 9.95L16.34 9.95M7.66 14.05L16.34 14.05M14.48 7.23L9.52 16.77")]);
/// Not equal in a full circle.
pub const CIRCLE_NOT_EQUAL_SOLID: Icon = Icon::layers("Not equal in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M7.66 9.95L16.34 9.95M7.66 14.05L16.34 14.05M14.48 7.23L9.52 16.77").cut()]);
/// Parking in a circle.
pub const CIRCLE_PARKING: Icon = Icon::layers("Parking in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M9.71 16.96L9.71 7.23L12.5 7.23A3.04 3.04 0 0 1 12.5 13.3L9.71 13.3")]);
/// Parking in a full circle.
pub const CIRCLE_PARKING_SOLID: Icon = Icon::layers("Parking in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M9.71 16.96L9.71 7.23L12.5 7.23A3.04 3.04 0 0 1 12.5 13.3L9.71 13.3").cut()]);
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
/// Plus or minus in a circle.
pub const CIRCLE_PLUS_MINUS: Icon = Icon::layers("Plus or minus in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 6.85L12 13.05M8.9 9.95L15.1 9.95M8.9 16.53L15.1 16.53")]);
/// Plus or minus in a full circle.
pub const CIRCLE_PLUS_MINUS_SOLID: Icon = Icon::layers("Plus or minus in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M12 6.85L12 13.05M8.9 9.95L15.1 9.95M8.9 16.53L15.1 16.53").cut()]);
/// Add in a full circle.
pub const CIRCLE_PLUS_SOLID: Icon = Icon::layers("Add in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M12 7.66L12 16.34M7.66 12L16.34 12").cut()]);
/// Pound in a circle.
pub const CIRCLE_POUND: Icon = Icon::layers("Pound in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15 9.3Q14.4 7.38 12.48 7.38Q10.2 7.38 10.2 9.9L10.2 13.8Q10.2 15.6 8.7 16.5L15.3 16.5M8.4 12.3L13.2 12.3")]);
/// Pound in a full circle.
pub const CIRCLE_POUND_SOLID: Icon = Icon::layers("Pound in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M15 9.3Q14.4 7.38 12.48 7.38Q10.2 7.38 10.2 9.9L10.2 13.8Q10.2 15.6 8.7 16.5L15.3 16.5M8.4 12.3L13.2 12.3").cut()]);
/// Ruble in a circle.
pub const CIRCLE_RUBLE: Icon = Icon::layers("Ruble in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M10.14 17.27L10.14 6.92L12.93 6.92A2.91 2.91 0 0 1 12.93 12.74L8.28 12.74M8.28 15.1L12.93 15.1").width(1.5)]);
/// Ruble in a full circle.
pub const CIRCLE_RUBLE_SOLID: Icon = Icon::layers("Ruble in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M10.14 17.27L10.14 6.92L12.93 6.92A2.91 2.91 0 0 1 12.93 12.74L8.28 12.74M8.28 15.1L12.93 15.1").width(1.5).cut()]);
/// Rupee in a circle.
pub const CIRCLE_RUPEE: Icon = Icon::layers("Rupee in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.59 7.04L15.41 7.04M8.59 9.83L15.41 9.83M8.59 7.04L11.07 7.04A2.79 2.79 0 0 1 11.07 12.62L8.59 12.62L13.67 17.15").width(1.5)]);
/// Rupee in a full circle.
pub const CIRCLE_RUPEE_SOLID: Icon = Icon::layers("Rupee in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.59 7.04L15.41 7.04M8.59 9.83L15.41 9.83M8.59 7.04L11.07 7.04A2.79 2.79 0 0 1 11.07 12.62L8.59 12.62L13.67 17.15").width(1.5).cut()]);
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
/// Falling in a circle.
pub const CIRCLE_TREND_DOWN: Icon = Icon::layers("Falling in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M6.73 8.9L10.14 12.31L12.62 9.83L17.27 14.48M13.86 14.79L17.27 14.79L17.27 11.38")]);
/// Falling in a full circle.
pub const CIRCLE_TREND_DOWN_SOLID: Icon = Icon::layers("Falling in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M6.73 8.9L10.14 12.31L12.62 9.83L17.27 14.48M13.86 14.79L17.27 14.79L17.27 11.38").cut()]);
/// Rising in a circle.
pub const CIRCLE_TREND_UP: Icon = Icon::layers("Rising in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M6.73 15.1L10.14 11.69L12.62 14.17L17.27 9.52M13.86 9.21L17.27 9.21L17.27 12.62")]);
/// Rising in a full circle.
pub const CIRCLE_TREND_UP_SOLID: Icon = Icon::layers("Rising in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M6.73 15.1L10.14 11.69L12.62 14.17L17.27 9.52M13.86 9.21L17.27 9.21L17.27 12.62").cut()]);
/// Person in a circle.
pub const CIRCLE_USER: Icon = Icon::layers("Person in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::solid("M9.8 9.53C9.8 10.74 10.78 11.72 12 11.72C13.22 11.72 14.2 10.74 14.2 9.53C14.2 8.31 13.22 7.32 12 7.32C10.78 7.32 9.8 8.31 9.8 9.53ZM7.6 15.96C7.6 14.09 9.53 12.82 12 12.82C14.47 12.82 16.4 14.09 16.4 15.96Q16.4 16.84 15.52 16.84L8.48 16.84Q7.6 16.84 7.6 15.96Z")]);
/// Person in a full circle.
pub const CIRCLE_USER_SOLID: Icon = Icon::layers("Person in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::solid("M9.8 9.53C9.8 10.74 10.78 11.72 12 11.72C13.22 11.72 14.2 10.74 14.2 9.53C14.2 8.31 13.22 7.32 12 7.32C10.78 7.32 9.8 8.31 9.8 9.53ZM7.6 15.96C7.6 14.09 9.53 12.82 12 12.82C14.47 12.82 16.4 14.09 16.4 15.96Q16.4 16.84 15.52 16.84L8.48 16.84Q7.6 16.84 7.6 15.96Z").cut()]);
/// Won in a circle.
pub const CIRCLE_WON: Icon = Icon::layers("Won in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M6.85 7.66L9.4 16.34L12 9.21L14.6 16.34L17.15 7.66M6.73 11.81L17.27 11.81").width(1.5)]);
/// Won in a full circle.
pub const CIRCLE_WON_SOLID: Icon = Icon::layers("Won in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M6.85 7.66L9.4 16.34L12 9.21L14.6 16.34L17.15 7.66M6.73 11.81L17.27 11.81").width(1.5).cut()]);
/// Yen in a circle.
pub const CIRCLE_YEN: Icon = Icon::layers("Yen in a circle", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8.4 7.5L12 12L15.6 7.5M12 12L12 16.8M9.3 12.3L14.7 12.3M9.3 14.52L14.7 14.52")]);
/// Yen in a full circle.
pub const CIRCLE_YEN_SOLID: Icon = Icon::layers("Yen in a full circle", &[Layer::solid("M2.05 12A9.95 9.95 0 1 0 21.95 12A9.95 9.95 0 1 0 2.05 12Z"), Layer::line("M8.4 7.5L12 12L15.6 7.5M12 12L12 16.8M9.3 12.3L14.7 12.3M9.3 14.52L14.7 14.52").cut()]);
/// Citrus.
pub const CITRUS: Icon = Icon::line("Citrus", "M3 7.8H21A9 9 0 0 1 3 7.8ZM12 10.8V13.3M9.3 10.2L7.6 11.9M14.7 10.2L16.4 11.9");
/// Citrus, filled.
pub const CITRUS_SOLID: Icon = Icon::layers("Citrus, filled", &[Layer::solid("M3 7.8H21A9 9 0 0 1 3 7.8Z"), Layer::line("M3 7.8H21A9 9 0 0 1 3 7.8Z"), Layer::line("M12 10.8V13.3M9.3 10.2L7.6 11.9M14.7 10.2L16.4 11.9").width(1.8).cut()]);
/// City.
pub const CITY: Icon = Icon::line("City", "M5.5 3.5H11.5Q13 3.5 13 5V19Q13 20.5 11.5 20.5H5.5Q4 20.5 4 19V5Q4 3.5 5.5 3.5ZM13 9H18.5Q20 9 20 10.5V20.5H13ZM13 9V20.5M8.5 8H8.6M8.5 12H8.6M8.5 16H8.6M16.5 13H16.6M16.5 16.7H16.6");
/// City, filled.
pub const CITY_SOLID: Icon = Icon::layers("City, filled", &[Layer::solid("M5.5 3.5H11.5Q13 3.5 13 5V19Q13 20.5 11.5 20.5H5.5Q4 20.5 4 19V5Q4 3.5 5.5 3.5ZM13 9H18.5Q20 9 20 10.5V20.5H13Z"), Layer::line("M5.5 3.5H11.5Q13 3.5 13 5V19Q13 20.5 11.5 20.5H5.5Q4 20.5 4 19V5Q4 3.5 5.5 3.5ZM13 9H18.5Q20 9 20 10.5V20.5H13Z"), Layer::line("M13 9V20.5M8.5 8H8.6M8.5 12H8.6M8.5 16H8.6M16.5 13H16.6M16.5 16.7H16.6").width(1.8).cut()]);
/// Scene.
pub const CLAPPERBOARD: Icon = Icon::line("Scene", "M3.5 10H20.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5ZM3.5 10L3 6.7L19.3 3.2L20 6.3L3.5 10M8.5 5.8L11 8.2M13.5 4.7L16 7.1");
/// Scene, filled.
pub const CLAPPERBOARD_SOLID: Icon = Icon::layers("Scene, filled", &[Layer::solid("M3.5 10H20.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5Z"), Layer::line("M3.5 10H20.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5Z"), Layer::line("M3.5 10L3 6.7L19.3 3.2L20 6.3L3.5 10M8.5 5.8L11 8.2M13.5 4.7L16 7.1")]);
/// Clipboard.
pub const CLIPBOARD: Icon = Icon::line("Clipboard", "M15.5 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5H8.5M10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z");
/// Clipboard, problem.
pub const CLIPBOARD_ALERT: Icon = Icon::layers("Clipboard, problem", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Clipboard, fast.
pub const CLIPBOARD_BOLT: Icon = Icon::layers("Clipboard, fast", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Clipboard, done.
pub const CLIPBOARD_CHECK: Icon = Icon::layers("Clipboard, done", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Clipboard, later.
pub const CLIPBOARD_CLOCK: Icon = Icon::layers("Clipboard, later", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Clipboard, discard.
pub const CLIPBOARD_CLOSE: Icon = Icon::layers("Clipboard, discard", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Clipboard, download.
pub const CLIPBOARD_DOWNLOAD: Icon = Icon::layers("Clipboard, download", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Clipboard, edit.
pub const CLIPBOARD_EDIT: Icon = Icon::layers("Clipboard, edit", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Clipboard, settings.
pub const CLIPBOARD_GEAR: Icon = Icon::layers("Clipboard, settings", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Clipboard, favorite.
pub const CLIPBOARD_HEART: Icon = Icon::layers("Clipboard, favorite", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Clipboard, help.
pub const CLIPBOARD_HELP: Icon = Icon::layers("Clipboard, help", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Clipboard, link.
pub const CLIPBOARD_LINK: Icon = Icon::layers("Clipboard, link", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Clipboard, locked.
pub const CLIPBOARD_LOCK: Icon = Icon::layers("Clipboard, locked", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Clipboard, remove.
pub const CLIPBOARD_MINUS: Icon = Icon::layers("Clipboard, remove", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Clipboard, add.
pub const CLIPBOARD_PLUS: Icon = Icon::layers("Clipboard, add", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Clipboard, refresh.
pub const CLIPBOARD_REFRESH: Icon = Icon::layers("Clipboard, refresh", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Clipboard, search.
pub const CLIPBOARD_SEARCH: Icon = Icon::layers("Clipboard, search", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Clipboard, share.
pub const CLIPBOARD_SHARE: Icon = Icon::layers("Clipboard, share", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Clipboard, filled.
pub const CLIPBOARD_SOLID: Icon = Icon::layers("Clipboard, filled", &[Layer::solid("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5Z"), Layer::line("M7.2 5H16.8Q19 5 19 7.2V18.3Q19 20.5 16.8 20.5H7.2Q5 20.5 5 18.3V7.2Q5 5 7.2 5Z"), Layer::line("M10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z").width(4.6).cut(), Layer::line("M10 3H14Q15.5 3 15.5 4.5V5.5Q15.5 7 14 7H10Q8.5 7 8.5 5.5V4.5Q8.5 3 10 3Z")]);
/// Clipboard, smart.
pub const CLIPBOARD_SPARKLE: Icon = Icon::layers("Clipboard, smart", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Clipboard, with a star.
pub const CLIPBOARD_STAR: Icon = Icon::layers("Clipboard, with a star", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Clipboard, upload.
pub const CLIPBOARD_UPLOAD: Icon = Icon::layers("Clipboard, upload", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Clipboard, person.
pub const CLIPBOARD_USER: Icon = Icon::layers("Clipboard, person", &[Layer::line("M11.32 4.18L12.41 4.18Q14.26 4.18 14.26 6.03L14.26 15.35Q14.26 17.2 12.41 17.2L4.35 17.2Q2.5 17.2 2.5 15.35L2.5 6.03Q2.5 4.18 4.35 4.18L5.44 4.18M6.7 2.5L10.06 2.5Q11.32 2.5 11.32 3.76L11.32 4.6Q11.32 5.86 10.06 5.86L6.7 5.86Q5.44 5.86 5.44 4.6L5.44 3.76Q5.44 2.5 6.7 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Time.
pub const CLOCK: Icon = Icon::line("Time", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 7V12L15.5 14");
/// Time, filled.
pub const CLOCK_SOLID: Icon = Icon::layers("Time, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 7V12L15.5 14").width(1.8).cut()]);
/// Close.
pub const CLOSE: Icon = Icon::line("Close", "M6.5 6.5L17.5 17.5M17.5 6.5L6.5 17.5");
/// Cloud.
pub const CLOUD: Icon = Icon::line("Cloud", "M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z");
/// Cloud, problem.
pub const CLOUD_ALERT: Icon = Icon::layers("Cloud, problem", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Cloud, fast.
pub const CLOUD_BOLT: Icon = Icon::layers("Cloud, fast", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Cloud, done.
pub const CLOUD_CHECK: Icon = Icon::layers("Cloud, done", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Cloud, later.
pub const CLOUD_CLOCK: Icon = Icon::layers("Cloud, later", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Cloud, discard.
pub const CLOUD_CLOSE: Icon = Icon::layers("Cloud, discard", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Cloud, download.
pub const CLOUD_DOWNLOAD: Icon = Icon::layers("Cloud, download", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Cloud, edit.
pub const CLOUD_EDIT: Icon = Icon::layers("Cloud, edit", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Fog.
pub const CLOUD_FOG: Icon = Icon::line("Fog", "M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5ZM5 18H19M8 21.3H16");
/// Fog, filled.
pub const CLOUD_FOG_SOLID: Icon = Icon::layers("Fog, filled", &[Layer::solid("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M5 18H19M8 21.3H16")]);
/// Cloud, settings.
pub const CLOUD_GEAR: Icon = Icon::layers("Cloud, settings", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Cloud, favorite.
pub const CLOUD_HEART: Icon = Icon::layers("Cloud, favorite", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Cloud, help.
pub const CLOUD_HELP: Icon = Icon::layers("Cloud, help", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Thunderstorm.
pub const CLOUD_LIGHTNING: Icon = Icon::line("Thunderstorm", "M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5ZM13 16.8L11 19.2H13.6L11.8 21.4");
/// Thunderstorm, filled.
pub const CLOUD_LIGHTNING_SOLID: Icon = Icon::layers("Thunderstorm, filled", &[Layer::solid("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M13 16.8L11 19.2H13.6L11.8 21.4")]);
/// Cloud, link.
pub const CLOUD_LINK: Icon = Icon::layers("Cloud, link", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Cloud, locked.
pub const CLOUD_LOCK: Icon = Icon::layers("Cloud, locked", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Cloud, remove.
pub const CLOUD_MINUS: Icon = Icon::layers("Cloud, remove", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Cloud, off.
pub const CLOUD_OFF: Icon = Icon::layers("Cloud, off", &[Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Cloud, add.
pub const CLOUD_PLUS: Icon = Icon::layers("Cloud, add", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Rain.
pub const CLOUD_RAIN: Icon = Icon::line("Rain", "M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5ZM8 18L7.2 20.7M12 18L11.2 20.7M16 18L15.2 20.7");
/// Rain, filled.
pub const CLOUD_RAIN_SOLID: Icon = Icon::layers("Rain, filled", &[Layer::solid("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M8 18L7.2 20.7M12 18L11.2 20.7M16 18L15.2 20.7")]);
/// Cloud, refresh.
pub const CLOUD_REFRESH: Icon = Icon::layers("Cloud, refresh", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Cloud, search.
pub const CLOUD_SEARCH: Icon = Icon::layers("Cloud, search", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Cloud, share.
pub const CLOUD_SHARE: Icon = Icon::layers("Cloud, share", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Snow.
pub const CLOUD_SNOW: Icon = Icon::line("Snow", "M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5ZM8 18H8.1M12 20.5H12.1M16 18H16.1");
/// Snow, filled.
pub const CLOUD_SNOW_SOLID: Icon = Icon::layers("Snow, filled", &[Layer::solid("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M7.5 14.5A4 4 0 0 1 7.2 6.5A5.3 5.3 0 0 1 17.3 7.5A3.6 3.6 0 0 1 17 14.5Z"), Layer::line("M8 18H8.1M12 20.5H12.1M16 18H16.1")]);
/// Cloud, filled.
pub const CLOUD_SOLID: Icon = Icon::layers("Cloud, filled", &[Layer::solid("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z"), Layer::line("M7 18.5A4.5 4.5 0 0 1 6.6 9.5A6 6 0 0 1 18 10.6A4 4 0 0 1 17.8 18.5Z")]);
/// Cloud, smart.
pub const CLOUD_SPARKLE: Icon = Icon::layers("Cloud, smart", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Cloud, with a star.
pub const CLOUD_STAR: Icon = Icon::layers("Cloud, with a star", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Partly cloudy.
pub const CLOUD_SUN: Icon = Icon::line("Partly cloudy", "M9.5 19.5A3.8 3.8 0 0 1 9.3 12A5 5 0 0 1 18.7 13A3.3 3.3 0 0 1 18.5 19.5ZM5.3 11A3.7 3.7 0 1 1 11.5 7.5M8 2.2H8.1M2.3 8H2.4M3.9 3.9H4M12.3 3.9H12.4");
/// Partly cloudy, filled.
pub const CLOUD_SUN_SOLID: Icon = Icon::layers("Partly cloudy, filled", &[Layer::solid("M9.5 19.5A3.8 3.8 0 0 1 9.3 12A5 5 0 0 1 18.7 13A3.3 3.3 0 0 1 18.5 19.5Z"), Layer::line("M9.5 19.5A3.8 3.8 0 0 1 9.3 12A5 5 0 0 1 18.7 13A3.3 3.3 0 0 1 18.5 19.5Z"), Layer::line("M5.3 11A3.7 3.7 0 1 1 11.5 7.5M8 2.2H8.1M2.3 8H2.4M3.9 3.9H4M12.3 3.9H12.4")]);
/// Cloud, upload.
pub const CLOUD_UPLOAD: Icon = Icon::layers("Cloud, upload", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Cloud, person.
pub const CLOUD_USER: Icon = Icon::layers("Cloud, person", &[Layer::line("M6.45 13.14A3.78 3.78 0 0 1 6.11 5.58A5.04 5.04 0 0 1 15.69 6.5A3.36 3.36 0 0 1 15.52 13.14Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Clover.
pub const CLOVER: Icon = Icon::line("Clover", "M12 5.2A3.35 3.35 0 1 1 16.6 9.8A3.35 3.35 0 1 1 12 14.4A3.35 3.35 0 1 1 7.4 9.8A3.35 3.35 0 1 1 12 5.2ZM12 14.4Q12 18.5 15.5 20.8");
/// Clover, filled.
pub const CLOVER_SOLID: Icon = Icon::layers("Clover, filled", &[Layer::solid("M12 5.2A3.35 3.35 0 1 1 16.6 9.8A3.35 3.35 0 1 1 12 14.4A3.35 3.35 0 1 1 7.4 9.8A3.35 3.35 0 1 1 12 5.2Z"), Layer::line("M12 5.2A3.35 3.35 0 1 1 16.6 9.8A3.35 3.35 0 1 1 12 14.4A3.35 3.35 0 1 1 7.4 9.8A3.35 3.35 0 1 1 12 5.2Z"), Layer::line("M12 14.4Q12 18.5 15.5 20.8")]);
/// Clubs.
pub const CLUB: Icon = Icon::line("Clubs", "M8.6 10A4 4 0 1 1 15.4 10A3.9 3.9 0 1 1 13 16.4L13.8 19.4Q14.1 20.8 12.8 20.8H11.2Q9.9 20.8 10.2 19.4L11 16.4A3.9 3.9 0 1 1 8.6 10Z");
/// Clubs, filled.
pub const CLUB_SOLID: Icon = Icon::layers("Clubs, filled", &[Layer::solid("M8.6 10A4 4 0 1 1 15.4 10A3.9 3.9 0 1 1 13 16.4L13.8 19.4Q14.1 20.8 12.8 20.8H11.2Q9.9 20.8 10.2 19.4L11 16.4A3.9 3.9 0 1 1 8.6 10Z"), Layer::line("M8.6 10A4 4 0 1 1 15.4 10A3.9 3.9 0 1 1 13 16.4L13.8 19.4Q14.1 20.8 12.8 20.8H11.2Q9.9 20.8 10.2 19.4L11 16.4A3.9 3.9 0 1 1 8.6 10Z")]);
/// Cocktail.
pub const COCKTAIL: Icon = Icon::line("Cocktail", "M4.27 5.24Q3.6 4.5 4.6 4.5L19.4 4.5Q20.4 4.5 19.73 5.24L12.67 13.06Q12 13.8 11.33 13.06ZM7.6 8.6H16.4M12 13.5V20.5M8 20.5H16");
/// Cocktail, filled.
pub const COCKTAIL_SOLID: Icon = Icon::layers("Cocktail, filled", &[Layer::solid("M4.27 5.24Q3.6 4.5 4.6 4.5L19.4 4.5Q20.4 4.5 19.73 5.24L12.67 13.06Q12 13.8 11.33 13.06Z"), Layer::line("M4.27 5.24Q3.6 4.5 4.6 4.5L19.4 4.5Q20.4 4.5 19.73 5.24L12.67 13.06Q12 13.8 11.33 13.06Z"), Layer::line("M7.6 8.6H16.4").width(1.8).cut(), Layer::line("M12 13.5V20.5M8 20.5H16")]);
/// Code.
pub const CODE: Icon = Icon::line("Code", "M8 7L3 12L8 17M16 7L21 12L16 17M13.7 4.5L10.3 19.5");
/// Code, off.
pub const CODE_OFF: Icon = Icon::layers("Code, off", &[Layer::line("M8 7L3 12L8 17M16 7L21 12L16 17M13.7 4.5L10.3 19.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Coffee.
pub const COFFEE: Icon = Icon::line("Coffee", "M4.7 9L16.3 9Q17 9 17 9.7L17 15.5Q17 19.5 13 19.5L8 19.5Q4 19.5 4 15.5L4 9.7Q4 9 4.7 9ZM17 10.5H18.5A2.7 2.7 0 0 1 18.5 16H17M8 3.5V5.5M12.5 3.5V5.5");
/// Coffee, off.
pub const COFFEE_OFF: Icon = Icon::layers("Coffee, off", &[Layer::line("M4.7 9L16.3 9Q17 9 17 9.7L17 15.5Q17 19.5 13 19.5L8 19.5Q4 19.5 4 15.5L4 9.7Q4 9 4.7 9ZM17 10.5H18.5A2.7 2.7 0 0 1 18.5 16H17M8 3.5V5.5M12.5 3.5V5.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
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
/// Comet.
pub const COMET: Icon = Icon::line("Comet", "M3.4 16A4.6 4.6 0 1 0 12.6 16A4.6 4.6 0 1 0 3.4 16ZM12.5 11.5L20.5 3.5M8 8L12.5 3.5M16 16L20.5 11.5");
/// Comet, filled.
pub const COMET_SOLID: Icon = Icon::layers("Comet, filled", &[Layer::solid("M3.4 16A4.6 4.6 0 1 0 12.6 16A4.6 4.6 0 1 0 3.4 16Z"), Layer::line("M3.4 16A4.6 4.6 0 1 0 12.6 16A4.6 4.6 0 1 0 3.4 16Z"), Layer::line("M12.5 11.5L20.5 3.5M8 8L12.5 3.5M16 16L20.5 11.5")]);
/// Command.
pub const COMMAND: Icon = Icon::line("Command", "M9 9V6.3A2.7 2.7 0 1 0 6.3 9H17.7A2.7 2.7 0 1 0 15 6.3V17.7A2.7 2.7 0 1 0 17.7 15H6.3A2.7 2.7 0 1 0 9 17.7Z");
/// Compass.
pub const COMPASS: Icon = Icon::line("Compass", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM15.8 8.2L13.5 13.5L8.2 15.8L10.5 10.5Z");
/// Compass, filled.
pub const COMPASS_SOLID: Icon = Icon::layers("Compass, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15.8 8.2L13.5 13.5L8.2 15.8L10.5 10.5Z").width(1.8).cut()]);
/// Cone.
pub const CONE: Icon = Icon::line("Cone", "M11 4.3Q12 2.6 13 4.3L19.5 17C19.8 19.2 16.4 20.7 12 20.7C7.6 20.7 4.2 19.2 4.5 17ZM4.7 17C5.8 18 8.6 18.3 12 18.3");
/// Cone, filled.
pub const CONE_SOLID: Icon = Icon::layers("Cone, filled", &[Layer::solid("M11 4.3Q12 2.6 13 4.3L19.5 17C19.8 19.2 16.4 20.7 12 20.7C7.6 20.7 4.2 19.2 4.5 17Z"), Layer::line("M11 4.3Q12 2.6 13 4.3L19.5 17C19.8 19.2 16.4 20.7 12 20.7C7.6 20.7 4.2 19.2 4.5 17Z"), Layer::line("M4.7 17C5.8 18 8.6 18.3 12 18.3").width(1.8).cut()]);
/// Confused.
pub const CONFUSED: Icon = Icon::line("Confused", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM9 9.7H9.1M14.9 9.7H15M9 15.8Q12 14.2 15 14.8");
/// Confused, filled.
pub const CONFUSED_SOLID: Icon = Icon::layers("Confused, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M9 9.7H9.1M14.9 9.7H15M9 15.8Q12 14.2 15 14.8").width(1.8).cut()]);
/// Contrast.
pub const CONTRAST: Icon = Icon::layers("Contrast", &[Layer::solid("M12 3A9 9 0 0 1 12 21Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 3V21")]);
/// Cookie.
pub const COOKIE: Icon = Icon::line("Cookie", "M12 3.2A8.8 8.8 0 1 0 20.8 12Q18.5 12.3 17.4 10.4Q15 10.6 14.3 8.2Q11.8 7 12 3.2ZM8.3 9.8H8.4M8.8 15.3H8.9M14.4 15.6H14.5M11.9 12.1H12");
/// Cookie, filled.
pub const COOKIE_SOLID: Icon = Icon::layers("Cookie, filled", &[Layer::solid("M12 3.2A8.8 8.8 0 1 0 20.8 12Q18.5 12.3 17.4 10.4Q15 10.6 14.3 8.2Q11.8 7 12 3.2Z"), Layer::line("M12 3.2A8.8 8.8 0 1 0 20.8 12Q18.5 12.3 17.4 10.4Q15 10.6 14.3 8.2Q11.8 7 12 3.2Z"), Layer::line("M8.3 9.8H8.4M8.8 15.3H8.9M14.4 15.6H14.5M11.9 12.1H12").width(1.8).cut()]);
/// Copy.
pub const COPY: Icon = Icon::line("Copy", "M10.5 8.5H18Q20.5 8.5 20.5 11V18Q20.5 20.5 18 20.5H11Q8.5 20.5 8.5 18V11Q8.5 8.5 11 8.5M5.5 15.5Q3.5 15.5 3.5 13.5V6Q3.5 3.5 6 3.5H13.5Q15.5 3.5 15.5 5.5");
/// Copy, filled.
pub const COPY_SOLID: Icon = Icon::layers("Copy, filled", &[Layer::solid("M10.5 8.5H18Q20.5 8.5 20.5 11V18Q20.5 20.5 18 20.5H11Q8.5 20.5 8.5 18V11Q8.5 8.5 11 8.5"), Layer::line("M10.5 8.5H18Q20.5 8.5 20.5 11V18Q20.5 20.5 18 20.5H11Q8.5 20.5 8.5 18V11Q8.5 8.5 11 8.5"), Layer::line("M5.5 15.5Q3.5 15.5 3.5 13.5V6Q3.5 3.5 6 3.5H13.5Q15.5 3.5 15.5 5.5")]);
/// Copyright.
pub const COPYRIGHT: Icon = Icon::line("Copyright", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM15 9.3A4.1 4.1 0 1 0 15 14.7");
/// Copyright, filled.
pub const COPYRIGHT_SOLID: Icon = Icon::layers("Copyright, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M15 9.3A4.1 4.1 0 1 0 15 14.7").width(1.8).cut()]);
/// Corner radius.
pub const CORNER_RADIUS: Icon = Icon::line("Corner radius", "M4 20V12Q4 4 12 4H20M9 20H9.1M14.5 20H14.6M20 20H20.1M20 14.5H20.1M20 9H20.1");
/// Card.
pub const CREDIT_CARD: Icon = Icon::line("Card", "M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5ZM2.5 9.7H21.5M6 15H9");
/// Card, problem.
pub const CREDIT_CARD_ALERT: Icon = Icon::layers("Card, problem", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Card, fast.
pub const CREDIT_CARD_BOLT: Icon = Icon::layers("Card, fast", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Card, done.
pub const CREDIT_CARD_CHECK: Icon = Icon::layers("Card, done", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Card, later.
pub const CREDIT_CARD_CLOCK: Icon = Icon::layers("Card, later", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Card, discard.
pub const CREDIT_CARD_CLOSE: Icon = Icon::layers("Card, discard", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Card, download.
pub const CREDIT_CARD_DOWNLOAD: Icon = Icon::layers("Card, download", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Card, edit.
pub const CREDIT_CARD_EDIT: Icon = Icon::layers("Card, edit", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Card, settings.
pub const CREDIT_CARD_GEAR: Icon = Icon::layers("Card, settings", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Card, help.
pub const CREDIT_CARD_HELP: Icon = Icon::layers("Card, help", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Card, link.
pub const CREDIT_CARD_LINK: Icon = Icon::layers("Card, link", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Card, locked.
pub const CREDIT_CARD_LOCK: Icon = Icon::layers("Card, locked", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Card, remove.
pub const CREDIT_CARD_MINUS: Icon = Icon::layers("Card, remove", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Card, add.
pub const CREDIT_CARD_PLUS: Icon = Icon::layers("Card, add", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Card, refresh.
pub const CREDIT_CARD_REFRESH: Icon = Icon::layers("Card, refresh", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Card, search.
pub const CREDIT_CARD_SEARCH: Icon = Icon::layers("Card, search", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Card, share.
pub const CREDIT_CARD_SHARE: Icon = Icon::layers("Card, share", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Card, filled.
pub const CREDIT_CARD_SOLID: Icon = Icon::layers("Card, filled", &[Layer::solid("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5Z"), Layer::line("M5 5H19Q21.5 5 21.5 7.5V16.5Q21.5 19 19 19H5Q2.5 19 2.5 16.5V7.5Q2.5 5 5 5Z"), Layer::line("M2.5 9.7H21.5M6 15H9").width(1.8).cut()]);
/// Card, smart.
pub const CREDIT_CARD_SPARKLE: Icon = Icon::layers("Card, smart", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Card, upload.
pub const CREDIT_CARD_UPLOAD: Icon = Icon::layers("Card, upload", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Card, person.
pub const CREDIT_CARD_USER: Icon = Icon::layers("Card, person", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 12.16Q18.46 14.26 16.36 14.26L4.6 14.26Q2.5 14.26 2.5 12.16L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.45L18.46 6.45M5.44 10.9L7.96 10.9"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Crop.
pub const CROP: Icon = Icon::line("Crop", "M6.5 2.5V15.5Q6.5 17.5 8.5 17.5H21.5M2.5 6.5H15.5Q17.5 6.5 17.5 8.5V21.5");
/// Crosshair.
pub const CROSSHAIR: Icon = Icon::line("Crosshair", "M5 12A7 7 0 1 0 19 12A7 7 0 1 0 5 12ZM12 2.8V8M12 16V21.2M2.8 12H8M16 12H21.2");
/// Crown.
pub const CROWN: Icon = Icon::line("Crown", "M3.97 7.37L7.03 10.13Q8 11 8.64 9.87L11.36 5.13C11.78 4.39 12.22 4.39 12.64 5.13L15.36 9.87Q16 11 16.97 10.13L20.03 7.37C20.45 7 20.87 7.23 20.77 7.78L19.03 17.22Q18.8 18.5 17.5 18.5L6.5 18.5Q5.2 18.5 4.97 17.22L3.23 7.78C3.13 7.23 3.55 7 3.97 7.37Z");
/// Crown, filled.
pub const CROWN_SOLID: Icon = Icon::layers("Crown, filled", &[Layer::solid("M3.97 7.37L7.03 10.13Q8 11 8.64 9.87L11.36 5.13C11.78 4.39 12.22 4.39 12.64 5.13L15.36 9.87Q16 11 16.97 10.13L20.03 7.37C20.45 7 20.87 7.23 20.77 7.78L19.03 17.22Q18.8 18.5 17.5 18.5L6.5 18.5Q5.2 18.5 4.97 17.22L3.23 7.78C3.13 7.23 3.55 7 3.97 7.37Z"), Layer::line("M3.97 7.37L7.03 10.13Q8 11 8.64 9.87L11.36 5.13C11.78 4.39 12.22 4.39 12.64 5.13L15.36 9.87Q16 11 16.97 10.13L20.03 7.37C20.45 7 20.87 7.23 20.77 7.78L19.03 17.22Q18.8 18.5 17.5 18.5L6.5 18.5Q5.2 18.5 4.97 17.22L3.23 7.78C3.13 7.23 3.55 7 3.97 7.37Z")]);
/// Crying.
pub const CRYING: Icon = Icon::line("Crying", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM7.5 10H10M14 10H16.5M8.7 10V15M15.3 10V15M11 16.5Q12 15.7 13 16.5");
/// Crying, filled.
pub const CRYING_SOLID: Icon = Icon::layers("Crying, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M7.5 10H10M14 10H16.5M8.7 10V15M15.3 10V15M11 16.5Q12 15.7 13 16.5").width(1.8).cut()]);
/// Cube.
pub const CUBE: Icon = Icon::line("Cube", "M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57ZM4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6");
/// Cube, filled.
pub const CUBE_SOLID: Icon = Icon::layers("Cube, filled", &[Layer::solid("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57Z"), Layer::line("M13.4 3.57L18.6 6.43Q20 7.2 20 8.8L20 15.2Q20 16.8 18.6 17.57L13.4 20.43Q12 21.2 10.6 20.43L5.4 17.57Q4 16.8 4 15.2L4 8.8Q4 7.2 5.4 6.43L10.6 3.57Q12 2.8 13.4 3.57Z"), Layer::line("M4.5 7.6L12 11.8L19.5 7.6M12 11.8V20.6").width(1.8).cut()]);
/// Cupcake.
pub const CUPCAKE: Icon = Icon::line("Cupcake", "M5 12.5C3.2 10.6 4.6 7.9 7 8C7.2 5.3 9.4 3.5 12 3.5C14.6 3.5 16.8 5.3 17 8C19.4 7.9 20.8 10.6 19 12.5H18.2L16.9 19.2Q16.6 20.7 15.1 20.7H8.9Q7.4 20.7 7.1 19.2L5.8 12.5ZM5 12.5H19M10 15.7L10.3 17.7M14 15.7L13.7 17.7");
/// Cupcake, filled.
pub const CUPCAKE_SOLID: Icon = Icon::layers("Cupcake, filled", &[Layer::solid("M5 12.5C3.2 10.6 4.6 7.9 7 8C7.2 5.3 9.4 3.5 12 3.5C14.6 3.5 16.8 5.3 17 8C19.4 7.9 20.8 10.6 19 12.5H18.2L16.9 19.2Q16.6 20.7 15.1 20.7H8.9Q7.4 20.7 7.1 19.2L5.8 12.5Z"), Layer::line("M5 12.5C3.2 10.6 4.6 7.9 7 8C7.2 5.3 9.4 3.5 12 3.5C14.6 3.5 16.8 5.3 17 8C19.4 7.9 20.8 10.6 19 12.5H18.2L16.9 19.2Q16.6 20.7 15.1 20.7H8.9Q7.4 20.7 7.1 19.2L5.8 12.5Z"), Layer::line("M5 12.5H19M10 15.7L10.3 17.7M14 15.7L13.7 17.7").width(1.8).cut()]);
/// Pointer.
pub const CURSOR: Icon = Icon::line("Pointer", "M5.49 4.09L19.01 9.41C19.78 9.72 19.8 10.32 19.05 10.67L14.75 12.63Q13.3 13.3 12.63 14.75L10.67 19.05C10.34 19.77 9.73 19.74 9.47 18.99L4.53 5.01C4.24 4.18 4.67 3.77 5.49 4.09Z");
/// Pointer, filled.
pub const CURSOR_SOLID: Icon = Icon::layers("Pointer, filled", &[Layer::solid("M5.49 4.09L19.01 9.41C19.78 9.72 19.8 10.32 19.05 10.67L14.75 12.63Q13.3 13.3 12.63 14.75L10.67 19.05C10.34 19.77 9.73 19.74 9.47 18.99L4.53 5.01C4.24 4.18 4.67 3.77 5.49 4.09Z"), Layer::line("M5.49 4.09L19.01 9.41C19.78 9.72 19.8 10.32 19.05 10.67L14.75 12.63Q13.3 13.3 12.63 14.75L10.67 19.05C10.34 19.77 9.73 19.74 9.47 18.99L4.53 5.01C4.24 4.18 4.67 3.77 5.49 4.09Z")]);
/// Curve.
pub const CURVE: Icon = Icon::line("Curve", "M10.6 3.6H13.4Q14.4 3.6 14.4 4.6V7.4Q14.4 8.4 13.4 8.4H10.6Q9.6 8.4 9.6 7.4V4.6Q9.6 3.6 10.6 3.6ZM3.8 15.8H6.6Q7.6 15.8 7.6 16.8V19.6Q7.6 20.6 6.6 20.6H3.8Q2.8 20.6 2.8 19.6V16.8Q2.8 15.8 3.8 15.8ZM17.4 15.8H20.2Q21.2 15.8 21.2 16.8V19.6Q21.2 20.6 20.2 20.6H17.4Q16.4 20.6 16.4 19.6V16.8Q16.4 15.8 17.4 15.8ZM9.6 6H4.3M14.4 6H19.7M5.2 15.8C5.2 11.3 6.8 8.3 9.6 7.4M18.8 15.8C18.8 11.3 17.2 8.3 14.4 7.4");
/// Curve, filled.
pub const CURVE_SOLID: Icon = Icon::layers("Curve, filled", &[Layer::solid("M10.6 3.6H13.4Q14.4 3.6 14.4 4.6V7.4Q14.4 8.4 13.4 8.4H10.6Q9.6 8.4 9.6 7.4V4.6Q9.6 3.6 10.6 3.6ZM3.8 15.8H6.6Q7.6 15.8 7.6 16.8V19.6Q7.6 20.6 6.6 20.6H3.8Q2.8 20.6 2.8 19.6V16.8Q2.8 15.8 3.8 15.8ZM17.4 15.8H20.2Q21.2 15.8 21.2 16.8V19.6Q21.2 20.6 20.2 20.6H17.4Q16.4 20.6 16.4 19.6V16.8Q16.4 15.8 17.4 15.8Z"), Layer::line("M10.6 3.6H13.4Q14.4 3.6 14.4 4.6V7.4Q14.4 8.4 13.4 8.4H10.6Q9.6 8.4 9.6 7.4V4.6Q9.6 3.6 10.6 3.6ZM3.8 15.8H6.6Q7.6 15.8 7.6 16.8V19.6Q7.6 20.6 6.6 20.6H3.8Q2.8 20.6 2.8 19.6V16.8Q2.8 15.8 3.8 15.8ZM17.4 15.8H20.2Q21.2 15.8 21.2 16.8V19.6Q21.2 20.6 20.2 20.6H17.4Q16.4 20.6 16.4 19.6V16.8Q16.4 15.8 17.4 15.8Z"), Layer::line("M9.6 6H4.3M14.4 6H19.7M5.2 15.8C5.2 11.3 6.8 8.3 9.6 7.4M18.8 15.8C18.8 11.3 17.2 8.3 14.4 7.4")]);
/// Cut.
pub const CUT: Icon = Icon::line("Cut", "M3.5 6.5A3 3 0 1 0 9.5 6.5A3 3 0 1 0 3.5 6.5ZM3.5 17.5A3 3 0 1 0 9.5 17.5A3 3 0 1 0 3.5 17.5ZM8.9 8.4L20 17.5M8.9 15.6L20 6.5");
/// Cylinder.
pub const CYLINDER: Icon = Icon::line("Cylinder", "M5 6.3C5 4.5 8 3.2 12 3.2C16 3.2 19 4.5 19 6.3V17.7C19 19.5 16 20.8 12 20.8C8 20.8 5 19.5 5 17.7ZM5 6.3C5 8.1 8 9.4 12 9.4C16 9.4 19 8.1 19 6.3");
/// Cylinder, filled.
pub const CYLINDER_SOLID: Icon = Icon::layers("Cylinder, filled", &[Layer::solid("M5 6.3C5 4.5 8 3.2 12 3.2C16 3.2 19 4.5 19 6.3V17.7C19 19.5 16 20.8 12 20.8C8 20.8 5 19.5 5 17.7Z"), Layer::line("M5 6.3C5 4.5 8 3.2 12 3.2C16 3.2 19 4.5 19 6.3V17.7C19 19.5 16 20.8 12 20.8C8 20.8 5 19.5 5 17.7Z"), Layer::line("M5 6.3C5 8.1 8 9.4 12 9.4C16 9.4 19 8.1 19 6.3").width(1.8).cut()]);
/// Dashboard.
pub const DASHBOARD: Icon = Icon::line("Dashboard", "M5.3 3.5H8.2Q10 3.5 10 5.3V10.2Q10 12 8.2 12H5.3Q3.5 12 3.5 10.2V5.3Q3.5 3.5 5.3 3.5ZM15.5 3.5H19Q20.5 3.5 20.5 5V7Q20.5 8.5 19 8.5H15.5Q14 8.5 14 7V5Q14 3.5 15.5 3.5ZM5 16H8.5Q10 16 10 17.5V19Q10 20.5 8.5 20.5H5Q3.5 20.5 3.5 19V17.5Q3.5 16 5 16ZM15.8 12H18.7Q20.5 12 20.5 13.8V18.7Q20.5 20.5 18.7 20.5H15.8Q14 20.5 14 18.7V13.8Q14 12 15.8 12Z");
/// Dashboard, filled.
pub const DASHBOARD_SOLID: Icon = Icon::layers("Dashboard, filled", &[Layer::solid("M5.3 3.5H8.2Q10 3.5 10 5.3V10.2Q10 12 8.2 12H5.3Q3.5 12 3.5 10.2V5.3Q3.5 3.5 5.3 3.5ZM15.5 3.5H19Q20.5 3.5 20.5 5V7Q20.5 8.5 19 8.5H15.5Q14 8.5 14 7V5Q14 3.5 15.5 3.5ZM5 16H8.5Q10 16 10 17.5V19Q10 20.5 8.5 20.5H5Q3.5 20.5 3.5 19V17.5Q3.5 16 5 16ZM15.8 12H18.7Q20.5 12 20.5 13.8V18.7Q20.5 20.5 18.7 20.5H15.8Q14 20.5 14 18.7V13.8Q14 12 15.8 12Z"), Layer::line("M5.3 3.5H8.2Q10 3.5 10 5.3V10.2Q10 12 8.2 12H5.3Q3.5 12 3.5 10.2V5.3Q3.5 3.5 5.3 3.5ZM15.5 3.5H19Q20.5 3.5 20.5 5V7Q20.5 8.5 19 8.5H15.5Q14 8.5 14 7V5Q14 3.5 15.5 3.5ZM5 16H8.5Q10 16 10 17.5V19Q10 20.5 8.5 20.5H5Q3.5 20.5 3.5 19V17.5Q3.5 16 5 16ZM15.8 12H18.7Q20.5 12 20.5 13.8V18.7Q20.5 20.5 18.7 20.5H15.8Q14 20.5 14 18.7V13.8Q14 12 15.8 12Z")]);
/// Database.
pub const DATABASE: Icon = Icon::line("Database", "M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12");
/// Database, problem.
pub const DATABASE_ALERT: Icon = Icon::layers("Database, problem", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Database, fast.
pub const DATABASE_BOLT: Icon = Icon::layers("Database, fast", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Database, done.
pub const DATABASE_CHECK: Icon = Icon::layers("Database, done", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Database, later.
pub const DATABASE_CLOCK: Icon = Icon::layers("Database, later", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Database, discard.
pub const DATABASE_CLOSE: Icon = Icon::layers("Database, discard", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Database, download.
pub const DATABASE_DOWNLOAD: Icon = Icon::layers("Database, download", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Database, edit.
pub const DATABASE_EDIT: Icon = Icon::layers("Database, edit", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Database, settings.
pub const DATABASE_GEAR: Icon = Icon::layers("Database, settings", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Database, help.
pub const DATABASE_HELP: Icon = Icon::layers("Database, help", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Database, link.
pub const DATABASE_LINK: Icon = Icon::layers("Database, link", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Database, locked.
pub const DATABASE_LOCK: Icon = Icon::layers("Database, locked", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Database, remove.
pub const DATABASE_MINUS: Icon = Icon::layers("Database, remove", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Database, off.
pub const DATABASE_OFF: Icon = Icon::layers("Database, off", &[Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18ZM4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Database, add.
pub const DATABASE_PLUS: Icon = Icon::layers("Database, add", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Database, refresh.
pub const DATABASE_REFRESH: Icon = Icon::layers("Database, refresh", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Database, search.
pub const DATABASE_SEARCH: Icon = Icon::layers("Database, search", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Database, share.
pub const DATABASE_SHARE: Icon = Icon::layers("Database, share", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Database, filled.
pub const DATABASE_SOLID: Icon = Icon::layers("Database, filled", &[Layer::solid("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18Z"), Layer::line("M4.5 6A7.5 2.8 0 0 1 19.5 6V18A7.5 2.8 0 0 1 4.5 18Z"), Layer::line("M4.5 6A7.5 2.8 0 0 0 19.5 6M4.5 12A7.5 2.8 0 0 0 19.5 12").width(1.8).cut()]);
/// Database, smart.
pub const DATABASE_SPARKLE: Icon = Icon::layers("Database, smart", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Database, upload.
pub const DATABASE_UPLOAD: Icon = Icon::layers("Database, upload", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Database, person.
pub const DATABASE_USER: Icon = Icon::layers("Database, person", &[Layer::line("M2.5 4.85A6.3 2.35 0 0 1 15.1 4.85L15.1 14.93A6.3 2.35 0 0 1 2.5 14.93ZM2.5 4.85A6.3 2.35 0 0 0 15.1 4.85M2.5 9.89A6.3 2.35 0 0 0 15.1 9.89"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Desk.
pub const DESK: Icon = Icon::line("Desk", "M4.2 6H19.8Q21 6 21 7.2V9Q21 10.2 19.8 10.2H4.2Q3 10.2 3 9V7.2Q3 6 4.2 6ZM5 10.2V19.5M19 10.2V19.5M12.5 10.2V15H19");
/// Desk, filled.
pub const DESK_SOLID: Icon = Icon::layers("Desk, filled", &[Layer::solid("M4.2 6H19.8Q21 6 21 7.2V9Q21 10.2 19.8 10.2H4.2Q3 10.2 3 9V7.2Q3 6 4.2 6Z"), Layer::line("M4.2 6H19.8Q21 6 21 7.2V9Q21 10.2 19.8 10.2H4.2Q3 10.2 3 9V7.2Q3 6 4.2 6Z"), Layer::line("M5 10.2V19.5M19 10.2V19.5M12.5 10.2V15H19")]);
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
pub const DISPLAY_ALERT: Icon = Icon::layers("Display, problem", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Display, fast.
pub const DISPLAY_BOLT: Icon = Icon::layers("Display, fast", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Display, done.
pub const DISPLAY_CHECK: Icon = Icon::layers("Display, done", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Display, later.
pub const DISPLAY_CLOCK: Icon = Icon::layers("Display, later", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Display, discard.
pub const DISPLAY_CLOSE: Icon = Icon::layers("Display, discard", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Display, download.
pub const DISPLAY_DOWNLOAD: Icon = Icon::layers("Display, download", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Display, edit.
pub const DISPLAY_EDIT: Icon = Icon::layers("Display, edit", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Display, settings.
pub const DISPLAY_GEAR: Icon = Icon::layers("Display, settings", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Display, help.
pub const DISPLAY_HELP: Icon = Icon::layers("Display, help", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Display, link.
pub const DISPLAY_LINK: Icon = Icon::layers("Display, link", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Display, locked.
pub const DISPLAY_LOCK: Icon = Icon::layers("Display, locked", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Display, remove.
pub const DISPLAY_MINUS: Icon = Icon::layers("Display, remove", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Display, off.
pub const DISPLAY_OFF: Icon = Icon::layers("Display, off", &[Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4ZM12 16.5V20.5M8 20.5H16"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Display, add.
pub const DISPLAY_PLUS: Icon = Icon::layers("Display, add", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Display, refresh.
pub const DISPLAY_REFRESH: Icon = Icon::layers("Display, refresh", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Display, search.
pub const DISPLAY_SEARCH: Icon = Icon::layers("Display, search", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Display, share.
pub const DISPLAY_SHARE: Icon = Icon::layers("Display, share", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Display, filled.
pub const DISPLAY_SOLID: Icon = Icon::layers("Display, filled", &[Layer::solid("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4Z"), Layer::line("M5 4H19Q21 4 21 6V14.5Q21 16.5 19 16.5H5Q3 16.5 3 14.5V6Q3 4 5 4Z"), Layer::line("M12 16.5V20.5M8 20.5H16")]);
/// Display, smart.
pub const DISPLAY_SPARKLE: Icon = Icon::layers("Display, smart", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Display, upload.
pub const DISPLAY_UPLOAD: Icon = Icon::layers("Display, upload", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Display, person.
pub const DISPLAY_USER: Icon = Icon::layers("Display, person", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 11.32Q17.62 13 15.94 13L4.18 13Q2.5 13 2.5 11.32L2.5 4.18Q2.5 2.5 4.18 2.5ZM10.06 13L10.06 16.36M6.7 16.36L13.42 16.36"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Same space across.
pub const DISTRIBUTE_HORIZONTAL: Icon = Icon::line("Same space across", "M10.7 6.5H13.3Q14.3 6.5 14.3 7.5V16.5Q14.3 17.5 13.3 17.5H10.7Q9.7 17.5 9.7 16.5V7.5Q9.7 6.5 10.7 6.5ZM4 3.7V20.3M20 3.7V20.3");
/// Same space across, filled.
pub const DISTRIBUTE_HORIZONTAL_SOLID: Icon = Icon::layers("Same space across, filled", &[Layer::solid("M10.7 6.5H13.3Q14.3 6.5 14.3 7.5V16.5Q14.3 17.5 13.3 17.5H10.7Q9.7 17.5 9.7 16.5V7.5Q9.7 6.5 10.7 6.5Z"), Layer::line("M10.7 6.5H13.3Q14.3 6.5 14.3 7.5V16.5Q14.3 17.5 13.3 17.5H10.7Q9.7 17.5 9.7 16.5V7.5Q9.7 6.5 10.7 6.5Z"), Layer::line("M4 3.7V20.3M20 3.7V20.3")]);
/// Same space down.
pub const DISTRIBUTE_VERTICAL: Icon = Icon::line("Same space down", "M7.5 9.7H16.5Q17.5 9.7 17.5 10.7V13.3Q17.5 14.3 16.5 14.3H7.5Q6.5 14.3 6.5 13.3V10.7Q6.5 9.7 7.5 9.7ZM3.7 4H20.3M3.7 20H20.3");
/// Same space down, filled.
pub const DISTRIBUTE_VERTICAL_SOLID: Icon = Icon::layers("Same space down, filled", &[Layer::solid("M7.5 9.7H16.5Q17.5 9.7 17.5 10.7V13.3Q17.5 14.3 16.5 14.3H7.5Q6.5 14.3 6.5 13.3V10.7Q6.5 9.7 7.5 9.7Z"), Layer::line("M7.5 9.7H16.5Q17.5 9.7 17.5 10.7V13.3Q17.5 14.3 16.5 14.3H7.5Q6.5 14.3 6.5 13.3V10.7Q6.5 9.7 7.5 9.7Z"), Layer::line("M3.7 4H20.3M3.7 20H20.3")]);
/// Divide.
pub const DIVIDE: Icon = Icon::line("Divide", "M5 12H19M12 6.5H12.1M12 17.5H12.1");
/// Dizzy.
pub const DIZZY: Icon = Icon::line("Dizzy", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM7.7 8.5L10 10.8M10 8.5L7.7 10.8M14 8.5L16.3 10.8M16.3 8.5L14 10.8M10 15.7H14");
/// Dizzy, filled.
pub const DIZZY_SOLID: Icon = Icon::layers("Dizzy, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M7.7 8.5L10 10.8M10 8.5L7.7 10.8M14 8.5L16.3 10.8M16.3 8.5L14 10.8M10 15.7H14").width(1.8).cut()]);
/// DNA.
pub const DNA: Icon = Icon::line("DNA", "M7 3Q7 8 12 12T17 21M17 3Q17 8 12 12T7 21M8.5 6.3H15.5M8.5 17.7H15.5");
/// Document.
pub const DOCUMENT: Icon = Icon::line("Document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5");
/// Document, problem.
pub const DOCUMENT_ALERT: Icon = Icon::layers("Document, problem", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Document, fast.
pub const DOCUMENT_BOLT: Icon = Icon::layers("Document, fast", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Report.
pub const DOCUMENT_CHART: Icon = Icon::line("Report", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M9 17V14.5M12 17V11M15 17V13");
/// Report, filled.
pub const DOCUMENT_CHART_SOLID: Icon = Icon::layers("Report, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M9 17V14.5M12 17V11M15 17V13").width(1.8).cut()]);
/// Document, done.
pub const DOCUMENT_CHECK: Icon = Icon::layers("Document, done", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Document, later.
pub const DOCUMENT_CLOCK: Icon = Icon::layers("Document, later", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Document, discard.
pub const DOCUMENT_CLOSE: Icon = Icon::layers("Document, discard", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Code document.
pub const DOCUMENT_CODE: Icon = Icon::line("Code document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M10 11.5L7.8 14L10 16.5M14 11.5L16.2 14L14 16.5");
/// Code document, filled.
pub const DOCUMENT_CODE_SOLID: Icon = Icon::layers("Code document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M10 11.5L7.8 14L10 16.5M14 11.5L16.2 14L14 16.5").width(1.8).cut()]);
/// Document, download.
pub const DOCUMENT_DOWNLOAD: Icon = Icon::layers("Document, download", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Document, edit.
pub const DOCUMENT_EDIT: Icon = Icon::layers("Document, edit", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Document, settings.
pub const DOCUMENT_GEAR: Icon = Icon::layers("Document, settings", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Document, favorite.
pub const DOCUMENT_HEART: Icon = Icon::layers("Document, favorite", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Document, help.
pub const DOCUMENT_HELP: Icon = Icon::layers("Document, help", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Document, link.
pub const DOCUMENT_LINK: Icon = Icon::layers("Document, link", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Locked document.
pub const DOCUMENT_LOCK: Icon = Icon::line("Locked document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M9.7 13H14.3Q15.3 13 15.3 14V16.7Q15.3 17.7 14.3 17.7H9.7Q8.7 17.7 8.7 16.7V14Q8.7 13 9.7 13ZM10.2 13V11.8A1.8 1.8 0 0 1 13.8 11.8V13");
/// Locked document, filled.
pub const DOCUMENT_LOCK_SOLID: Icon = Icon::layers("Locked document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M9.7 13H14.3Q15.3 13 15.3 14V16.7Q15.3 17.7 14.3 17.7H9.7Q8.7 17.7 8.7 16.7V14Q8.7 13 9.7 13ZM10.2 13V11.8A1.8 1.8 0 0 1 13.8 11.8V13").width(1.8).cut()]);
/// Document, remove.
pub const DOCUMENT_MINUS: Icon = Icon::layers("Document, remove", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Music document.
pub const DOCUMENT_MUSIC: Icon = Icon::line("Music document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M8.3 16A1.3 1.3 0 1 0 10.9 16A1.3 1.3 0 1 0 8.3 16ZM10.9 16V11.5L14.5 10.7");
/// Music document, filled.
pub const DOCUMENT_MUSIC_SOLID: Icon = Icon::layers("Music document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M8.3 16A1.3 1.3 0 1 0 10.9 16A1.3 1.3 0 1 0 8.3 16ZM10.9 16V11.5L14.5 10.7").width(1.8).cut()]);
/// Document, off.
pub const DOCUMENT_OFF: Icon = Icon::layers("Document, off", &[Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Document, add.
pub const DOCUMENT_PLUS: Icon = Icon::layers("Document, add", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Document, refresh.
pub const DOCUMENT_REFRESH: Icon = Icon::layers("Document, refresh", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Document, search.
pub const DOCUMENT_SEARCH: Icon = Icon::layers("Document, search", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Document, share.
pub const DOCUMENT_SHARE: Icon = Icon::layers("Document, share", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Document, filled.
pub const DOCUMENT_SOLID: Icon = Icon::layers("Document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3Z"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3Z"), Layer::line("M13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5").width(1.8).cut()]);
/// Document, smart.
pub const DOCUMENT_SPARKLE: Icon = Icon::layers("Document, smart", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Document, with a star.
pub const DOCUMENT_STAR: Icon = Icon::layers("Document, with a star", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Text document.
pub const DOCUMENT_TEXT: Icon = Icon::line("Text document", "M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5M8.5 12.5H15.5M8.5 16.5H13");
/// Text document, filled.
pub const DOCUMENT_TEXT_SOLID: Icon = Icon::layers("Text document, filled", &[Layer::solid("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M7 3L12.6 3Q13.5 3 14.14 3.64L18.36 7.86Q19 8.5 19 9.4L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM13.5 3L13.5 7.6Q13.5 8.5 14.4 8.5L19 8.5"), Layer::line("M8.5 12.5H15.5M8.5 16.5H13").width(1.8).cut()]);
/// Document, upload.
pub const DOCUMENT_UPLOAD: Icon = Icon::layers("Document, upload", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Document, person.
pub const DOCUMENT_USER: Icon = Icon::layers("Document, person", &[Layer::line("M4.18 2.5L8.88 2.5Q9.64 2.5 10.18 3.04L13.72 6.58Q14.26 7.12 14.26 7.88L14.26 15.94Q14.26 17.62 12.58 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 4.18Q2.5 2.5 4.18 2.5ZM9.64 2.5L9.64 6.36Q9.64 7.12 10.4 7.12L14.26 7.12"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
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
/// Domino.
pub const DOMINO: Icon = Icon::line("Domino", "M9 2.8H15Q17.5 2.8 17.5 5.3V18.7Q17.5 21.2 15 21.2H9Q6.5 21.2 6.5 18.7V5.3Q6.5 2.8 9 2.8ZM6.5 12H17.5M12 7.4H12.1M9.8 15H9.9M14.1 18.2H14.2");
/// Domino, filled.
pub const DOMINO_SOLID: Icon = Icon::layers("Domino, filled", &[Layer::solid("M9 2.8H15Q17.5 2.8 17.5 5.3V18.7Q17.5 21.2 15 21.2H9Q6.5 21.2 6.5 18.7V5.3Q6.5 2.8 9 2.8Z"), Layer::line("M9 2.8H15Q17.5 2.8 17.5 5.3V18.7Q17.5 21.2 15 21.2H9Q6.5 21.2 6.5 18.7V5.3Q6.5 2.8 9 2.8Z"), Layer::line("M6.5 12H17.5M12 7.4H12.1M9.8 15H9.9M14.1 18.2H14.2").width(1.8).cut()]);
/// Donut.
pub const DONUT: Icon = Icon::line("Donut", "M3.1 12A8.9 8.9 0 1 0 20.9 12A8.9 8.9 0 1 0 3.1 12ZM9.5 12A2.5 2.5 0 1 0 14.5 12A2.5 2.5 0 1 0 9.5 12ZM7.3 8.6L8.2 9.4M15.6 7.4L15 8.5M17.3 14.4L16 14M8.8 16.8L9.5 15.8");
/// Ring chart.
pub const DONUT_CHART: Icon = Icon::line("Ring chart", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8.5 12A3.5 3.5 0 1 0 15.5 12A3.5 3.5 0 1 0 8.5 12ZM12 3V8.5M15.2 13.5L20.3 15.7");
/// Donut, filled.
pub const DONUT_SOLID: Icon = Icon::layers("Donut, filled", &[Layer::solid("M3.1 12A8.9 8.9 0 1 0 20.9 12A8.9 8.9 0 1 0 3.1 12Z"), Layer::line("M3.1 12A8.9 8.9 0 1 0 20.9 12A8.9 8.9 0 1 0 3.1 12Z"), Layer::line("M7.3 8.6L8.2 9.4M15.6 7.4L15 8.5M17.3 14.4L16 14M8.8 16.8L9.5 15.8").width(1.8).cut(), Layer::solid("M9.5 12A2.5 2.5 0 1 0 14.5 12A2.5 2.5 0 1 0 9.5 12Z").cut()]);
/// Door.
pub const DOOR: Icon = Icon::line("Door", "M6.5 20.5V5.5Q6.5 3.5 8.5 3.5H15.5Q17.5 3.5 17.5 5.5V20.5ZM14 12.5H14.1M3.5 20.5H20.5");
/// Door, filled.
pub const DOOR_SOLID: Icon = Icon::layers("Door, filled", &[Layer::solid("M6.5 20.5V5.5Q6.5 3.5 8.5 3.5H15.5Q17.5 3.5 17.5 5.5V20.5Z"), Layer::line("M6.5 20.5V5.5Q6.5 3.5 8.5 3.5H15.5Q17.5 3.5 17.5 5.5V20.5Z"), Layer::line("M14 12.5H14.1").width(1.8).cut(), Layer::line("M3.5 20.5H20.5")]);
/// Download.
pub const DOWNLOAD: Icon = Icon::line("Download", "M12 3.5V15M7.5 10.8L12 15.2L16.5 10.8M4.5 20H19.5");
/// Drag.
pub const DRAG: Icon = Icon::line("Drag", "M9 6H9.1M9 12H9.1M9 18H9.1M15 6H15.1M15 12H15.1M15 18H15.1");
/// Dress.
pub const DRESS: Icon = Icon::line("Dress", "M8.3 3.3L10.3 5.8H13.7L15.7 3.3L16.5 8.3L14.6 11.5L18.8 19.3Q15.7 20.8 12 20.8T5.2 19.3L9.4 11.5L7.5 8.3ZM9.4 11.5H14.6");
/// Dress, filled.
pub const DRESS_SOLID: Icon = Icon::layers("Dress, filled", &[Layer::solid("M8.3 3.3L10.3 5.8H13.7L15.7 3.3L16.5 8.3L14.6 11.5L18.8 19.3Q15.7 20.8 12 20.8T5.2 19.3L9.4 11.5L7.5 8.3Z"), Layer::line("M8.3 3.3L10.3 5.8H13.7L15.7 3.3L16.5 8.3L14.6 11.5L18.8 19.3Q15.7 20.8 12 20.8T5.2 19.3L9.4 11.5L7.5 8.3Z"), Layer::line("M9.4 11.5H14.6").width(1.8).cut()]);
/// Drill.
pub const DRILL: Icon = Icon::line("Drill", "M4 4.5H14Q16.3 4.5 16.3 6.8V8.7Q16.3 11 14 11H11.3L12.6 17H6.9L5.6 11H4ZM8 7.7H11.5M16.3 7.7H21M5.5 20.5H14.5");
/// Drill, filled.
pub const DRILL_SOLID: Icon = Icon::layers("Drill, filled", &[Layer::solid("M4 4.5H14Q16.3 4.5 16.3 6.8V8.7Q16.3 11 14 11H11.3L12.6 17H6.9L5.6 11H4Z"), Layer::line("M4 4.5H14Q16.3 4.5 16.3 6.8V8.7Q16.3 11 14 11H11.3L12.6 17H6.9L5.6 11H4Z"), Layer::line("M8 7.7H11.5").width(1.8).cut(), Layer::line("M16.3 7.7H21M5.5 20.5H14.5")]);
/// Drive.
pub const DRIVE: Icon = Icon::line("Drive", "M3 13.5L6 5.8Q6.5 4.5 7.9 4.5H16.1Q17.5 4.5 18 5.8L21 13.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5ZM3 13.5H21M7 16.5H7.1M11 16.5H17");
/// Drive, filled.
pub const DRIVE_SOLID: Icon = Icon::layers("Drive, filled", &[Layer::solid("M3 13.5L6 5.8Q6.5 4.5 7.9 4.5H16.1Q17.5 4.5 18 5.8L21 13.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5Z"), Layer::line("M3 13.5L6 5.8Q6.5 4.5 7.9 4.5H16.1Q17.5 4.5 18 5.8L21 13.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5Z"), Layer::line("M3 13.5H21M7 16.5H7.1M11 16.5H17").width(1.8).cut()]);
/// Drone.
pub const DRONE: Icon = Icon::line("Drone", "M10.7 9H13.3Q15.3 9 15.3 11V13Q15.3 15 13.3 15H10.7Q8.7 15 8.7 13V11Q8.7 9 10.7 9ZM3 5.6A2.6 2.6 0 1 0 8.2 5.6A2.6 2.6 0 1 0 3 5.6ZM15.8 5.6A2.6 2.6 0 1 0 21 5.6A2.6 2.6 0 1 0 15.8 5.6ZM3 18.4A2.6 2.6 0 1 0 8.2 18.4A2.6 2.6 0 1 0 3 18.4ZM15.8 18.4A2.6 2.6 0 1 0 21 18.4A2.6 2.6 0 1 0 15.8 18.4ZM7.5 7.5L9.3 9.5M16.5 7.5L14.7 9.5M7.5 16.5L9.3 14.5M16.5 16.5L14.7 14.5");
/// Drone, filled.
pub const DRONE_SOLID: Icon = Icon::layers("Drone, filled", &[Layer::solid("M10.7 9H13.3Q15.3 9 15.3 11V13Q15.3 15 13.3 15H10.7Q8.7 15 8.7 13V11Q8.7 9 10.7 9Z"), Layer::line("M10.7 9H13.3Q15.3 9 15.3 11V13Q15.3 15 13.3 15H10.7Q8.7 15 8.7 13V11Q8.7 9 10.7 9Z"), Layer::line("M3 5.6A2.6 2.6 0 1 0 8.2 5.6A2.6 2.6 0 1 0 3 5.6ZM15.8 5.6A2.6 2.6 0 1 0 21 5.6A2.6 2.6 0 1 0 15.8 5.6ZM3 18.4A2.6 2.6 0 1 0 8.2 18.4A2.6 2.6 0 1 0 3 18.4ZM15.8 18.4A2.6 2.6 0 1 0 21 18.4A2.6 2.6 0 1 0 15.8 18.4ZM7.5 7.5L9.3 9.5M16.5 7.5L14.7 9.5M7.5 16.5L9.3 14.5M16.5 16.5L14.7 14.5")]);
/// Drop.
pub const DROP: Icon = Icon::solid("Drop", "M10.38 3.63C8.09 6.65 5 11.32 5 14.7C5 18.57 8.13 21.7 12 21.7C15.87 21.7 19 18.57 19 14.7C19 11.32 15.91 6.65 13.62 3.63Q12 1.6 10.38 3.63Z");
/// Drop, outline.
pub const DROP_LINE: Icon = Icon::line("Drop, outline", "M10.54 4.47C8.48 7.19 5.7 11.39 5.7 14.43C5.7 17.91 8.52 20.73 12 20.73C15.48 20.73 18.3 17.91 18.3 14.43C18.3 11.39 15.52 7.19 13.46 4.47Q12 2.64 10.54 4.47Z");
/// Drop, off.
pub const DROP_OFF: Icon = Icon::layers("Drop, off", &[Layer::solid("M10.38 3.63C8.09 6.65 5 11.32 5 14.7C5 18.57 8.13 21.7 12 21.7C15.87 21.7 19 18.57 19 14.7C19 11.32 15.91 6.65 13.62 3.63Q12 1.6 10.38 3.63Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Drops.
pub const DROPS: Icon = Icon::line("Drops", "M9 7.5C7 10.5 4 12.8 4 15.6C4 18.5 6.2 20.5 9 20.5C11.8 20.5 14 18.5 14 15.6C14 12.8 11 10.5 9 7.5ZM17.2 3.2C16 5 14.3 6.3 14.3 8C14.3 9.7 15.6 10.9 17.2 10.9C18.8 10.9 20.1 9.7 20.1 8C20.1 6.3 18.4 5 17.2 3.2Z");
/// Drops, filled.
pub const DROPS_SOLID: Icon = Icon::layers("Drops, filled", &[Layer::solid("M9 7.5C7 10.5 4 12.8 4 15.6C4 18.5 6.2 20.5 9 20.5C11.8 20.5 14 18.5 14 15.6C14 12.8 11 10.5 9 7.5ZM17.2 3.2C16 5 14.3 6.3 14.3 8C14.3 9.7 15.6 10.9 17.2 10.9C18.8 10.9 20.1 9.7 20.1 8C20.1 6.3 18.4 5 17.2 3.2Z"), Layer::line("M9 7.5C7 10.5 4 12.8 4 15.6C4 18.5 6.2 20.5 9 20.5C11.8 20.5 14 18.5 14 15.6C14 12.8 11 10.5 9 7.5ZM17.2 3.2C16 5 14.3 6.3 14.3 8C14.3 9.7 15.6 10.9 17.2 10.9C18.8 10.9 20.1 9.7 20.1 8C20.1 6.3 18.4 5 17.2 3.2Z")]);
/// Drum.
pub const DRUM: Icon = Icon::line("Drum", "M3.5 9C3.5 6.9 7 5.5 12 5.5C17 5.5 20.5 6.9 20.5 9V16C20.5 18.3 17 19.8 12 19.8C7 19.8 3.5 18.3 3.5 16ZM3.5 9C3.5 11 7 12.5 12 12.5C17 12.5 20.5 11 20.5 9M8.2 12.3V19.3M15.8 12.3V19.3");
/// Drum, filled.
pub const DRUM_SOLID: Icon = Icon::layers("Drum, filled", &[Layer::solid("M3.5 9C3.5 6.9 7 5.5 12 5.5C17 5.5 20.5 6.9 20.5 9V16C20.5 18.3 17 19.8 12 19.8C7 19.8 3.5 18.3 3.5 16Z"), Layer::line("M3.5 9C3.5 6.9 7 5.5 12 5.5C17 5.5 20.5 6.9 20.5 9V16C20.5 18.3 17 19.8 12 19.8C7 19.8 3.5 18.3 3.5 16Z"), Layer::line("M3.5 9C3.5 11 7 12.5 12 12.5C17 12.5 20.5 11 20.5 9M8.2 12.3V19.3M15.8 12.3V19.3").width(1.8).cut()]);
/// Fitness.
pub const DUMBBELL: Icon = Icon::line("Fitness", "M6.3 6H7.2Q8.5 6 8.5 7.3V16.7Q8.5 18 7.2 18H6.3Q5 18 5 16.7V7.3Q5 6 6.3 6ZM16.8 6H17.7Q19 6 19 7.3V16.7Q19 18 17.7 18H16.8Q15.5 18 15.5 16.7V7.3Q15.5 6 16.8 6ZM8.5 12H15.5M2.3 10V14M21.7 10V14");
/// Fitness, filled.
pub const DUMBBELL_SOLID: Icon = Icon::layers("Fitness, filled", &[Layer::solid("M6.3 6H7.2Q8.5 6 8.5 7.3V16.7Q8.5 18 7.2 18H6.3Q5 18 5 16.7V7.3Q5 6 6.3 6ZM16.8 6H17.7Q19 6 19 7.3V16.7Q19 18 17.7 18H16.8Q15.5 18 15.5 16.7V7.3Q15.5 6 16.8 6Z"), Layer::line("M6.3 6H7.2Q8.5 6 8.5 7.3V16.7Q8.5 18 7.2 18H6.3Q5 18 5 16.7V7.3Q5 6 6.3 6ZM16.8 6H17.7Q19 6 19 7.3V16.7Q19 18 17.7 18H16.8Q15.5 18 15.5 16.7V7.3Q15.5 6 16.8 6Z"), Layer::line("M8.5 12H15.5M2.3 10V14M21.7 10V14")]);
/// Ear.
pub const EAR: Icon = Icon::line("Ear", "M6.3 9.5A5.8 5.8 0 0 1 17.9 9.5C17.9 13.6 14.8 14 14.8 17.2A3.4 3.4 0 0 1 8.3 18.7M9.8 10A2.4 2.4 0 0 1 14.6 10C14.6 12 12 12.3 12 14.5");
/// Egg.
pub const EGG: Icon = Icon::line("Egg", "M12 3.2C8.3 3.2 5.2 9 5.2 13.6C5.2 17.9 8 20.8 12 20.8C16 20.8 18.8 17.9 18.8 13.6C18.8 9 15.7 3.2 12 3.2ZM8.7 13.8Q8.7 16.9 11.2 17.6");
/// Egg, filled.
pub const EGG_SOLID: Icon = Icon::layers("Egg, filled", &[Layer::solid("M12 3.2C8.3 3.2 5.2 9 5.2 13.6C5.2 17.9 8 20.8 12 20.8C16 20.8 18.8 17.9 18.8 13.6C18.8 9 15.7 3.2 12 3.2Z"), Layer::line("M12 3.2C8.3 3.2 5.2 9 5.2 13.6C5.2 17.9 8 20.8 12 20.8C16 20.8 18.8 17.9 18.8 13.6C18.8 9 15.7 3.2 12 3.2Z"), Layer::line("M8.7 13.8Q8.7 16.9 11.2 17.6").width(1.8).cut()]);
/// Eject.
pub const EJECT: Icon = Icon::solid("Eject", "M13.85 4.86L19.95 12.64C21.02 14 20.53 15 18.8 15L5.2 15C3.47 15 2.98 14 4.05 12.64L10.15 4.86Q12 2.5 13.85 4.86ZM5.3 17.5H18.7Q20.2 17.5 20.2 19V19Q20.2 20.5 18.7 20.5H5.3Q3.8 20.5 3.8 19V19Q3.8 17.5 5.3 17.5Z");
/// Elevator.
pub const ELEVATOR: Icon = Icon::line("Elevator", "M6.5 3.3H17.5Q20 3.3 20 5.8V18.2Q20 20.7 17.5 20.7H6.5Q4 20.7 4 18.2V5.8Q4 3.3 6.5 3.3ZM8.8 10L12 6.8L15.2 10M8.8 14L12 17.2L15.2 14");
/// Elevator, filled.
pub const ELEVATOR_SOLID: Icon = Icon::layers("Elevator, filled", &[Layer::solid("M6.5 3.3H17.5Q20 3.3 20 5.8V18.2Q20 20.7 17.5 20.7H6.5Q4 20.7 4 18.2V5.8Q4 3.3 6.5 3.3Z"), Layer::line("M6.5 3.3H17.5Q20 3.3 20 5.8V18.2Q20 20.7 17.5 20.7H6.5Q4 20.7 4 18.2V5.8Q4 3.3 6.5 3.3Z"), Layer::line("M8.8 10L12 6.8L15.2 10M8.8 14L12 17.2L15.2 14").width(1.8).cut()]);
/// Enter.
pub const ENTER: Icon = Icon::line("Enter", "M20 5V11Q20 14 17 14H4.5M9 9.5L4.5 14L9 18.5");
/// Equal.
pub const EQUAL: Icon = Icon::line("Equal", "M5 9H19M5 15H19");
/// Eraser.
pub const ERASER: Icon = Icon::line("Eraser", "M9.3 19.5L4 14.2Q3 13.2 4 12.2L12.2 4Q13.2 3 14.2 4L19.8 9.6Q20.8 10.6 19.8 11.6L12 19.5ZM8.2 8.2L15.8 15.8M9 19.5H20.5");
/// Eraser, off.
pub const ERASER_OFF: Icon = Icon::layers("Eraser, off", &[Layer::line("M9.3 19.5L4 14.2Q3 13.2 4 12.2L12.2 4Q13.2 3 14.2 4L19.8 9.6Q20.8 10.6 19.8 11.6L12 19.5ZM8.2 8.2L15.8 15.8M9 19.5H20.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Eraser, filled.
pub const ERASER_SOLID: Icon = Icon::layers("Eraser, filled", &[Layer::solid("M9.3 19.5L4 14.2Q3 13.2 4 12.2L12.2 4Q13.2 3 14.2 4L19.8 9.6Q20.8 10.6 19.8 11.6L12 19.5Z"), Layer::line("M9.3 19.5L4 14.2Q3 13.2 4 12.2L12.2 4Q13.2 3 14.2 4L19.8 9.6Q20.8 10.6 19.8 11.6L12 19.5Z"), Layer::line("M8.2 8.2L15.8 15.8").width(1.8).cut(), Layer::line("M9 19.5H20.5")]);
/// Ethernet.
pub const ETHERNET: Icon = Icon::line("Ethernet", "M6.5 3.5H17.5Q20.5 3.5 20.5 6.5V17.5Q20.5 20.5 17.5 20.5H6.5Q3.5 20.5 3.5 17.5V6.5Q3.5 3.5 6.5 3.5ZM8 16.3V11.7H10V8.7H14V11.7H16V16.3Z");
/// Ethernet, filled.
pub const ETHERNET_SOLID: Icon = Icon::layers("Ethernet, filled", &[Layer::solid("M6.5 3.5H17.5Q20.5 3.5 20.5 6.5V17.5Q20.5 20.5 17.5 20.5H6.5Q3.5 20.5 3.5 17.5V6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M6.5 3.5H17.5Q20.5 3.5 20.5 6.5V17.5Q20.5 20.5 17.5 20.5H6.5Q3.5 20.5 3.5 17.5V6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M8 16.3V11.7H10V8.7H14V11.7H16V16.3Z").width(1.8).cut()]);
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
/// Face mask.
pub const FACE_MASK: Icon = Icon::line("Face mask", "M5 8.3Q12 5.3 19 8.3V13.5Q19 18.7 12 18.7T5 13.5ZM8.7 11.3H15.3M8.7 14.7H15.3M5 9.7H3.8Q2.6 9.7 2.8 11Q3.2 14.3 5.2 15M19 9.7H20.2Q21.4 9.7 21.2 11Q20.8 14.3 18.8 15");
/// Face mask, filled.
pub const FACE_MASK_SOLID: Icon = Icon::layers("Face mask, filled", &[Layer::solid("M5 8.3Q12 5.3 19 8.3V13.5Q19 18.7 12 18.7T5 13.5Z"), Layer::line("M5 8.3Q12 5.3 19 8.3V13.5Q19 18.7 12 18.7T5 13.5Z"), Layer::line("M8.7 11.3H15.3M8.7 14.7H15.3").width(1.8).cut(), Layer::line("M5 9.7H3.8Q2.6 9.7 2.8 11Q3.2 14.3 5.2 15M19 9.7H20.2Q21.4 9.7 21.2 11Q20.8 14.3 18.8 15")]);
/// Scan a face.
pub const FACE_SCAN: Icon = Icon::line("Scan a face", "M4 8V6Q4 4 6 4H8M16 4H18Q20 4 20 6V8M20 16V18Q20 20 18 20H16M8 20H6Q4 20 4 18V16M9 9V10.5M15 9V10.5M9 15Q12 17 15 15");
/// Factory.
pub const FACTORY: Icon = Icon::line("Factory", "M3 19.1L3 9.9C3 9.31 3.27 9.16 3.78 9.45L8.22 12.05C8.73 12.34 9 12.19 9 11.6L9 9.9C9 9.31 9.27 9.16 9.78 9.45L14.22 12.05C14.73 12.34 15 12.19 15 11.6L15 5.4Q15 4.5 15.9 4.5L19.6 4.5Q20.5 4.5 20.5 5.4L20.5 19.1Q20.5 20 19.6 20L3.9 20Q3 20 3 19.1ZM8 16.3H8.1M12 16.3H12.1M16 16.3H16.1");
/// Factory, filled.
pub const FACTORY_SOLID: Icon = Icon::layers("Factory, filled", &[Layer::solid("M3 19.1L3 9.9C3 9.31 3.27 9.16 3.78 9.45L8.22 12.05C8.73 12.34 9 12.19 9 11.6L9 9.9C9 9.31 9.27 9.16 9.78 9.45L14.22 12.05C14.73 12.34 15 12.19 15 11.6L15 5.4Q15 4.5 15.9 4.5L19.6 4.5Q20.5 4.5 20.5 5.4L20.5 19.1Q20.5 20 19.6 20L3.9 20Q3 20 3 19.1Z"), Layer::line("M3 19.1L3 9.9C3 9.31 3.27 9.16 3.78 9.45L8.22 12.05C8.73 12.34 9 12.19 9 11.6L9 9.9C9 9.31 9.27 9.16 9.78 9.45L14.22 12.05C14.73 12.34 15 12.19 15 11.6L15 5.4Q15 4.5 15.9 4.5L19.6 4.5Q20.5 4.5 20.5 5.4L20.5 19.1Q20.5 20 19.6 20L3.9 20Q3 20 3 19.1Z"), Layer::line("M8 16.3H8.1M12 16.3H12.1M16 16.3H16.1").width(1.8).cut()]);
/// Fan.
pub const FAN: Icon = Icon::line("Fan", "M12 10C9.6 8 9.9 3.4 12.9 3.2C16 3.1 15.9 7.4 13.4 10.6ZM13.73 13C16.66 11.92 20.5 14.48 19.17 17.18C17.71 19.91 14.03 17.68 12.51 13.91ZM10.27 13C9.74 16.08 5.6 18.12 3.93 15.62C2.29 12.99 6.07 10.92 10.09 11.49ZM10.8 12A1.2 1.2 0 1 0 13.2 12A1.2 1.2 0 1 0 10.8 12Z");
/// Fan, off.
pub const FAN_OFF: Icon = Icon::layers("Fan, off", &[Layer::line("M12 10C9.6 8 9.9 3.4 12.9 3.2C16 3.1 15.9 7.4 13.4 10.6ZM13.73 13C16.66 11.92 20.5 14.48 19.17 17.18C17.71 19.91 14.03 17.68 12.51 13.91ZM10.27 13C9.74 16.08 5.6 18.12 3.93 15.62C2.29 12.99 6.07 10.92 10.09 11.49ZM10.8 12A1.2 1.2 0 1 0 13.2 12A1.2 1.2 0 1 0 10.8 12Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Fan, filled.
pub const FAN_SOLID: Icon = Icon::layers("Fan, filled", &[Layer::solid("M12 10C9.6 8 9.9 3.4 12.9 3.2C16 3.1 15.9 7.4 13.4 10.6ZM13.73 13C16.66 11.92 20.5 14.48 19.17 17.18C17.71 19.91 14.03 17.68 12.51 13.91ZM10.27 13C9.74 16.08 5.6 18.12 3.93 15.62C2.29 12.99 6.07 10.92 10.09 11.49Z"), Layer::line("M12 10C9.6 8 9.9 3.4 12.9 3.2C16 3.1 15.9 7.4 13.4 10.6ZM13.73 13C16.66 11.92 20.5 14.48 19.17 17.18C17.71 19.91 14.03 17.68 12.51 13.91ZM10.27 13C9.74 16.08 5.6 18.12 3.93 15.62C2.29 12.99 6.07 10.92 10.09 11.49Z"), Layer::line("M10.8 12A1.2 1.2 0 1 0 13.2 12A1.2 1.2 0 1 0 10.8 12Z")]);
/// Faucet.
pub const FAUCET: Icon = Icon::line("Faucet", "M3.5 9.5H13Q18.7 9.5 18.7 15H14.3Q14.3 13.8 13 13.8H3.5ZM9 9.5V5M5.7 4.2H12.3M16.5 18.3V20.3");
/// Faucet, filled.
pub const FAUCET_SOLID: Icon = Icon::layers("Faucet, filled", &[Layer::solid("M3.5 9.5H13Q18.7 9.5 18.7 15H14.3Q14.3 13.8 13 13.8H3.5Z"), Layer::line("M3.5 9.5H13Q18.7 9.5 18.7 15H14.3Q14.3 13.8 13 13.8H3.5Z"), Layer::line("M9 9.5V5M5.7 4.2H12.3M16.5 18.3V20.3")]);
/// Feather.
pub const FEATHER: Icon = Icon::line("Feather", "M19.01 3.9Q11.75 3.35 8 8.5Q5.71 11.7 5.94 17Q6 18 7 18.05Q13.29 18.17 17 14Q20.2 10.34 20.06 5Q20 4 19.01 3.9ZM4 20.3L14.5 9.5");
/// Feather, filled.
pub const FEATHER_SOLID: Icon = Icon::layers("Feather, filled", &[Layer::solid("M19.01 3.9Q11.75 3.35 8 8.5Q5.71 11.7 5.94 17Q6 18 7 18.05Q13.29 18.17 17 14Q20.2 10.34 20.06 5Q20 4 19.01 3.9Z"), Layer::line("M19.01 3.9Q11.75 3.35 8 8.5Q5.71 11.7 5.94 17Q6 18 7 18.05Q13.29 18.17 17 14Q20.2 10.34 20.06 5Q20 4 19.01 3.9Z"), Layer::line("M4 20.3L14.5 9.5").width(4.6).cut(), Layer::line("M4 20.3L14.5 9.5")]);
/// Female.
pub const FEMALE: Icon = Icon::line("Female", "M6.5 8.7A5.5 5.5 0 1 0 17.5 8.7A5.5 5.5 0 1 0 6.5 8.7ZM12 14.2V21M8.8 17.8H15.2");
/// Fence.
pub const FENCE: Icon = Icon::line("Fence", "M3.7 20.5Q3.2 20.5 3.2 20L3.2 7.5Q3.2 7 3.48 6.58L4.52 5.02Q4.8 4.6 5.08 5.02L6.12 6.58Q6.4 7 6.4 7.5L6.4 20Q6.4 20.5 5.9 20.5ZM10.9 20.5Q10.4 20.5 10.4 20L10.4 7.5Q10.4 7 10.68 6.58L11.72 5.02Q12 4.6 12.28 5.02L13.32 6.58Q13.6 7 13.6 7.5L13.6 20Q13.6 20.5 13.1 20.5ZM18.1 20.5Q17.6 20.5 17.6 20L17.6 7.5Q17.6 7 17.88 6.58L18.92 5.02Q19.2 4.6 19.48 5.02L20.52 6.58Q20.8 7 20.8 7.5L20.8 20Q20.8 20.5 20.3 20.5ZM6.4 11H10.4M13.6 11H17.6M6.4 16.5H10.4M13.6 16.5H17.6");
/// Fence, filled.
pub const FENCE_SOLID: Icon = Icon::layers("Fence, filled", &[Layer::solid("M3.7 20.5Q3.2 20.5 3.2 20L3.2 7.5Q3.2 7 3.48 6.58L4.52 5.02Q4.8 4.6 5.08 5.02L6.12 6.58Q6.4 7 6.4 7.5L6.4 20Q6.4 20.5 5.9 20.5ZM10.9 20.5Q10.4 20.5 10.4 20L10.4 7.5Q10.4 7 10.68 6.58L11.72 5.02Q12 4.6 12.28 5.02L13.32 6.58Q13.6 7 13.6 7.5L13.6 20Q13.6 20.5 13.1 20.5ZM18.1 20.5Q17.6 20.5 17.6 20L17.6 7.5Q17.6 7 17.88 6.58L18.92 5.02Q19.2 4.6 19.48 5.02L20.52 6.58Q20.8 7 20.8 7.5L20.8 20Q20.8 20.5 20.3 20.5Z"), Layer::line("M3.7 20.5Q3.2 20.5 3.2 20L3.2 7.5Q3.2 7 3.48 6.58L4.52 5.02Q4.8 4.6 5.08 5.02L6.12 6.58Q6.4 7 6.4 7.5L6.4 20Q6.4 20.5 5.9 20.5ZM10.9 20.5Q10.4 20.5 10.4 20L10.4 7.5Q10.4 7 10.68 6.58L11.72 5.02Q12 4.6 12.28 5.02L13.32 6.58Q13.6 7 13.6 7.5L13.6 20Q13.6 20.5 13.1 20.5ZM18.1 20.5Q17.6 20.5 17.6 20L17.6 7.5Q17.6 7 17.88 6.58L18.92 5.02Q19.2 4.6 19.48 5.02L20.52 6.58Q20.8 7 20.8 7.5L20.8 20Q20.8 20.5 20.3 20.5Z"), Layer::line("M6.4 11H10.4M13.6 11H17.6M6.4 16.5H10.4M13.6 16.5H17.6")]);
/// Filing cabinet.
pub const FILING_CABINET: Icon = Icon::line("Filing cabinet", "M7.5 3.3H16.5Q19 3.3 19 5.8V18.2Q19 20.7 16.5 20.7H7.5Q5 20.7 5 18.2V5.8Q5 3.3 7.5 3.3ZM5 12H19M10.5 7.6H13.5M10.5 16.3H13.5");
/// Filing cabinet, filled.
pub const FILING_CABINET_SOLID: Icon = Icon::layers("Filing cabinet, filled", &[Layer::solid("M7.5 3.3H16.5Q19 3.3 19 5.8V18.2Q19 20.7 16.5 20.7H7.5Q5 20.7 5 18.2V5.8Q5 3.3 7.5 3.3Z"), Layer::line("M7.5 3.3H16.5Q19 3.3 19 5.8V18.2Q19 20.7 16.5 20.7H7.5Q5 20.7 5 18.2V5.8Q5 3.3 7.5 3.3Z"), Layer::line("M5 12H19M10.5 7.6H13.5M10.5 16.3H13.5").width(1.8).cut()]);
/// Film.
pub const FILM: Icon = Icon::line("Film", "M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM7.5 4V20M16.5 4V20M3 9.3H7.5M3 14.7H7.5M16.5 9.3H21M16.5 14.7H21");
/// Film, filled.
pub const FILM_SOLID: Icon = Icon::layers("Film, filled", &[Layer::solid("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M7.5 4V20M16.5 4V20M3 9.3H7.5M3 14.7H7.5M16.5 9.3H21M16.5 14.7H21").width(1.8).cut()]);
/// Filter.
pub const FILTER: Icon = Icon::line("Filter", "M5.1 4.5L18.9 4.5C19.81 4.5 20.06 5.04 19.49 5.74L15.01 11.26Q14 12.5 14 14.1L14 15.9Q14 17.5 12.72 18.46L11.28 19.54C10.52 20.11 10 19.84 10 18.9L10 14.1Q10 12.5 8.99 11.26L4.51 5.74C3.94 5.04 4.19 4.5 5.1 4.5Z");
/// Filter, off.
pub const FILTER_OFF: Icon = Icon::layers("Filter, off", &[Layer::line("M5.1 4.5L18.9 4.5C19.81 4.5 20.06 5.04 19.49 5.74L15.01 11.26Q14 12.5 14 14.1L14 15.9Q14 17.5 12.72 18.46L11.28 19.54C10.52 20.11 10 19.84 10 18.9L10 14.1Q10 12.5 8.99 11.26L4.51 5.74C3.94 5.04 4.19 4.5 5.1 4.5Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Filter, filled.
pub const FILTER_SOLID: Icon = Icon::layers("Filter, filled", &[Layer::solid("M5.1 4.5L18.9 4.5C19.81 4.5 20.06 5.04 19.49 5.74L15.01 11.26Q14 12.5 14 14.1L14 15.9Q14 17.5 12.72 18.46L11.28 19.54C10.52 20.11 10 19.84 10 18.9L10 14.1Q10 12.5 8.99 11.26L4.51 5.74C3.94 5.04 4.19 4.5 5.1 4.5Z"), Layer::line("M5.1 4.5L18.9 4.5C19.81 4.5 20.06 5.04 19.49 5.74L15.01 11.26Q14 12.5 14 14.1L14 15.9Q14 17.5 12.72 18.46L11.28 19.54C10.52 20.11 10 19.84 10 18.9L10 14.1Q10 12.5 8.99 11.26L4.51 5.74C3.94 5.04 4.19 4.5 5.1 4.5Z")]);
/// Fingerprint.
pub const FINGERPRINT: Icon = Icon::line("Fingerprint", "M6 18.5Q7.7 15 7.7 11.7A4.3 4.3 0 0 1 16.3 11.7Q16.3 15 15.3 18.5M12 11.7Q12 16.5 10.2 20.5M4 14.8V11.5A8 8 0 0 1 18 6.3M20 10.5Q20.3 14 19.4 17");
/// Fingerprint, off.
pub const FINGERPRINT_OFF: Icon = Icon::layers("Fingerprint, off", &[Layer::line("M6 18.5Q7.7 15 7.7 11.7A4.3 4.3 0 0 1 16.3 11.7Q16.3 15 15.3 18.5M12 11.7Q12 16.5 10.2 20.5M4 14.8V11.5A8 8 0 0 1 18 6.3M20 10.5Q20.3 14 19.4 17"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Fire extinguisher.
pub const FIRE_EXTINGUISHER: Icon = Icon::line("Fire extinguisher", "M11 9.5H13.5Q16 9.5 16 12V18.2Q16 20.7 13.5 20.7H11Q8.5 20.7 8.5 18.2V12Q8.5 9.5 11 9.5ZM8.5 13.7H16M12.2 9.5V6M8.5 3.7L12.2 6H16.5M12.2 6Q5 6 5 11.5V14");
/// Fire extinguisher, filled.
pub const FIRE_EXTINGUISHER_SOLID: Icon = Icon::layers("Fire extinguisher, filled", &[Layer::solid("M11 9.5H13.5Q16 9.5 16 12V18.2Q16 20.7 13.5 20.7H11Q8.5 20.7 8.5 18.2V12Q8.5 9.5 11 9.5Z"), Layer::line("M11 9.5H13.5Q16 9.5 16 12V18.2Q16 20.7 13.5 20.7H11Q8.5 20.7 8.5 18.2V12Q8.5 9.5 11 9.5Z"), Layer::line("M8.5 13.7H16").width(1.8).cut(), Layer::line("M12.2 9.5V6M8.5 3.7L12.2 6H16.5M12.2 6Q5 6 5 11.5V14")]);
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
pub const FLAG_OFF: Icon = Icon::layers("Flag, off", &[Layer::line("M5.5 21V4M5.5 4.5Q9 2.5 12 4.5T19 4.5V13.5Q15.5 15.5 12 13.5T5.5 13.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Flag, filled.
pub const FLAG_SOLID: Icon = Icon::layers("Flag, filled", &[Layer::solid("M5.5 4.5Q9 2.5 12 4.5T19 4.5V13.5Q15.5 15.5 12 13.5T5.5 13.5"), Layer::line("M5.5 4.5Q9 2.5 12 4.5T19 4.5V13.5Q15.5 15.5 12 13.5T5.5 13.5"), Layer::line("M5.5 21V4")]);
/// Popular.
pub const FLAME: Icon = Icon::line("Popular", "M12.18 3.48C13.36 7.36 19 9.88 19 15C19 18.87 15.87 22 12 22C8.13 22 5 18.87 5 15Q5 11.95 6.89 9.66C7.31 9.21 7.6 9.27 7.8 9.85Q8.21 10.7 8.97 11.15C9.55 11.39 9.78 11.22 9.74 10.6C9.61 7.82 10.06 5.37 11.46 3.32C11.75 2.93 12.08 3 12.18 3.48Z");
/// Popular, off.
pub const FLAME_OFF: Icon = Icon::layers("Popular, off", &[Layer::line("M12.18 3.48C13.36 7.36 19 9.88 19 15C19 18.87 15.87 22 12 22C8.13 22 5 18.87 5 15Q5 11.95 6.89 9.66C7.31 9.21 7.6 9.27 7.8 9.85Q8.21 10.7 8.97 11.15C9.55 11.39 9.78 11.22 9.74 10.6C9.61 7.82 10.06 5.37 11.46 3.32C11.75 2.93 12.08 3 12.18 3.48Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Popular, filled.
pub const FLAME_SOLID: Icon = Icon::layers("Popular, filled", &[Layer::solid("M12.18 3.48C13.36 7.36 19 9.88 19 15C19 18.87 15.87 22 12 22C8.13 22 5 18.87 5 15Q5 11.95 6.89 9.66C7.31 9.21 7.6 9.27 7.8 9.85Q8.21 10.7 8.97 11.15C9.55 11.39 9.78 11.22 9.74 10.6C9.61 7.82 10.06 5.37 11.46 3.32C11.75 2.93 12.08 3 12.18 3.48Z"), Layer::line("M12.18 3.48C13.36 7.36 19 9.88 19 15C19 18.87 15.87 22 12 22C8.13 22 5 18.87 5 15Q5 11.95 6.89 9.66C7.31 9.21 7.6 9.27 7.8 9.85Q8.21 10.7 8.97 11.15C9.55 11.39 9.78 11.22 9.74 10.6C9.61 7.82 10.06 5.37 11.46 3.32C11.75 2.93 12.08 3 12.18 3.48Z")]);
/// Flashlight.
pub const FLASHLIGHT: Icon = Icon::line("Flashlight", "M15.04 3.73L20.27 8.96L17.44 11.79L14.12 12.71L8.11 18.72Q7.4 19.42 6.7 18.72L5.28 17.3Q4.58 16.6 5.28 15.89L11.29 9.88L12.21 6.56ZM12.49 6.27L17.73 11.51M10.73 13.27L9.88 14.12");
/// Flashlight, filled.
pub const FLASHLIGHT_SOLID: Icon = Icon::layers("Flashlight, filled", &[Layer::solid("M15.04 3.73L20.27 8.96L17.44 11.79L14.12 12.71L8.11 18.72Q7.4 19.42 6.7 18.72L5.28 17.3Q4.58 16.6 5.28 15.89L11.29 9.88L12.21 6.56Z"), Layer::line("M15.04 3.73L20.27 8.96L17.44 11.79L14.12 12.71L8.11 18.72Q7.4 19.42 6.7 18.72L5.28 17.3Q4.58 16.6 5.28 15.89L11.29 9.88L12.21 6.56Z"), Layer::line("M12.49 6.27L17.73 11.51M10.73 13.27L9.88 14.12").width(1.8).cut()]);
/// Experiment.
pub const FLASK: Icon = Icon::line("Experiment", "M9.5 3H14.5V9L20 18.3Q21 20.8 18.5 20.8H5.5Q3 20.8 4 18.3L9.5 9ZM8 3H16M7.3 15H16.7");
/// Experiment, filled.
pub const FLASK_SOLID: Icon = Icon::layers("Experiment, filled", &[Layer::solid("M9.5 3H14.5V9L20 18.3Q21 20.8 18.5 20.8H5.5Q3 20.8 4 18.3L9.5 9Z"), Layer::line("M9.5 3H14.5V9L20 18.3Q21 20.8 18.5 20.8H5.5Q3 20.8 4 18.3L9.5 9Z"), Layer::line("M7.3 15H16.7").width(1.8).cut(), Layer::line("M8 3H16")]);
/// Flip across.
pub const FLIP_HORIZONTAL: Icon = Icon::line("Flip across", "M8.57 6.4Q9 5.5 9 6.5L9 17.5Q9 18.5 8 18.5L3.8 18.5Q2.8 18.5 3.23 17.6ZM15.43 6.4Q15 5.5 15 6.5L15 17.5Q15 18.5 16 18.5L20.2 18.5Q21.2 18.5 20.77 17.6ZM12 3.5V5M12 9V10.5M12 14V15.5M12 19V20.5");
/// Flip across, filled.
pub const FLIP_HORIZONTAL_SOLID: Icon = Icon::layers("Flip across, filled", &[Layer::solid("M8.57 6.4Q9 5.5 9 6.5L9 17.5Q9 18.5 8 18.5L3.8 18.5Q2.8 18.5 3.23 17.6ZM15.43 6.4Q15 5.5 15 6.5L15 17.5Q15 18.5 16 18.5L20.2 18.5Q21.2 18.5 20.77 17.6Z"), Layer::line("M8.57 6.4Q9 5.5 9 6.5L9 17.5Q9 18.5 8 18.5L3.8 18.5Q2.8 18.5 3.23 17.6ZM15.43 6.4Q15 5.5 15 6.5L15 17.5Q15 18.5 16 18.5L20.2 18.5Q21.2 18.5 20.77 17.6Z"), Layer::line("M12 3.5V5M12 9V10.5M12 14V15.5M12 19V20.5")]);
/// Flip down.
pub const FLIP_VERTICAL: Icon = Icon::line("Flip down", "M6.4 8.57Q5.5 9 6.5 9L17.5 9Q18.5 9 18.5 8L18.5 3.8Q18.5 2.8 17.6 3.23ZM6.4 15.43Q5.5 15 6.5 15L17.5 15Q18.5 15 18.5 16L18.5 20.2Q18.5 21.2 17.6 20.77ZM3.5 12L5 12M9 12L10.5 12M14 12L15.5 12M19 12L20.5 12");
/// Flip down, filled.
pub const FLIP_VERTICAL_SOLID: Icon = Icon::layers("Flip down, filled", &[Layer::solid("M6.4 8.57Q5.5 9 6.5 9L17.5 9Q18.5 9 18.5 8L18.5 3.8Q18.5 2.8 17.6 3.23ZM6.4 15.43Q5.5 15 6.5 15L17.5 15Q18.5 15 18.5 16L18.5 20.2Q18.5 21.2 17.6 20.77Z"), Layer::line("M6.4 8.57Q5.5 9 6.5 9L17.5 9Q18.5 9 18.5 8L18.5 3.8Q18.5 2.8 17.6 3.23ZM6.4 15.43Q5.5 15 6.5 15L17.5 15Q18.5 15 18.5 16L18.5 20.2Q18.5 21.2 17.6 20.77Z"), Layer::line("M3.5 12L5 12M9 12L10.5 12M14 12L15.5 12M19 12L20.5 12")]);
/// Flower.
pub const FLOWER: Icon = Icon::line("Flower", "M15 7.87A3.2 3.2 0 1 1 16.85 13.58A3.2 3.2 0 1 1 12 17.1A3.2 3.2 0 1 1 7.15 13.58A3.2 3.2 0 1 1 9 7.87A3.2 3.2 0 1 1 15 7.87ZM10 12A2 2 0 1 0 14 12A2 2 0 1 0 10 12Z");
/// Flower, filled.
pub const FLOWER_SOLID: Icon = Icon::layers("Flower, filled", &[Layer::solid("M15 7.87A3.2 3.2 0 1 1 16.85 13.58A3.2 3.2 0 1 1 12 17.1A3.2 3.2 0 1 1 7.15 13.58A3.2 3.2 0 1 1 9 7.87A3.2 3.2 0 1 1 15 7.87Z"), Layer::line("M15 7.87A3.2 3.2 0 1 1 16.85 13.58A3.2 3.2 0 1 1 12 17.1A3.2 3.2 0 1 1 7.15 13.58A3.2 3.2 0 1 1 9 7.87A3.2 3.2 0 1 1 15 7.87Z"), Layer::solid("M10 12A2 2 0 1 0 14 12A2 2 0 1 0 10 12Z").cut()]);
/// Folder.
pub const FOLDER: Icon = Icon::line("Folder", "M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z");
/// Folder, problem.
pub const FOLDER_ALERT: Icon = Icon::layers("Folder, problem", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Folder, fast.
pub const FOLDER_BOLT: Icon = Icon::layers("Folder, fast", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Folder, done.
pub const FOLDER_CHECK: Icon = Icon::layers("Folder, done", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Folder, later.
pub const FOLDER_CLOCK: Icon = Icon::layers("Folder, later", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Folder, discard.
pub const FOLDER_CLOSE: Icon = Icon::layers("Folder, discard", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Folder, download.
pub const FOLDER_DOWNLOAD: Icon = Icon::layers("Folder, download", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Folder, edit.
pub const FOLDER_EDIT: Icon = Icon::layers("Folder, edit", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Folder, settings.
pub const FOLDER_GEAR: Icon = Icon::layers("Folder, settings", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Folder, favorite.
pub const FOLDER_HEART: Icon = Icon::layers("Folder, favorite", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Folder, help.
pub const FOLDER_HELP: Icon = Icon::layers("Folder, help", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Folder, link.
pub const FOLDER_LINK: Icon = Icon::layers("Folder, link", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Folder, locked.
pub const FOLDER_LOCK: Icon = Icon::layers("Folder, locked", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Folder, remove.
pub const FOLDER_MINUS: Icon = Icon::layers("Folder, remove", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Folder, off.
pub const FOLDER_OFF: Icon = Icon::layers("Folder, off", &[Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Open folder.
pub const FOLDER_OPEN: Icon = Icon::line("Open folder", "M5.3 19L7.3 12Q7.7 10.5 9.2 10.5H19.8Q21.8 10.5 21.3 12.4L20 17.5Q19.6 19 18 19ZM5.3 19Q3 19 3 17V7Q3 5 5 5H8.8L11 7.5H16.5Q18.5 7.5 18.5 9.5V10.5");
/// Open folder, filled.
pub const FOLDER_OPEN_SOLID: Icon = Icon::layers("Open folder, filled", &[Layer::solid("M5.3 19L7.3 12Q7.7 10.5 9.2 10.5H19.8Q21.8 10.5 21.3 12.4L20 17.5Q19.6 19 18 19Z"), Layer::line("M5.3 19L7.3 12Q7.7 10.5 9.2 10.5H19.8Q21.8 10.5 21.3 12.4L20 17.5Q19.6 19 18 19Z"), Layer::line("M5.3 19Q3 19 3 17V7Q3 5 5 5H8.8L11 7.5H16.5Q18.5 7.5 18.5 9.5V10.5")]);
/// Folder, add.
pub const FOLDER_PLUS: Icon = Icon::layers("Folder, add", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Folder, refresh.
pub const FOLDER_REFRESH: Icon = Icon::layers("Folder, refresh", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Folder, search.
pub const FOLDER_SEARCH: Icon = Icon::layers("Folder, search", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Folder, share.
pub const FOLDER_SHARE: Icon = Icon::layers("Folder, share", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Folder, filled.
pub const FOLDER_SOLID: Icon = Icon::layers("Folder, filled", &[Layer::solid("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z"), Layer::line("M3 7Q3 5 5 5L7.9 5Q8.8 5 9.39 5.68L10.41 6.82Q11 7.5 11.9 7.5L19 7.5Q21 7.5 21 9.5L21 17Q21 19 19 19L5 19Q3 19 3 17L3 7Z")]);
/// Folder, smart.
pub const FOLDER_SPARKLE: Icon = Icon::layers("Folder, smart", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Folder, with a star.
pub const FOLDER_STAR: Icon = Icon::layers("Folder, with a star", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Folder, upload.
pub const FOLDER_UPLOAD: Icon = Icon::layers("Folder, upload", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Folder, person.
pub const FOLDER_USER: Icon = Icon::layers("Folder, person", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L6.62 2.5Q7.37 2.5 7.87 3.07L8.72 4.03Q9.22 4.6 9.98 4.6L15.94 4.6Q17.62 4.6 17.62 6.28L17.62 12.58Q17.62 14.26 15.94 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 4.18Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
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
/// Fries.
pub const FRIES: Icon = Icon::line("Fries", "M5.5 11Q12 14.5 18.5 11L17 19.3Q16.7 20.7 15.3 20.7H8.7Q7.3 20.7 7 19.3ZM7.6 11V6.3M10.5 12V3.6M13.5 12V5.2M16.4 11V3.6");
/// Fries, filled.
pub const FRIES_SOLID: Icon = Icon::layers("Fries, filled", &[Layer::solid("M5.5 11Q12 14.5 18.5 11L17 19.3Q16.7 20.7 15.3 20.7H8.7Q7.3 20.7 7 19.3Z"), Layer::line("M5.5 11Q12 14.5 18.5 11L17 19.3Q16.7 20.7 15.3 20.7H8.7Q7.3 20.7 7 19.3Z"), Layer::line("M7.6 11V6.3M10.5 12V3.6M13.5 12V5.2M16.4 11V3.6")]);
/// Frog.
pub const FROG: Icon = Icon::line("Frog", "M7.2 5.5C5.6 5.5 4.6 6.7 4.6 8.1C4.6 8.6 4.7 9 4.9 9.4C3.6 10.6 3 12.1 3 13.6C3 17.3 6.8 19.5 12 19.5C17.2 19.5 21 17.3 21 13.6C21 12.1 20.4 10.6 19.1 9.4C19.3 9 19.4 8.6 19.4 8.1C19.4 6.7 18.4 5.5 16.8 5.5C15.3 5.5 14.4 6.4 14.2 7.6Q12 7.2 9.8 7.6C9.6 6.4 8.7 5.5 7.2 5.5ZM7.2 8.7H7.3M16.7 8.7H16.8M7.5 14Q12 17 16.5 14");
/// Frog, filled.
pub const FROG_SOLID: Icon = Icon::layers("Frog, filled", &[Layer::solid("M7.2 5.5C5.6 5.5 4.6 6.7 4.6 8.1C4.6 8.6 4.7 9 4.9 9.4C3.6 10.6 3 12.1 3 13.6C3 17.3 6.8 19.5 12 19.5C17.2 19.5 21 17.3 21 13.6C21 12.1 20.4 10.6 19.1 9.4C19.3 9 19.4 8.6 19.4 8.1C19.4 6.7 18.4 5.5 16.8 5.5C15.3 5.5 14.4 6.4 14.2 7.6Q12 7.2 9.8 7.6C9.6 6.4 8.7 5.5 7.2 5.5Z"), Layer::line("M7.2 5.5C5.6 5.5 4.6 6.7 4.6 8.1C4.6 8.6 4.7 9 4.9 9.4C3.6 10.6 3 12.1 3 13.6C3 17.3 6.8 19.5 12 19.5C17.2 19.5 21 17.3 21 13.6C21 12.1 20.4 10.6 19.1 9.4C19.3 9 19.4 8.6 19.4 8.1C19.4 6.7 18.4 5.5 16.8 5.5C15.3 5.5 14.4 6.4 14.2 7.6Q12 7.2 9.8 7.6C9.6 6.4 8.7 5.5 7.2 5.5Z"), Layer::line("M7.2 8.7H7.3M16.7 8.7H16.8M7.5 14Q12 17 16.5 14").width(1.8).cut()]);
/// Fuel.
pub const FUEL: Icon = Icon::line("Fuel", "M5 20.5V5.5Q5 3.5 7 3.5H12Q14 3.5 14 5.5V20.5ZM8 7.8H11M3.5 20.5H15.5M14 12H15.5Q17 12 17 13.5V16.5A1.8 1.8 0 0 0 20.5 16.5V9L17.5 6");
/// Fuel, off.
pub const FUEL_OFF: Icon = Icon::layers("Fuel, off", &[Layer::line("M5 20.5V5.5Q5 3.5 7 3.5H12Q14 3.5 14 5.5V20.5ZM8 7.8H11M3.5 20.5H15.5M14 12H15.5Q17 12 17 13.5V16.5A1.8 1.8 0 0 0 20.5 16.5V9L17.5 6"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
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
pub const GAMEPAD_OFF: Icon = Icon::layers("Game controller, off", &[Layer::line("M7.5 7H16.5Q20.5 7 21.3 12.5T19 18.5Q17 19 15.5 15.5H8.5Q7 19 5 18.5T2.7 12.5Q3.5 7 7.5 7ZM8 9.7V12.7M6.5 11.2H9.5M15 10H15.1M17.3 12.3H17.4"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Game controller, filled.
pub const GAMEPAD_SOLID: Icon = Icon::layers("Game controller, filled", &[Layer::solid("M7.5 7H16.5Q20.5 7 21.3 12.5T19 18.5Q17 19 15.5 15.5H8.5Q7 19 5 18.5T2.7 12.5Q3.5 7 7.5 7Z"), Layer::line("M7.5 7H16.5Q20.5 7 21.3 12.5T19 18.5Q17 19 15.5 15.5H8.5Q7 19 5 18.5T2.7 12.5Q3.5 7 7.5 7Z"), Layer::line("M8 9.7V12.7M6.5 11.2H9.5M15 10H15.1M17.3 12.3H17.4").width(1.8).cut()]);
/// Gauge.
pub const GAUGE: Icon = Icon::line("Gauge", "M4.47 18.27C2.09 14.65 2.63 9.77 5.86 6.76C9.32 3.54 14.68 3.54 18.14 6.76C21.37 9.77 21.91 14.65 19.53 18.27Q19 19 18.1 19L5.9 19Q5 19 4.47 18.27ZM12 14.5L16 9.5");
/// Gauge, filled.
pub const GAUGE_SOLID: Icon = Icon::layers("Gauge, filled", &[Layer::solid("M4.47 18.27C2.09 14.65 2.63 9.77 5.86 6.76C9.32 3.54 14.68 3.54 18.14 6.76C21.37 9.77 21.91 14.65 19.53 18.27Q19 19 18.1 19L5.9 19Q5 19 4.47 18.27Z"), Layer::line("M4.47 18.27C2.09 14.65 2.63 9.77 5.86 6.76C9.32 3.54 14.68 3.54 18.14 6.76C21.37 9.77 21.91 14.65 19.53 18.27Q19 19 18.1 19L5.9 19Q5 19 4.47 18.27Z"), Layer::line("M12 14.5L16 9.5").width(1.8).cut()]);
/// Gavel.
pub const GAVEL: Icon = Icon::line("Gavel", "M10.21 3.96L15.51 9.27Q16.22 9.97 15.51 10.68L12.68 13.51Q11.97 14.22 11.27 13.51L5.96 8.21Q5.26 7.5 5.96 6.79L8.79 3.96Q9.5 3.26 10.21 3.96ZM13.5 11.5L20.3 18.3M3.5 20.3H13");
/// Gavel, filled.
pub const GAVEL_SOLID: Icon = Icon::layers("Gavel, filled", &[Layer::solid("M10.21 3.96L15.51 9.27Q16.22 9.97 15.51 10.68L12.68 13.51Q11.97 14.22 11.27 13.51L5.96 8.21Q5.26 7.5 5.96 6.79L8.79 3.96Q9.5 3.26 10.21 3.96Z"), Layer::line("M10.21 3.96L15.51 9.27Q16.22 9.97 15.51 10.68L12.68 13.51Q11.97 14.22 11.27 13.51L5.96 8.21Q5.26 7.5 5.96 6.79L8.79 3.96Q9.5 3.26 10.21 3.96Z"), Layer::line("M13.5 11.5L20.3 18.3M3.5 20.3H13")]);
/// Settings.
pub const GEAR: Icon = Icon::line("Settings", "M10.5 3H13.5L14.1 5.7L16 6.5L18.4 5L20.4 7.1L18.9 9.4L19.6 11.2L22 12V13.8L19.6 14.3L18.8 16.2L20.2 18.5L18.1 20.4L15.9 18.9L14 19.7L13.5 22H10.5L9.9 19.7L8 18.9L5.8 20.3L3.7 18.3L5.1 16.1L4.3 14.2L2 13.7V10.8L4.3 10.2L5.1 8.4L3.7 6.2L5.7 4.2L8 5.6L9.8 4.8ZM9 12.4A3 3 0 1 0 15 12.4A3 3 0 1 0 9 12.4Z");
/// Settings, off.
pub const GEAR_OFF: Icon = Icon::layers("Settings, off", &[Layer::line("M10.5 3H13.5L14.1 5.7L16 6.5L18.4 5L20.4 7.1L18.9 9.4L19.6 11.2L22 12V13.8L19.6 14.3L18.8 16.2L20.2 18.5L18.1 20.4L15.9 18.9L14 19.7L13.5 22H10.5L9.9 19.7L8 18.9L5.8 20.3L3.7 18.3L5.1 16.1L4.3 14.2L2 13.7V10.8L4.3 10.2L5.1 8.4L3.7 6.2L5.7 4.2L8 5.6L9.8 4.8ZM9 12.4A3 3 0 1 0 15 12.4A3 3 0 1 0 9 12.4Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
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
/// Gift, problem.
pub const GIFT_ALERT: Icon = Icon::layers("Gift, problem", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Gift, fast.
pub const GIFT_BOLT: Icon = Icon::layers("Gift, fast", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Gift, done.
pub const GIFT_CHECK: Icon = Icon::layers("Gift, done", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Gift, later.
pub const GIFT_CLOCK: Icon = Icon::layers("Gift, later", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Gift, discard.
pub const GIFT_CLOSE: Icon = Icon::layers("Gift, discard", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Gift, download.
pub const GIFT_DOWNLOAD: Icon = Icon::layers("Gift, download", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Gift, edit.
pub const GIFT_EDIT: Icon = Icon::layers("Gift, edit", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Gift, settings.
pub const GIFT_GEAR: Icon = Icon::layers("Gift, settings", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Gift, favorite.
pub const GIFT_HEART: Icon = Icon::layers("Gift, favorite", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Gift, help.
pub const GIFT_HELP: Icon = Icon::layers("Gift, help", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Gift, link.
pub const GIFT_LINK: Icon = Icon::layers("Gift, link", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Gift, locked.
pub const GIFT_LOCK: Icon = Icon::layers("Gift, locked", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Gift, remove.
pub const GIFT_MINUS: Icon = Icon::layers("Gift, remove", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Gift, add.
pub const GIFT_PLUS: Icon = Icon::layers("Gift, add", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Gift, refresh.
pub const GIFT_REFRESH: Icon = Icon::layers("Gift, refresh", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Gift, search.
pub const GIFT_SEARCH: Icon = Icon::layers("Gift, search", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Gift, share.
pub const GIFT_SHARE: Icon = Icon::layers("Gift, share", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Gift, filled.
pub const GIFT_SOLID: Icon = Icon::layers("Gift, filled", &[Layer::solid("M4.5 8H19.5Q20.5 8 20.5 9V11.5Q20.5 12.5 19.5 12.5H4.5Q3.5 12.5 3.5 11.5V9Q3.5 8 4.5 8ZM5 12.5H19V19Q19 20.5 17.5 20.5H6.5Q5 20.5 5 19Z"), Layer::line("M4.5 8H19.5Q20.5 8 20.5 9V11.5Q20.5 12.5 19.5 12.5H4.5Q3.5 12.5 3.5 11.5V9Q3.5 8 4.5 8ZM5 12.5H19V19Q19 20.5 17.5 20.5H6.5Q5 20.5 5 19Z"), Layer::line("M12 8V20.5M4.5 12.5H19.5").width(1.8).cut(), Layer::line("M12 8Q11 3.5 8.3 3.5A2.2 2.2 0 0 0 8.3 8H15.7A2.2 2.2 0 0 0 15.7 3.5Q13 3.5 12 8")]);
/// Gift, smart.
pub const GIFT_SPARKLE: Icon = Icon::layers("Gift, smart", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Gift, with a star.
pub const GIFT_STAR: Icon = Icon::layers("Gift, with a star", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Gift, upload.
pub const GIFT_UPLOAD: Icon = Icon::layers("Gift, upload", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Gift, person.
pub const GIFT_USER: Icon = Icon::layers("Gift, person", &[Layer::line("M3.34 6.28L15.94 6.28Q16.78 6.28 16.78 7.12L16.78 9.22Q16.78 10.06 15.94 10.06L3.34 10.06Q2.5 10.06 2.5 9.22L2.5 7.12Q2.5 6.28 3.34 6.28ZM3.76 10.06L15.52 10.06L15.52 15.52Q15.52 16.78 14.26 16.78L5.02 16.78Q3.76 16.78 3.76 15.52ZM9.64 6.28L9.64 16.78M3.34 10.06L15.94 10.06M9.64 6.28Q8.8 2.5 6.53 2.5A1.85 1.85 0 0 0 6.53 6.28L12.75 6.28A1.85 1.85 0 0 0 12.75 2.5Q10.48 2.5 9.64 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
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
/// Glass of water.
pub const GLASS: Icon = Icon::line("Glass of water", "M6 3.8H18L16.7 18.9Q16.6 20.4 15.1 20.4H8.9Q7.4 20.4 7.3 18.9ZM6.6 10.3Q9.3 8.5 12 10.3T17.4 10.3");
/// Glass of water, filled.
pub const GLASS_SOLID: Icon = Icon::layers("Glass of water, filled", &[Layer::solid("M6 3.8H18L16.7 18.9Q16.6 20.4 15.1 20.4H8.9Q7.4 20.4 7.3 18.9Z"), Layer::line("M6 3.8H18L16.7 18.9Q16.6 20.4 15.1 20.4H8.9Q7.4 20.4 7.3 18.9Z"), Layer::line("M6.6 10.3Q9.3 8.5 12 10.3T17.4 10.3").width(1.8).cut()]);
/// Glasses.
pub const GLASSES: Icon = Icon::line("Glasses", "M3 14.5A3.5 3.5 0 1 0 10 14.5A3.5 3.5 0 1 0 3 14.5ZM14 14.5A3.5 3.5 0 1 0 21 14.5A3.5 3.5 0 1 0 14 14.5ZM10 14Q12 12.5 14 14M3 14L5 7H7M21 14L19 7H17");
/// World.
pub const GLOBE: Icon = Icon::line("World", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z");
/// World, problem.
pub const GLOBE_ALERT: Icon = Icon::layers("World, problem", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// World, fast.
pub const GLOBE_BOLT: Icon = Icon::layers("World, fast", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// World, done.
pub const GLOBE_CHECK: Icon = Icon::layers("World, done", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// World, later.
pub const GLOBE_CLOCK: Icon = Icon::layers("World, later", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// World, discard.
pub const GLOBE_CLOSE: Icon = Icon::layers("World, discard", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// World, download.
pub const GLOBE_DOWNLOAD: Icon = Icon::layers("World, download", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// World, edit.
pub const GLOBE_EDIT: Icon = Icon::layers("World, edit", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// World, settings.
pub const GLOBE_GEAR: Icon = Icon::layers("World, settings", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// World, favorite.
pub const GLOBE_HEART: Icon = Icon::layers("World, favorite", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// World, help.
pub const GLOBE_HELP: Icon = Icon::layers("World, help", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// World, link.
pub const GLOBE_LINK: Icon = Icon::layers("World, link", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// World, locked.
pub const GLOBE_LOCK: Icon = Icon::layers("World, locked", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// World, remove.
pub const GLOBE_MINUS: Icon = Icon::layers("World, remove", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// World, off.
pub const GLOBE_OFF: Icon = Icon::layers("World, off", &[Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// World, add.
pub const GLOBE_PLUS: Icon = Icon::layers("World, add", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// World, refresh.
pub const GLOBE_REFRESH: Icon = Icon::layers("World, refresh", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// World, search.
pub const GLOBE_SEARCH: Icon = Icon::layers("World, search", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// World, share.
pub const GLOBE_SHARE: Icon = Icon::layers("World, share", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// World, filled.
pub const GLOBE_SOLID: Icon = Icon::layers("World, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12H21M12 3Q8 7 8 12T12 21Q16 17 16 12T12 3Z").width(1.8).cut()]);
/// World, smart.
pub const GLOBE_SPARKLE: Icon = Icon::layers("World, smart", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// World, with a star.
pub const GLOBE_STAR: Icon = Icon::layers("World, with a star", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// World, upload.
pub const GLOBE_UPLOAD: Icon = Icon::layers("World, upload", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// World, person.
pub const GLOBE_USER: Icon = Icon::layers("World, person", &[Layer::line("M2.5 10.06A7.56 7.56 0 1 0 17.62 10.06A7.56 7.56 0 1 0 2.5 10.06ZM2.5 10.06L17.62 10.06M10.06 2.5Q6.7 5.86 6.7 10.06T10.06 17.62Q13.42 14.26 13.42 10.06T10.06 2.5Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Virtual reality.
pub const GOGGLES: Icon = Icon::line("Virtual reality", "M5 7H19Q21 7 21 9V15Q21 17 19 17H16L13.5 14.5Q12 13.3 10.5 14.5L8 17H5Q3 17 3 15V9Q3 7 5 7Z");
/// Virtual reality, filled.
pub const GOGGLES_SOLID: Icon = Icon::layers("Virtual reality, filled", &[Layer::solid("M5 7H19Q21 7 21 9V15Q21 17 19 17H16L13.5 14.5Q12 13.3 10.5 14.5L8 17H5Q3 17 3 15V9Q3 7 5 7Z"), Layer::line("M5 7H19Q21 7 21 9V15Q21 17 19 17H16L13.5 14.5Q12 13.3 10.5 14.5L8 17H5Q3 17 3 15V9Q3 7 5 7Z")]);
/// Golf.
pub const GOLF: Icon = Icon::line("Golf", "M9 3.3L18 7L9 10.7ZM9 3.3V17.3M5.5 16.7Q3 17.4 3 18.5Q3 20.7 12 20.7T21 18.5Q21 17 15.5 16.5");
/// Golf, filled.
pub const GOLF_SOLID: Icon = Icon::layers("Golf, filled", &[Layer::solid("M9 3.3L18 7L9 10.7Z"), Layer::line("M9 3.3L18 7L9 10.7Z"), Layer::line("M9 3.3V17.3M5.5 16.7Q3 17.4 3 18.5Q3 20.7 12 20.7T21 18.5Q21 17 15.5 16.5")]);
/// Education.
pub const GRADUATION_CAP: Icon = Icon::line("Education", "M13.16 4.59L20.64 8.41C21.34 8.76 21.34 9.24 20.64 9.59L13.16 13.41Q12 14 10.84 13.41L3.36 9.59C2.66 9.24 2.66 8.76 3.36 8.41L10.84 4.59Q12 4 13.16 4.59ZM6.5 11.5V16.5Q12 20.5 17.5 16.5V11.5M21.3 9.5V15");
/// Education, filled.
pub const GRADUATION_CAP_SOLID: Icon = Icon::layers("Education, filled", &[Layer::solid("M13.16 4.59L20.64 8.41C21.34 8.76 21.34 9.24 20.64 9.59L13.16 13.41Q12 14 10.84 13.41L3.36 9.59C2.66 9.24 2.66 8.76 3.36 8.41L10.84 4.59Q12 4 13.16 4.59Z"), Layer::line("M13.16 4.59L20.64 8.41C21.34 8.76 21.34 9.24 20.64 9.59L13.16 13.41Q12 14 10.84 13.41L3.36 9.59C2.66 9.24 2.66 8.76 3.36 8.41L10.84 4.59Q12 4 13.16 4.59Z"), Layer::line("M6.5 11.5V16.5Q12 20.5 17.5 16.5V11.5M21.3 9.5V15")]);
/// Grapes.
pub const GRAPES: Icon = Icon::line("Grapes", "M5.1 9.6A2.3 2.3 0 1 0 9.7 9.6A2.3 2.3 0 1 0 5.1 9.6ZM9.7 9.6A2.3 2.3 0 1 0 14.3 9.6A2.3 2.3 0 1 0 9.7 9.6ZM14.3 9.6A2.3 2.3 0 1 0 18.9 9.6A2.3 2.3 0 1 0 14.3 9.6ZM7.4 13.6A2.3 2.3 0 1 0 12 13.6A2.3 2.3 0 1 0 7.4 13.6ZM12 13.6A2.3 2.3 0 1 0 16.6 13.6A2.3 2.3 0 1 0 12 13.6ZM9.7 17.6A2.3 2.3 0 1 0 14.3 17.6A2.3 2.3 0 1 0 9.7 17.6ZM12 7.3V5.3Q12.3 3.2 15 3.2");
/// Grapes, filled.
pub const GRAPES_SOLID: Icon = Icon::layers("Grapes, filled", &[Layer::solid("M6.25 9.6A1.15 1.15 0 1 0 8.55 9.6A1.15 1.15 0 1 0 6.25 9.6ZM10.85 9.6A1.15 1.15 0 1 0 13.15 9.6A1.15 1.15 0 1 0 10.85 9.6ZM15.45 9.6A1.15 1.15 0 1 0 17.75 9.6A1.15 1.15 0 1 0 15.45 9.6ZM8.55 13.6A1.15 1.15 0 1 0 10.85 13.6A1.15 1.15 0 1 0 8.55 13.6ZM13.15 13.6A1.15 1.15 0 1 0 15.45 13.6A1.15 1.15 0 1 0 13.15 13.6ZM10.85 17.6A1.15 1.15 0 1 0 13.15 17.6A1.15 1.15 0 1 0 10.85 17.6Z"), Layer::line("M6.25 9.6A1.15 1.15 0 1 0 8.55 9.6A1.15 1.15 0 1 0 6.25 9.6ZM10.85 9.6A1.15 1.15 0 1 0 13.15 9.6A1.15 1.15 0 1 0 10.85 9.6ZM15.45 9.6A1.15 1.15 0 1 0 17.75 9.6A1.15 1.15 0 1 0 15.45 9.6ZM8.55 13.6A1.15 1.15 0 1 0 10.85 13.6A1.15 1.15 0 1 0 8.55 13.6ZM13.15 13.6A1.15 1.15 0 1 0 15.45 13.6A1.15 1.15 0 1 0 13.15 13.6ZM10.85 17.6A1.15 1.15 0 1 0 13.15 17.6A1.15 1.15 0 1 0 10.85 17.6Z"), Layer::line("M12 7.3V5.3Q12.3 3.2 15 3.2")]);
/// Graphics card.
pub const GRAPHICS_CARD: Icon = Icon::line("Graphics card", "M6.5 6.5H20Q21.5 6.5 21.5 8V15Q21.5 16.5 20 16.5H6.5Q5 16.5 5 15V8Q5 6.5 6.5 6.5ZM2.5 4H3.5Q5 4 5 5.5V20M9 16.5V19.3H16.5V16.5M10.8 11.5A2.5 2.5 0 1 0 15.8 11.5A2.5 2.5 0 1 0 10.8 11.5Z");
/// Graphics card, filled.
pub const GRAPHICS_CARD_SOLID: Icon = Icon::layers("Graphics card, filled", &[Layer::solid("M6.5 6.5H20Q21.5 6.5 21.5 8V15Q21.5 16.5 20 16.5H6.5Q5 16.5 5 15V8Q5 6.5 6.5 6.5Z"), Layer::line("M6.5 6.5H20Q21.5 6.5 21.5 8V15Q21.5 16.5 20 16.5H6.5Q5 16.5 5 15V8Q5 6.5 6.5 6.5Z"), Layer::line("M10.8 11.5A2.5 2.5 0 1 0 15.8 11.5A2.5 2.5 0 1 0 10.8 11.5Z").width(1.8).cut(), Layer::line("M2.5 4H3.5Q5 4 5 5.5V20M9 16.5V19.3H16.5V16.5")]);
/// Greater than.
pub const GREATER_THAN: Icon = Icon::line("Greater than", "M6 5L18 12L6 19");
/// Grid.
pub const GRID: Icon = Icon::solid("Grid", "M5 3.5H9Q10.8 3.5 10.8 5.3V9Q10.8 10.8 9 10.8H5.3Q3.5 10.8 3.5 9V5.3Q3.5 3.5 5 3.5ZM15 3.5H18.7Q20.5 3.5 20.5 5.3V9Q20.5 10.8 18.7 10.8H15Q13.2 10.8 13.2 9V5.3Q13.2 3.5 15 3.5ZM5.3 13.2H9Q10.8 13.2 10.8 15V18.7Q10.8 20.5 9 20.5H5.3Q3.5 20.5 3.5 18.7V15Q3.5 13.2 5.3 13.2ZM15 13.2H18.7Q20.5 13.2 20.5 15V18.7Q20.5 20.5 18.7 20.5H15Q13.2 20.5 13.2 18.7V15Q13.2 13.2 15 13.2Z");
/// Grid, outline.
pub const GRID_LINE: Icon = Icon::line("Grid, outline", "M5.7 4.35L9.3 4.35Q10.92 4.35 10.92 5.97L10.92 9.3Q10.92 10.92 9.3 10.92L5.97 10.92Q4.35 10.92 4.35 9.3L4.35 5.97Q4.35 4.35 5.7 4.35ZM14.7 4.35L18.03 4.35Q19.65 4.35 19.65 5.97L19.65 9.3Q19.65 10.92 18.03 10.92L14.7 10.92Q13.08 10.92 13.08 9.3L13.08 5.97Q13.08 4.35 14.7 4.35ZM5.97 13.08L9.3 13.08Q10.92 13.08 10.92 14.7L10.92 18.03Q10.92 19.65 9.3 19.65L5.97 19.65Q4.35 19.65 4.35 18.03L4.35 14.7Q4.35 13.08 5.97 13.08ZM14.7 13.08L18.03 13.08Q19.65 13.08 19.65 14.7L19.65 18.03Q19.65 19.65 18.03 19.65L14.7 19.65Q13.08 19.65 13.08 18.03L13.08 14.7Q13.08 13.08 14.7 13.08Z");
/// Guitar.
pub const GUITAR: Icon = Icon::line("Guitar", "M12.64 11.23C14.4 12.71 14.17 14.08 12.83 15.05C13.69 16.68 13.45 18.05 12.49 19.2C10.95 21.04 8.23 20.85 6.09 19.05C3.94 17.25 3.28 14.61 4.83 12.77C5.79 11.62 7.1 11.15 8.85 11.71C9.57 10.22 10.88 9.76 12.64 11.23ZM8.88 15.64L8.95 15.71M12.64 11.23L18.04 4.8M16.82 3.77L19.27 5.83");
/// Guitar, filled.
pub const GUITAR_SOLID: Icon = Icon::layers("Guitar, filled", &[Layer::solid("M12.64 11.23C14.4 12.71 14.17 14.08 12.83 15.05C13.69 16.68 13.45 18.05 12.49 19.2C10.95 21.04 8.23 20.85 6.09 19.05C3.94 17.25 3.28 14.61 4.83 12.77C5.79 11.62 7.1 11.15 8.85 11.71C9.57 10.22 10.88 9.76 12.64 11.23Z"), Layer::line("M12.64 11.23C14.4 12.71 14.17 14.08 12.83 15.05C13.69 16.68 13.45 18.05 12.49 19.2C10.95 21.04 8.23 20.85 6.09 19.05C3.94 17.25 3.28 14.61 4.83 12.77C5.79 11.62 7.1 11.15 8.85 11.71C9.57 10.22 10.88 9.76 12.64 11.23Z"), Layer::line("M8.88 15.64L8.95 15.71").width(1.8).cut(), Layer::line("M12.64 11.23L18.04 4.8M16.82 3.77L19.27 5.83")]);
/// Build.
pub const HAMMER: Icon = Icon::line("Build", "M8.84 7.07L12 4Q14.5 3 17 5.5L20.16 8.66Q20.8 9.3 20.15 9.93L18.15 11.87Q17.5 12.5 16.79 11.95L15.91 11.25Q15.2 10.7 14.56 11.34L14.34 11.56Q13.7 12.2 13 11.63L8.9 8.27Q8.2 7.7 8.84 7.07ZM10.7 10.2L13.2 12.7L6.2 19.8A1.8 1.8 0 0 1 3.7 17.3Z");
/// Build, filled.
pub const HAMMER_SOLID: Icon = Icon::layers("Build, filled", &[Layer::solid("M8.84 7.07L12 4Q14.5 3 17 5.5L20.16 8.66Q20.8 9.3 20.15 9.93L18.15 11.87Q17.5 12.5 16.79 11.95L15.91 11.25Q15.2 10.7 14.56 11.34L14.34 11.56Q13.7 12.2 13 11.63L8.9 8.27Q8.2 7.7 8.84 7.07ZM10.7 10.2L13.2 12.7L6.2 19.8A1.8 1.8 0 0 1 3.7 17.3Z"), Layer::line("M8.84 7.07L12 4Q14.5 3 17 5.5L20.16 8.66Q20.8 9.3 20.15 9.93L18.15 11.87Q17.5 12.5 16.79 11.95L15.91 11.25Q15.2 10.7 14.56 11.34L14.34 11.56Q13.7 12.2 13 11.63L8.9 8.27Q8.2 7.7 8.84 7.07ZM10.7 10.2L13.2 12.7L6.2 19.8A1.8 1.8 0 0 1 3.7 17.3Z")]);
/// Hand.
pub const HAND: Icon = Icon::line("Hand", "M7.5 12.5V6A1.5 1.5 0 0 1 10.5 6V4.5A1.5 1.5 0 0 1 13.5 4.5V6A1.5 1.5 0 0 1 16.5 6V8A1.5 1.5 0 0 1 19.5 8V14Q19.5 21 13 21Q9.5 21 7.5 18L4.2 13.5A1.6 1.6 0 0 1 6.7 11.5ZM10.5 6V11M13.5 6V11M16.5 8V11");
/// Hand, off.
pub const HAND_OFF: Icon = Icon::layers("Hand, off", &[Layer::line("M7.5 12.5V6A1.5 1.5 0 0 1 10.5 6V4.5A1.5 1.5 0 0 1 13.5 4.5V6A1.5 1.5 0 0 1 16.5 6V8A1.5 1.5 0 0 1 19.5 8V14Q19.5 21 13 21Q9.5 21 7.5 18L4.2 13.5A1.6 1.6 0 0 1 6.7 11.5ZM10.5 6V11M13.5 6V11M16.5 8V11"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Hand, filled.
pub const HAND_SOLID: Icon = Icon::layers("Hand, filled", &[Layer::solid("M7.5 12.5V6A1.5 1.5 0 0 1 10.5 6V4.5A1.5 1.5 0 0 1 13.5 4.5V6A1.5 1.5 0 0 1 16.5 6V8A1.5 1.5 0 0 1 19.5 8V14Q19.5 21 13 21Q9.5 21 7.5 18L4.2 13.5A1.6 1.6 0 0 1 6.7 11.5Z"), Layer::line("M7.5 12.5V6A1.5 1.5 0 0 1 10.5 6V4.5A1.5 1.5 0 0 1 13.5 4.5V6A1.5 1.5 0 0 1 16.5 6V8A1.5 1.5 0 0 1 19.5 8V14Q19.5 21 13 21Q9.5 21 7.5 18L4.2 13.5A1.6 1.6 0 0 1 6.7 11.5Z"), Layer::line("M10.5 6V11M13.5 6V11M16.5 8V11").width(1.8).cut()]);
/// Hanger.
pub const HANGER: Icon = Icon::line("Hanger", "M9.8 6A2.2 2.2 0 1 1 12 8.2V10.3L20.5 16Q21.8 18 19.6 18H4.4Q2.2 18 3.5 16L12 10.3");
/// Hard hat.
pub const HARD_HAT: Icon = Icon::line("Hard hat", "M4 16V14.5C4 9.8 7.3 6.3 12 6.3C16.7 6.3 20 9.8 20 14.5V16ZM9.6 6.7V11.2M14.4 6.7V11.2M2.8 19.3H21.2");
/// Hard hat, filled.
pub const HARD_HAT_SOLID: Icon = Icon::layers("Hard hat, filled", &[Layer::solid("M4 16V14.5C4 9.8 7.3 6.3 12 6.3C16.7 6.3 20 9.8 20 14.5V16Z"), Layer::line("M4 16V14.5C4 9.8 7.3 6.3 12 6.3C16.7 6.3 20 9.8 20 14.5V16Z"), Layer::line("M9.6 6.7V11.2M14.4 6.7V11.2").width(1.8).cut(), Layer::line("M2.8 19.3H21.2")]);
/// Number.
pub const HASH: Icon = Icon::line("Number", "M9.5 3.5L7.5 20.5M16.5 3.5L14.5 20.5M4.5 8.5H20.5M3.5 15.5H19.5");
/// Heading.
pub const HEADING: Icon = Icon::line("Heading", "M6 4.5V19.5M18 4.5V19.5M6 12H18");
/// Headphones.
pub const HEADPHONES: Icon = Icon::line("Headphones", "M4 15V12A8 8 0 0 1 20 12V15M5.2 14H5.8Q7.5 14 7.5 15.7V18.8Q7.5 20.5 5.8 20.5H5.2Q3.5 20.5 3.5 18.8V15.7Q3.5 14 5.2 14ZM18.2 14H18.8Q20.5 14 20.5 15.7V18.8Q20.5 20.5 18.8 20.5H18.2Q16.5 20.5 16.5 18.8V15.7Q16.5 14 18.2 14Z");
/// Headphones, off.
pub const HEADPHONES_OFF: Icon = Icon::layers("Headphones, off", &[Layer::line("M4 15V12A8 8 0 0 1 20 12V15M5.2 14H5.8Q7.5 14 7.5 15.7V18.8Q7.5 20.5 5.8 20.5H5.2Q3.5 20.5 3.5 18.8V15.7Q3.5 14 5.2 14ZM18.2 14H18.8Q20.5 14 20.5 15.7V18.8Q20.5 20.5 18.8 20.5H18.2Q16.5 20.5 16.5 18.8V15.7Q16.5 14 18.2 14Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Headphones, filled.
pub const HEADPHONES_SOLID: Icon = Icon::layers("Headphones, filled", &[Layer::solid("M5.2 14H5.8Q7.5 14 7.5 15.7V18.8Q7.5 20.5 5.8 20.5H5.2Q3.5 20.5 3.5 18.8V15.7Q3.5 14 5.2 14ZM18.2 14H18.8Q20.5 14 20.5 15.7V18.8Q20.5 20.5 18.8 20.5H18.2Q16.5 20.5 16.5 18.8V15.7Q16.5 14 18.2 14Z"), Layer::line("M5.2 14H5.8Q7.5 14 7.5 15.7V18.8Q7.5 20.5 5.8 20.5H5.2Q3.5 20.5 3.5 18.8V15.7Q3.5 14 5.2 14ZM18.2 14H18.8Q20.5 14 20.5 15.7V18.8Q20.5 20.5 18.8 20.5H18.2Q16.5 20.5 16.5 18.8V15.7Q16.5 14 18.2 14Z"), Layer::line("M4 15V12A8 8 0 0 1 20 12V15")]);
/// Headset.
pub const HEADSET: Icon = Icon::line("Headset", "M4.7 12.3H5.5Q7.2 12.3 7.2 14V17Q7.2 18.7 5.5 18.7H4.7Q3 18.7 3 17V14Q3 12.3 4.7 12.3ZM18.5 12.3H19.3Q21 12.3 21 14V17Q21 18.7 19.3 18.7H18.5Q16.8 18.7 16.8 17V14Q16.8 12.3 18.5 12.3ZM3.7 12.5V11.5A8.3 8.3 0 0 1 20.3 11.5V12.5M19.5 18.7Q19.3 21 16.5 21H13.5");
/// Headset, off.
pub const HEADSET_OFF: Icon = Icon::layers("Headset, off", &[Layer::line("M4.7 12.3H5.5Q7.2 12.3 7.2 14V17Q7.2 18.7 5.5 18.7H4.7Q3 18.7 3 17V14Q3 12.3 4.7 12.3ZM18.5 12.3H19.3Q21 12.3 21 14V17Q21 18.7 19.3 18.7H18.5Q16.8 18.7 16.8 17V14Q16.8 12.3 18.5 12.3ZM3.7 12.5V11.5A8.3 8.3 0 0 1 20.3 11.5V12.5M19.5 18.7Q19.3 21 16.5 21H13.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Headset, filled.
pub const HEADSET_SOLID: Icon = Icon::layers("Headset, filled", &[Layer::solid("M4.7 12.3H5.5Q7.2 12.3 7.2 14V17Q7.2 18.7 5.5 18.7H4.7Q3 18.7 3 17V14Q3 12.3 4.7 12.3ZM18.5 12.3H19.3Q21 12.3 21 14V17Q21 18.7 19.3 18.7H18.5Q16.8 18.7 16.8 17V14Q16.8 12.3 18.5 12.3Z"), Layer::line("M4.7 12.3H5.5Q7.2 12.3 7.2 14V17Q7.2 18.7 5.5 18.7H4.7Q3 18.7 3 17V14Q3 12.3 4.7 12.3ZM18.5 12.3H19.3Q21 12.3 21 14V17Q21 18.7 19.3 18.7H18.5Q16.8 18.7 16.8 17V14Q16.8 12.3 18.5 12.3Z"), Layer::line("M3.7 12.5V11.5A8.3 8.3 0 0 1 20.3 11.5V12.5M19.5 18.7Q19.3 21 16.5 21H13.5")]);
/// Favorite.
pub const HEART: Icon = Icon::solid("Favorite", "M10.07 20.18C4.88 16.2 2.4 12.76 2.4 9C2.4 6 4.7 3.8 7.4 3.8C8.57 3.8 9.6 4.14 10.46 4.78Q12 6.6 13.54 4.78C14.4 4.14 15.43 3.8 16.6 3.8C19.3 3.8 21.6 6 21.6 9C21.6 12.76 19.12 16.2 13.93 20.18Q12 21.6 10.07 20.18Z");
/// Broken heart.
pub const HEART_BROKEN: Icon = Icon::line("Broken heart", "M10.26 19.36C5.59 15.78 3.36 12.68 3.36 9.3C3.36 6.6 5.43 4.62 7.86 4.62C8.91 4.62 9.84 4.93 10.61 5.5Q12 7.14 13.39 5.5C14.16 4.93 15.09 4.62 16.14 4.62C18.57 4.62 20.64 6.6 20.64 9.3C20.64 12.68 18.41 15.78 13.74 19.36Q12 20.64 10.26 19.36ZM12 6.3L9.8 10L13.8 12.6L11.5 16.5");
/// Broken heart, filled.
pub const HEART_BROKEN_SOLID: Icon = Icon::layers("Broken heart, filled", &[Layer::solid("M10.26 19.36C5.59 15.78 3.36 12.68 3.36 9.3C3.36 6.6 5.43 4.62 7.86 4.62C8.91 4.62 9.84 4.93 10.61 5.5Q12 7.14 13.39 5.5C14.16 4.93 15.09 4.62 16.14 4.62C18.57 4.62 20.64 6.6 20.64 9.3C20.64 12.68 18.41 15.78 13.74 19.36Q12 20.64 10.26 19.36Z"), Layer::line("M10.26 19.36C5.59 15.78 3.36 12.68 3.36 9.3C3.36 6.6 5.43 4.62 7.86 4.62C8.91 4.62 9.84 4.93 10.61 5.5Q12 7.14 13.39 5.5C14.16 4.93 15.09 4.62 16.14 4.62C18.57 4.62 20.64 6.6 20.64 9.3C20.64 12.68 18.41 15.78 13.74 19.36Q12 20.64 10.26 19.36Z"), Layer::line("M12 6.3L9.8 10L13.8 12.6L11.5 16.5").width(1.8).cut()]);
/// Favorite, outline.
pub const HEART_LINE: Icon = Icon::line("Favorite, outline", "M10.26 19.36C5.59 15.78 3.36 12.68 3.36 9.3C3.36 6.6 5.43 4.62 7.86 4.62C8.91 4.62 9.84 4.93 10.61 5.5Q12 7.14 13.39 5.5C14.16 4.93 15.09 4.62 16.14 4.62C18.57 4.62 20.64 6.6 20.64 9.3C20.64 12.68 18.41 15.78 13.74 19.36Q12 20.64 10.26 19.36Z");
/// Favorite, off.
pub const HEART_OFF: Icon = Icon::layers("Favorite, off", &[Layer::solid("M10.07 20.18C4.88 16.2 2.4 12.76 2.4 9C2.4 6 4.7 3.8 7.4 3.8C8.57 3.8 9.6 4.14 10.46 4.78Q12 6.6 13.54 4.78C14.4 4.14 15.43 3.8 16.6 3.8C19.3 3.8 21.6 6 21.6 9C21.6 12.76 19.12 16.2 13.93 20.18Q12 21.6 10.07 20.18Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Heartbeat.
pub const HEART_PULSE: Icon = Icon::line("Heartbeat", "M10.26 19.36C5.59 15.78 3.36 12.68 3.36 9.3C3.36 6.6 5.43 4.62 7.86 4.62C8.91 4.62 9.84 4.93 10.61 5.5Q12 7.14 13.39 5.5C14.16 4.93 15.09 4.62 16.14 4.62C18.57 4.62 20.64 6.6 20.64 9.3C20.64 12.68 18.41 15.78 13.74 19.36Q12 20.64 10.26 19.36ZM3.5 11.7H8L10 8.8L13 14.6L14.8 11.7H20.5");
/// Heartbeat, filled.
pub const HEART_PULSE_SOLID: Icon = Icon::layers("Heartbeat, filled", &[Layer::solid("M10.26 19.36C5.59 15.78 3.36 12.68 3.36 9.3C3.36 6.6 5.43 4.62 7.86 4.62C8.91 4.62 9.84 4.93 10.61 5.5Q12 7.14 13.39 5.5C14.16 4.93 15.09 4.62 16.14 4.62C18.57 4.62 20.64 6.6 20.64 9.3C20.64 12.68 18.41 15.78 13.74 19.36Q12 20.64 10.26 19.36Z"), Layer::line("M10.26 19.36C5.59 15.78 3.36 12.68 3.36 9.3C3.36 6.6 5.43 4.62 7.86 4.62C8.91 4.62 9.84 4.93 10.61 5.5Q12 7.14 13.39 5.5C14.16 4.93 15.09 4.62 16.14 4.62C18.57 4.62 20.64 6.6 20.64 9.3C20.64 12.68 18.41 15.78 13.74 19.36Q12 20.64 10.26 19.36Z"), Layer::line("M3.5 11.7H8L10 8.8L13 14.6L14.8 11.7H20.5").width(1.8).cut()]);
/// Helicopter.
pub const HELICOPTER: Icon = Icon::line("Helicopter", "M7 9.2H12.5C16.7 9.2 20 11.6 20 15Q20 16.5 18.5 16.5H11.5C8.7 16.5 7 13.7 7 9.2ZM13.6 9.2V13H19.3M7.3 11.5H3V8.7M11 9V5M5.5 5H16.5M8 20.3H18M11.3 16.5V20.3M15.5 16.5V20.3");
/// Helicopter, filled.
pub const HELICOPTER_SOLID: Icon = Icon::layers("Helicopter, filled", &[Layer::solid("M7 9.2H12.5C16.7 9.2 20 11.6 20 15Q20 16.5 18.5 16.5H11.5C8.7 16.5 7 13.7 7 9.2Z"), Layer::line("M7 9.2H12.5C16.7 9.2 20 11.6 20 15Q20 16.5 18.5 16.5H11.5C8.7 16.5 7 13.7 7 9.2Z"), Layer::line("M13.6 9.2V13H19.3").width(1.8).cut(), Layer::line("M7.3 11.5H3V8.7M11 9V5M5.5 5H16.5M8 20.3H18M11.3 16.5V20.3M15.5 16.5V20.3")]);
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
pub const HOME_ALERT: Icon = Icon::layers("Home, problem", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Home, fast.
pub const HOME_BOLT: Icon = Icon::layers("Home, fast", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Home, done.
pub const HOME_CHECK: Icon = Icon::layers("Home, done", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Home, later.
pub const HOME_CLOCK: Icon = Icon::layers("Home, later", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Home, discard.
pub const HOME_CLOSE: Icon = Icon::layers("Home, discard", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Home, download.
pub const HOME_DOWNLOAD: Icon = Icon::layers("Home, download", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Home, edit.
pub const HOME_EDIT: Icon = Icon::layers("Home, edit", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Home, settings.
pub const HOME_GEAR: Icon = Icon::layers("Home, settings", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Home, favorite.
pub const HOME_HEART: Icon = Icon::layers("Home, favorite", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Home, help.
pub const HOME_HELP: Icon = Icon::layers("Home, help", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Home, outline.
pub const HOME_LINE: Icon = Icon::line("Home, outline", "M11.1 4.26Q12 3.54 12.9 4.26L19.74 10.02Q20.46 10.65 20.46 11.55L20.46 18.3Q20.46 20.1 18.66 20.1L15.06 20.1L15.06 15.24Q15.06 14.16 13.98 14.16L10.02 14.16Q8.94 14.16 8.94 15.24L8.94 20.1L5.34 20.1Q3.54 20.1 3.54 18.3L3.54 11.55Q3.54 10.65 4.26 10.02L11.1 4.26Z");
/// Home, link.
pub const HOME_LINK: Icon = Icon::layers("Home, link", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Home, locked.
pub const HOME_LOCK: Icon = Icon::layers("Home, locked", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Home, remove.
pub const HOME_MINUS: Icon = Icon::layers("Home, remove", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Home, add.
pub const HOME_PLUS: Icon = Icon::layers("Home, add", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Home, refresh.
pub const HOME_REFRESH: Icon = Icon::layers("Home, refresh", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Home, search.
pub const HOME_SEARCH: Icon = Icon::layers("Home, search", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Home, share.
pub const HOME_SHARE: Icon = Icon::layers("Home, share", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Home, smart.
pub const HOME_SPARKLE: Icon = Icon::layers("Home, smart", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Home, with a star.
pub const HOME_STAR: Icon = Icon::layers("Home, with a star", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Home, upload.
pub const HOME_UPLOAD: Icon = Icon::layers("Home, upload", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Home, person.
pub const HOME_USER: Icon = Icon::layers("Home, person", &[Layer::solid("M9.56 2.84Q10.4 2.16 11.24 2.84L17.62 8.21Q18.29 8.8 18.29 9.64L18.29 15.94Q18.29 17.62 16.61 17.62L13.25 17.62L13.25 13.08Q13.25 12.08 12.24 12.08L8.55 12.08Q7.54 12.08 7.54 13.08L7.54 17.62L4.18 17.62Q2.5 17.62 2.5 15.94L2.5 9.64Q2.5 8.8 3.17 8.21Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Hospital.
pub const HOSPITAL: Icon = Icon::line("Hospital", "M6 4H18Q20 4 20 6V18.5Q20 20.5 18 20.5H6Q4 20.5 4 18.5V6Q4 4 6 4ZM12 8.5V16M8.3 12.3H15.7");
/// Hospital, filled.
pub const HOSPITAL_SOLID: Icon = Icon::layers("Hospital, filled", &[Layer::solid("M6 4H18Q20 4 20 6V18.5Q20 20.5 18 20.5H6Q4 20.5 4 18.5V6Q4 4 6 4Z"), Layer::line("M6 4H18Q20 4 20 6V18.5Q20 20.5 18 20.5H6Q4 20.5 4 18.5V6Q4 4 6 4Z"), Layer::line("M12 8.5V16M8.3 12.3H15.7").width(1.8).cut()]);
/// Hot-air balloon.
pub const HOT_AIR_BALLOON: Icon = Icon::line("Hot-air balloon", "M12 3C7.9 3 5 5.8 5 9.4C5 12.3 7.3 14.2 9.3 16.3H14.7C16.7 14.2 19 12.3 19 9.4C19 5.8 16.1 3 12 3ZM11.3 3C8.8 5.5 8.8 12.3 10.9 16.3M12.7 3C15.2 5.5 15.2 12.3 13.1 16.3M9.9 19.2H14.1V20.9H9.9Z");
/// Hot-air balloon, filled.
pub const HOT_AIR_BALLOON_SOLID: Icon = Icon::layers("Hot-air balloon, filled", &[Layer::solid("M12 3C7.9 3 5 5.8 5 9.4C5 12.3 7.3 14.2 9.3 16.3H14.7C16.7 14.2 19 12.3 19 9.4C19 5.8 16.1 3 12 3Z"), Layer::line("M12 3C7.9 3 5 5.8 5 9.4C5 12.3 7.3 14.2 9.3 16.3H14.7C16.7 14.2 19 12.3 19 9.4C19 5.8 16.1 3 12 3Z"), Layer::line("M11.3 3C8.8 5.5 8.8 12.3 10.9 16.3M12.7 3C15.2 5.5 15.2 12.3 13.1 16.3").width(1.8).cut(), Layer::line("M9.9 19.2H14.1V20.9H9.9Z")]);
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
/// Iron.
pub const IRON: Icon = Icon::line("Iron", "M3.3 18.5C3.3 13.5 7 11 12 11H18.8L20.7 18.5ZM12 14.9H12.1M15.5 14.9H15.6M8.5 6.3H16.3Q17.3 6.3 17.6 7.3L18.7 11");
/// Iron, filled.
pub const IRON_SOLID: Icon = Icon::layers("Iron, filled", &[Layer::solid("M3.3 18.5C3.3 13.5 7 11 12 11H18.8L20.7 18.5Z"), Layer::line("M3.3 18.5C3.3 13.5 7 11 12 11H18.8L20.7 18.5Z"), Layer::line("M12 14.9H12.1M15.5 14.9H15.6").width(1.8).cut(), Layer::line("M8.5 6.3H16.3Q17.3 6.3 17.6 7.3L18.7 11")]);
/// Italic.
pub const ITALIC: Icon = Icon::line("Italic", "M10 4.5H18M6 19.5H14M14.5 4.5L9.5 19.5");
/// Joystick.
pub const JOYSTICK: Icon = Icon::line("Joystick", "M5.5 15.5H18.5Q20 15.5 20 17V19Q20 20.5 18.5 20.5H5.5Q4 20.5 4 19V17Q4 15.5 5.5 15.5ZM12 15.5V9M9 6A3 3 0 1 0 15 6A3 3 0 1 0 9 6Z");
/// Joystick, filled.
pub const JOYSTICK_SOLID: Icon = Icon::layers("Joystick, filled", &[Layer::solid("M5.5 15.5H18.5Q20 15.5 20 17V19Q20 20.5 18.5 20.5H5.5Q4 20.5 4 19V17Q4 15.5 5.5 15.5ZM9 6A3 3 0 1 0 15 6A3 3 0 1 0 9 6Z"), Layer::line("M5.5 15.5H18.5Q20 15.5 20 17V19Q20 20.5 18.5 20.5H5.5Q4 20.5 4 19V17Q4 15.5 5.5 15.5ZM9 6A3 3 0 1 0 15 6A3 3 0 1 0 9 6Z"), Layer::line("M12 15.5V9")]);
/// Juice.
pub const JUICE: Icon = Icon::line("Juice", "M6 8.5H18L16.9 19.1Q16.7 20.6 15.2 20.6H8.8Q7.3 20.6 7.1 19.1ZM6.5 13H17.5M12 8.5L13 3.5H16.7");
/// Juice, filled.
pub const JUICE_SOLID: Icon = Icon::layers("Juice, filled", &[Layer::solid("M6 8.5H18L16.9 19.1Q16.7 20.6 15.2 20.6H8.8Q7.3 20.6 7.1 19.1Z"), Layer::line("M6 8.5H18L16.9 19.1Q16.7 20.6 15.2 20.6H8.8Q7.3 20.6 7.1 19.1Z"), Layer::line("M6.5 13H17.5").width(1.8).cut(), Layer::line("M12 8.5L13 3.5H16.7")]);
/// Key.
pub const KEY: Icon = Icon::line("Key", "M3.5 15.5A4.5 4.5 0 1 0 12.5 15.5A4.5 4.5 0 1 0 3.5 15.5ZM11.2 12.3L20 3.5M16 7.5L19 10.5");
/// Key, problem.
pub const KEY_ALERT: Icon = Icon::layers("Key, problem", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Key, fast.
pub const KEY_BOLT: Icon = Icon::layers("Key, fast", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Key, done.
pub const KEY_CHECK: Icon = Icon::layers("Key, done", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Key, later.
pub const KEY_CLOCK: Icon = Icon::layers("Key, later", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Key, discard.
pub const KEY_CLOSE: Icon = Icon::layers("Key, discard", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Key, download.
pub const KEY_DOWNLOAD: Icon = Icon::layers("Key, download", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Key, edit.
pub const KEY_EDIT: Icon = Icon::layers("Key, edit", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Key, settings.
pub const KEY_GEAR: Icon = Icon::layers("Key, settings", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Key, favorite.
pub const KEY_HEART: Icon = Icon::layers("Key, favorite", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Key, help.
pub const KEY_HELP: Icon = Icon::layers("Key, help", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Key, link.
pub const KEY_LINK: Icon = Icon::layers("Key, link", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Key, locked.
pub const KEY_LOCK: Icon = Icon::layers("Key, locked", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Key, remove.
pub const KEY_MINUS: Icon = Icon::layers("Key, remove", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Key, off.
pub const KEY_OFF: Icon = Icon::layers("Key, off", &[Layer::line("M3.5 15.5A4.5 4.5 0 1 0 12.5 15.5A4.5 4.5 0 1 0 3.5 15.5ZM11.2 12.3L20 3.5M16 7.5L19 10.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Key, add.
pub const KEY_PLUS: Icon = Icon::layers("Key, add", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Key, refresh.
pub const KEY_REFRESH: Icon = Icon::layers("Key, refresh", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Key, search.
pub const KEY_SEARCH: Icon = Icon::layers("Key, search", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Key, share.
pub const KEY_SHARE: Icon = Icon::layers("Key, share", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Key, filled.
pub const KEY_SOLID: Icon = Icon::layers("Key, filled", &[Layer::solid("M3.5 15.5A4.5 4.5 0 1 0 12.5 15.5A4.5 4.5 0 1 0 3.5 15.5Z"), Layer::line("M3.5 15.5A4.5 4.5 0 1 0 12.5 15.5A4.5 4.5 0 1 0 3.5 15.5Z"), Layer::line("M11.2 12.3L20 3.5M16 7.5L19 10.5")]);
/// Key, smart.
pub const KEY_SPARKLE: Icon = Icon::layers("Key, smart", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Key, with a star.
pub const KEY_STAR: Icon = Icon::layers("Key, with a star", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Key, upload.
pub const KEY_UPLOAD: Icon = Icon::layers("Key, upload", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Key, person.
pub const KEY_USER: Icon = Icon::layers("Key, person", &[Layer::line("M2.5 12.58A3.78 3.78 0 1 0 10.06 12.58A3.78 3.78 0 1 0 2.5 12.58ZM8.97 9.89L16.36 2.5M13 5.86L15.52 8.38"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Keyboard.
pub const KEYBOARD: Icon = Icon::line("Keyboard", "M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6ZM6.5 10H6.6M10.2 10H10.3M13.8 10H13.9M17.4 10H17.5M8 14.2H16");
/// Keyboard, filled.
pub const KEYBOARD_SOLID: Icon = Icon::layers("Keyboard, filled", &[Layer::solid("M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6Z"), Layer::line("M4.5 6H19.5Q21.5 6 21.5 8V16Q21.5 18 19.5 18H4.5Q2.5 18 2.5 16V8Q2.5 6 4.5 6Z"), Layer::line("M6.5 10H6.6M10.2 10H10.3M13.8 10H13.9M17.4 10H17.5M8 14.2H16").width(1.8).cut()]);
/// Kite.
pub const KITE: Icon = Icon::line("Kite", "M11.27 3.48Q12 2.8 12.73 3.48L18.27 8.62Q19 9.3 18.33 10.04L12.67 16.26Q12 17 11.33 16.26L5.67 10.04Q5 9.3 5.73 8.62ZM12 3.2V16.6M5.4 9.3H18.6M12 17Q9.5 19 12.5 21");
/// Kite, filled.
pub const KITE_SOLID: Icon = Icon::layers("Kite, filled", &[Layer::solid("M11.27 3.48Q12 2.8 12.73 3.48L18.27 8.62Q19 9.3 18.33 10.04L12.67 16.26Q12 17 11.33 16.26L5.67 10.04Q5 9.3 5.73 8.62Z"), Layer::line("M11.27 3.48Q12 2.8 12.73 3.48L18.27 8.62Q19 9.3 18.33 10.04L12.67 16.26Q12 17 11.33 16.26L5.67 10.04Q5 9.3 5.73 8.62Z"), Layer::line("M12 3.2V16.6M5.4 9.3H18.6").width(1.8).cut(), Layer::line("M12 17Q9.5 19 12.5 21")]);
/// Knife.
pub const KNIFE: Icon = Icon::line("Knife", "M9 3.5C13.5 5.5 15 10 15 14H9ZM10 14V20.7");
/// Knife, filled.
pub const KNIFE_SOLID: Icon = Icon::layers("Knife, filled", &[Layer::solid("M9 3.5C13.5 5.5 15 10 15 14H9Z"), Layer::line("M9 3.5C13.5 5.5 15 10 15 14H9Z"), Layer::line("M10 14V20.7")]);
/// Ladder.
pub const LADDER: Icon = Icon::line("Ladder", "M7.3 3.3V20.7M16.7 3.3V20.7M7.3 7.5H16.7M7.3 12H16.7M7.3 16.5H16.7");
/// Lamp.
pub const LAMP: Icon = Icon::line("Lamp", "M9.2 3.5L14.8 3.5Q16 3.5 16.43 4.62L18.87 10.88Q19.3 12 18.1 12L5.9 12Q4.7 12 5.13 10.88L7.57 4.62Q8 3.5 9.2 3.5ZM12 12V20.5M8 20.5H16");
/// Lamp, off.
pub const LAMP_OFF: Icon = Icon::layers("Lamp, off", &[Layer::line("M9.2 3.5L14.8 3.5Q16 3.5 16.43 4.62L18.87 10.88Q19.3 12 18.1 12L5.9 12Q4.7 12 5.13 10.88L7.57 4.62Q8 3.5 9.2 3.5ZM12 12V20.5M8 20.5H16"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Lamp, filled.
pub const LAMP_SOLID: Icon = Icon::layers("Lamp, filled", &[Layer::solid("M9.2 3.5L14.8 3.5Q16 3.5 16.43 4.62L18.87 10.88Q19.3 12 18.1 12L5.9 12Q4.7 12 5.13 10.88L7.57 4.62Q8 3.5 9.2 3.5Z"), Layer::line("M9.2 3.5L14.8 3.5Q16 3.5 16.43 4.62L18.87 10.88Q19.3 12 18.1 12L5.9 12Q4.7 12 5.13 10.88L7.57 4.62Q8 3.5 9.2 3.5Z"), Layer::line("M12 12V20.5M8 20.5H16")]);
/// Lantern.
pub const LANTERN: Icon = Icon::line("Lantern", "M12 5.3C7 5.3 4.3 8.2 4.3 11.7C4.3 15.2 7 18.1 12 18.1C17 18.1 19.7 15.2 19.7 11.7C19.7 8.2 17 5.3 12 5.3ZM10.6 5.3C8.4 8.5 8.4 14.9 10.6 18.1M13.4 5.3C15.6 8.5 15.6 14.9 13.4 18.1M12 5.3V3M12 18.1V21");
/// Lantern, filled.
pub const LANTERN_SOLID: Icon = Icon::layers("Lantern, filled", &[Layer::solid("M12 5.3C7 5.3 4.3 8.2 4.3 11.7C4.3 15.2 7 18.1 12 18.1C17 18.1 19.7 15.2 19.7 11.7C19.7 8.2 17 5.3 12 5.3Z"), Layer::line("M12 5.3C7 5.3 4.3 8.2 4.3 11.7C4.3 15.2 7 18.1 12 18.1C17 18.1 19.7 15.2 19.7 11.7C19.7 8.2 17 5.3 12 5.3Z"), Layer::line("M10.6 5.3C8.4 8.5 8.4 14.9 10.6 18.1M13.4 5.3C15.6 8.5 15.6 14.9 13.4 18.1").width(1.8).cut(), Layer::line("M12 5.3V3M12 18.1V21")]);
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
/// Less than.
pub const LESS_THAN: Icon = Icon::line("Less than", "M18 5L6 12L18 19");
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
pub const LIGHT_BULB_OFF: Icon = Icon::layers("Idea, off", &[Layer::line("M9 17Q9 15 7.5 13.5A6.3 6.3 0 1 1 16.5 13.5Q15 15 15 17ZM10 20.7H14"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Idea, filled.
pub const LIGHT_BULB_SOLID: Icon = Icon::layers("Idea, filled", &[Layer::solid("M9 17Q9 15 7.5 13.5A6.3 6.3 0 1 1 16.5 13.5Q15 15 15 17Z"), Layer::line("M9 17Q9 15 7.5 13.5A6.3 6.3 0 1 1 16.5 13.5Q15 15 15 17Z"), Layer::line("M10 20.7H14")]);
/// Lighthouse.
pub const LIGHTHOUSE: Icon = Icon::line("Lighthouse", "M9.5 9.3H14.5L16.2 20.7H7.8ZM9 12.9H15M8.5 16.7H15.5M9.5 9.3V6H14.5V9.3M8.3 6L12 3.2L15.7 6M3.7 6.5H5.2M18.8 6.5H20.3");
/// Lighthouse, filled.
pub const LIGHTHOUSE_SOLID: Icon = Icon::layers("Lighthouse, filled", &[Layer::solid("M9.5 9.3H14.5L16.2 20.7H7.8Z"), Layer::line("M9.5 9.3H14.5L16.2 20.7H7.8Z"), Layer::line("M9 12.9H15M8.5 16.7H15.5").width(1.8).cut(), Layer::line("M9.5 9.3V6H14.5V9.3M8.3 6L12 3.2L15.7 6M3.7 6.5H5.2M18.8 6.5H20.3")]);
/// Line chart.
pub const LINE_CHART: Icon = Icon::line("Line chart", "M3.5 3.5L3.5 18.5Q3.5 20.5 5.5 20.5L20.5 20.5M7.5 15L10.88 10.78Q11.5 10 12.21 10.71L13.79 12.29Q14.5 13 15.15 12.24L20 6.5");
/// Link.
pub const LINK: Icon = Icon::line("Link", "M10 14A4.2 4.2 0 0 0 16 14L19.4 10.6A4.2 4.2 0 0 0 13.4 4.6L12 6M14 10A4.2 4.2 0 0 0 8 10L4.6 13.4A4.2 4.2 0 0 0 10.6 19.4L12 18");
/// Link, off.
pub const LINK_OFF: Icon = Icon::layers("Link, off", &[Layer::line("M10 14A4.2 4.2 0 0 0 16 14L19.4 10.6A4.2 4.2 0 0 0 13.4 4.6L12 6M14 10A4.2 4.2 0 0 0 8 10L4.6 13.4A4.2 4.2 0 0 0 10.6 19.4L12 18"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Lipstick.
pub const LIPSTICK: Icon = Icon::line("Lipstick", "M8.7 14.3H15.3Q16.3 14.3 16.3 15.3V19.7Q16.3 20.7 15.3 20.7H8.7Q7.7 20.7 7.7 19.7V15.3Q7.7 14.3 8.7 14.3ZM9.3 14.3V10H14.7V14.3M10.3 10V6.5L13.7 3.5V10");
/// Lipstick, filled.
pub const LIPSTICK_SOLID: Icon = Icon::layers("Lipstick, filled", &[Layer::solid("M8.7 14.3H15.3Q16.3 14.3 16.3 15.3V19.7Q16.3 20.7 15.3 20.7H8.7Q7.7 20.7 7.7 19.7V15.3Q7.7 14.3 8.7 14.3Z"), Layer::line("M8.7 14.3H15.3Q16.3 14.3 16.3 15.3V19.7Q16.3 20.7 15.3 20.7H8.7Q7.7 20.7 7.7 19.7V15.3Q7.7 14.3 8.7 14.3Z"), Layer::line("M9.3 14.3V10H14.7V14.3M10.3 10V6.5L13.7 3.5V10")]);
/// Lira.
pub const LIRA: Icon = Icon::line("Lira", "M9.5 3.8V20.2Q18 19.7 18 12.5M5.8 11.3L15 7M5.8 15.7L15 11.4");
/// List.
pub const LIST: Icon = Icon::line("List", "M9 6H20M9 12H20M9 18H20M4.5 6H4.6M4.5 12H4.6M4.5 18H4.6");
/// List, problem.
pub const LIST_ALERT: Icon = Icon::layers("List, problem", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// List, fast.
pub const LIST_BOLT: Icon = Icon::layers("List, fast", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// List, done.
pub const LIST_CHECK: Icon = Icon::layers("List, done", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// List, later.
pub const LIST_CLOCK: Icon = Icon::layers("List, later", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// List, discard.
pub const LIST_CLOSE: Icon = Icon::layers("List, discard", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// List, download.
pub const LIST_DOWNLOAD: Icon = Icon::layers("List, download", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// List, edit.
pub const LIST_EDIT: Icon = Icon::layers("List, edit", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// List, settings.
pub const LIST_GEAR: Icon = Icon::layers("List, settings", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// List, favorite.
pub const LIST_HEART: Icon = Icon::layers("List, favorite", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// List, help.
pub const LIST_HELP: Icon = Icon::layers("List, help", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// List, link.
pub const LIST_LINK: Icon = Icon::layers("List, link", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// List, locked.
pub const LIST_LOCK: Icon = Icon::layers("List, locked", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// List, remove.
pub const LIST_MINUS: Icon = Icon::layers("List, remove", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// List, add.
pub const LIST_PLUS: Icon = Icon::layers("List, add", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// List, refresh.
pub const LIST_REFRESH: Icon = Icon::layers("List, refresh", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// List, search.
pub const LIST_SEARCH: Icon = Icon::layers("List, search", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// List, share.
pub const LIST_SHARE: Icon = Icon::layers("List, share", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// List, smart.
pub const LIST_SPARKLE: Icon = Icon::layers("List, smart", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// List, with a star.
pub const LIST_STAR: Icon = Icon::layers("List, with a star", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// List, upload.
pub const LIST_UPLOAD: Icon = Icon::layers("List, upload", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// List, person.
pub const LIST_USER: Icon = Icon::layers("List, person", &[Layer::line("M6.28 2.5L15.52 2.5M6.28 7.54L15.52 7.54M6.28 12.58L15.52 12.58M2.5 2.5L2.58 2.5M2.5 7.54L2.58 7.54M2.5 12.58L2.58 12.58"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Loading.
pub const LOADING: Icon = Icon::line("Loading", "M12 3V7M12 17V21M3 12H7M17 12H21M5.6 5.6L8.5 8.5M15.5 15.5L18.4 18.4M18.4 5.6L15.5 8.5M8.5 15.5L5.6 18.4");
/// Location.
pub const LOCATION: Icon = Icon::line("Location", "M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z");
/// Location, problem.
pub const LOCATION_ALERT: Icon = Icon::layers("Location, problem", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Location, fast.
pub const LOCATION_BOLT: Icon = Icon::layers("Location, fast", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Location, done.
pub const LOCATION_CHECK: Icon = Icon::layers("Location, done", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Location, later.
pub const LOCATION_CLOCK: Icon = Icon::layers("Location, later", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Location, discard.
pub const LOCATION_CLOSE: Icon = Icon::layers("Location, discard", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Location, download.
pub const LOCATION_DOWNLOAD: Icon = Icon::layers("Location, download", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Location, edit.
pub const LOCATION_EDIT: Icon = Icon::layers("Location, edit", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Location, settings.
pub const LOCATION_GEAR: Icon = Icon::layers("Location, settings", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Location, favorite.
pub const LOCATION_HEART: Icon = Icon::layers("Location, favorite", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Location, help.
pub const LOCATION_HELP: Icon = Icon::layers("Location, help", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Location, link.
pub const LOCATION_LINK: Icon = Icon::layers("Location, link", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Location, locked.
pub const LOCATION_LOCK: Icon = Icon::layers("Location, locked", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Location, remove.
pub const LOCATION_MINUS: Icon = Icon::layers("Location, remove", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Location, off.
pub const LOCATION_OFF: Icon = Icon::layers("Location, off", &[Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91ZM9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Location, add.
pub const LOCATION_PLUS: Icon = Icon::layers("Location, add", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Location, refresh.
pub const LOCATION_REFRESH: Icon = Icon::layers("Location, refresh", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Location, search.
pub const LOCATION_SEARCH: Icon = Icon::layers("Location, search", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Location, share.
pub const LOCATION_SHARE: Icon = Icon::layers("Location, share", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Location, filled.
pub const LOCATION_SOLID: Icon = Icon::layers("Location, filled", &[Layer::solid("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91Z"), Layer::line("M10.48 19.91C8.42 17.62 5 13.3 5 9.8C5 5.93 8.13 2.8 12 2.8C15.87 2.8 19 5.93 19 9.8C19 13.3 15.58 17.62 13.52 19.91Q12 21.5 10.48 19.91Z"), Layer::line("M9.5 9.8C9.5 11.18 10.62 12.3 12 12.3C13.38 12.3 14.5 11.18 14.5 9.8C14.5 8.42 13.38 7.3 12 7.3C10.62 7.3 9.5 8.42 9.5 9.8Z").width(1.8).cut()]);
/// Location, smart.
pub const LOCATION_SPARKLE: Icon = Icon::layers("Location, smart", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Location, with a star.
pub const LOCATION_STAR: Icon = Icon::layers("Location, with a star", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Location, upload.
pub const LOCATION_UPLOAD: Icon = Icon::layers("Location, upload", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Location, person.
pub const LOCATION_USER: Icon = Icon::layers("Location, person", &[Layer::line("M7.1 16.87C5.37 14.95 2.5 11.32 2.5 8.38C2.5 5.13 5.13 2.5 8.38 2.5C11.63 2.5 14.26 5.13 14.26 8.38C14.26 11.32 11.39 14.95 9.66 16.87Q8.38 18.21 7.1 16.87ZM6.28 8.38C6.28 9.54 7.22 10.48 8.38 10.48C9.54 10.48 10.48 9.54 10.48 8.38C10.48 7.22 9.54 6.28 8.38 6.28C7.22 6.28 6.28 7.22 6.28 8.38Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Locked.
pub const LOCK: Icon = Icon::line("Locked", "M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5ZM8 10.5V7.5A4 4 0 0 1 16 7.5V10.5");
/// Locked, off.
pub const LOCK_OFF: Icon = Icon::layers("Locked, off", &[Layer::line("M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5ZM8 10.5V7.5A4 4 0 0 1 16 7.5V10.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Locked, filled.
pub const LOCK_SOLID: Icon = Icon::layers("Locked, filled", &[Layer::solid("M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5Z"), Layer::line("M7 10.5H17Q19 10.5 19 12.5V18.5Q19 20.5 17 20.5H7Q5 20.5 5 18.5V12.5Q5 10.5 7 10.5Z"), Layer::line("M8 10.5V7.5A4 4 0 0 1 16 7.5V10.5")]);
/// Lollipop.
pub const LOLLIPOP: Icon = Icon::line("Lollipop", "M8.4 9A5.8 5.8 0 1 0 20 9A5.8 5.8 0 1 0 8.4 9ZM16.9 9A2.7 2.7 0 1 1 14.2 6.3M10 13.2L3.5 20.5");
/// Lollipop, filled.
pub const LOLLIPOP_SOLID: Icon = Icon::layers("Lollipop, filled", &[Layer::solid("M8.4 9A5.8 5.8 0 1 0 20 9A5.8 5.8 0 1 0 8.4 9Z"), Layer::line("M8.4 9A5.8 5.8 0 1 0 20 9A5.8 5.8 0 1 0 8.4 9Z"), Layer::line("M16.9 9A2.7 2.7 0 1 1 14.2 6.3").width(1.8).cut(), Layer::line("M10 13.2L3.5 20.5")]);
/// Lotus.
pub const LOTUS: Icon = Icon::line("Lotus", "M12 4.5C9 8 8.3 13.5 12 18.5C15.7 13.5 15 8 12 4.5ZM8.8 9.3Q6.8 8.2 4.9 8.2C4.7 13.5 7.6 18.3 12 18.5C16.4 18.3 19.3 13.5 19.1 8.2Q17.2 8.2 15.2 9.3M4.7 12.8Q3.6 12.8 2.8 13.2C4 16.8 7.5 18.6 12 18.5C16.5 18.6 20 16.8 21.2 13.2Q20.4 12.8 19.3 12.8");
/// Lotus, filled.
pub const LOTUS_SOLID: Icon = Icon::layers("Lotus, filled", &[Layer::solid("M12 4.5C9 8 8.3 13.5 12 18.5C15.7 13.5 15 8 12 4.5Z"), Layer::line("M12 4.5C9 8 8.3 13.5 12 18.5C15.7 13.5 15 8 12 4.5Z"), Layer::line("M8.8 9.3Q6.8 8.2 4.9 8.2C4.7 13.5 7.6 18.3 12 18.5C16.4 18.3 19.3 13.5 19.1 8.2Q17.2 8.2 15.2 9.3M4.7 12.8Q3.6 12.8 2.8 13.2C4 16.8 7.5 18.6 12 18.5C16.5 18.6 20 16.8 21.2 13.2Q20.4 12.8 19.3 12.8")]);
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
pub const MAIL_ALERT: Icon = Icon::layers("Mail, problem", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Mail, fast.
pub const MAIL_BOLT: Icon = Icon::layers("Mail, fast", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Mail, done.
pub const MAIL_CHECK: Icon = Icon::layers("Mail, done", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Mail, later.
pub const MAIL_CLOCK: Icon = Icon::layers("Mail, later", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Mail, discard.
pub const MAIL_CLOSE: Icon = Icon::layers("Mail, discard", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Mail, download.
pub const MAIL_DOWNLOAD: Icon = Icon::layers("Mail, download", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Mail, edit.
pub const MAIL_EDIT: Icon = Icon::layers("Mail, edit", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Mail, settings.
pub const MAIL_GEAR: Icon = Icon::layers("Mail, settings", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Mail, favorite.
pub const MAIL_HEART: Icon = Icon::layers("Mail, favorite", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Mail, help.
pub const MAIL_HELP: Icon = Icon::layers("Mail, help", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Mail, link.
pub const MAIL_LINK: Icon = Icon::layers("Mail, link", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Mail, locked.
pub const MAIL_LOCK: Icon = Icon::layers("Mail, locked", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Mail, remove.
pub const MAIL_MINUS: Icon = Icon::layers("Mail, remove", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Mail, off.
pub const MAIL_OFF: Icon = Icon::layers("Mail, off", &[Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5ZM3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Read mail.
pub const MAIL_OPEN: Icon = Icon::line("Read mail", "M4.13 9.18L10.87 4.32Q12 3.5 13.13 4.32L19.87 9.18Q21 10 21 11.4L21 18Q21 20 19 20L5 20Q3 20 3 18L3 11.4Q3 10 4.13 9.18ZM4 11L12 16L20 11");
/// Read mail, filled.
pub const MAIL_OPEN_SOLID: Icon = Icon::layers("Read mail, filled", &[Layer::solid("M4.13 9.18L10.87 4.32Q12 3.5 13.13 4.32L19.87 9.18Q21 10 21 11.4L21 18Q21 20 19 20L5 20Q3 20 3 18L3 11.4Q3 10 4.13 9.18Z"), Layer::line("M4.13 9.18L10.87 4.32Q12 3.5 13.13 4.32L19.87 9.18Q21 10 21 11.4L21 18Q21 20 19 20L5 20Q3 20 3 18L3 11.4Q3 10 4.13 9.18Z"), Layer::line("M4 11L12 16L20 11").width(1.8).cut()]);
/// Mail, add.
pub const MAIL_PLUS: Icon = Icon::layers("Mail, add", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Mail, refresh.
pub const MAIL_REFRESH: Icon = Icon::layers("Mail, refresh", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Mail, search.
pub const MAIL_SEARCH: Icon = Icon::layers("Mail, search", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Mail, share.
pub const MAIL_SHARE: Icon = Icon::layers("Mail, share", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Mail, filled.
pub const MAIL_SOLID: Icon = Icon::layers("Mail, filled", &[Layer::solid("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5Z"), Layer::line("M5 5.5L19 5.5Q21.5 5.5 21.5 8L21.5 16Q21.5 18.5 19 18.5L5 18.5Q2.5 18.5 2.5 16L2.5 8Q2.5 5.5 5 5.5Z"), Layer::line("M3.5 7.5L10.86 12.69Q12 13.5 13.14 12.69L20.5 7.5").width(1.8).cut()]);
/// Mail, smart.
pub const MAIL_SPARKLE: Icon = Icon::layers("Mail, smart", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Mail, with a star.
pub const MAIL_STAR: Icon = Icon::layers("Mail, with a star", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Mail, upload.
pub const MAIL_UPLOAD: Icon = Icon::layers("Mail, upload", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Mail, person.
pub const MAIL_USER: Icon = Icon::layers("Mail, person", &[Layer::line("M4.6 2.5L16.36 2.5Q18.46 2.5 18.46 4.6L18.46 11.32Q18.46 13.42 16.36 13.42L4.6 13.42Q2.5 13.42 2.5 11.32L2.5 4.6Q2.5 2.5 4.6 2.5ZM3.34 4.18L9.52 8.54Q10.48 9.22 11.44 8.54L17.62 4.18"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Mailbox.
pub const MAILBOX: Icon = Icon::line("Mailbox", "M7.5 5.5H16.5Q21 5.5 21 10V16.5H3V10Q3 5.5 7.5 5.5ZM12 16.5V10Q12 5.5 7.5 5.5M15.7 10.5H18M12 16.5V21");
/// Mailbox, filled.
pub const MAILBOX_SOLID: Icon = Icon::layers("Mailbox, filled", &[Layer::solid("M7.5 5.5H16.5Q21 5.5 21 10V16.5H3V10Q3 5.5 7.5 5.5Z"), Layer::line("M7.5 5.5H16.5Q21 5.5 21 10V16.5H3V10Q3 5.5 7.5 5.5Z"), Layer::line("M12 16.5V10Q12 5.5 7.5 5.5M15.7 10.5H18").width(1.8).cut(), Layer::line("M12 16.5V21")]);
/// Male.
pub const MALE: Icon = Icon::line("Male", "M4 14.3A5.7 5.7 0 1 0 15.4 14.3A5.7 5.7 0 1 0 4 14.3ZM13.8 10.2L20 4M14.7 4H20V9.3");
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
pub const MICROPHONE_OFF: Icon = Icon::layers("Microphone, off", &[Layer::line("M12 3Q15 3 15 6V11.5Q15 14.5 12 14.5T9 11.5V6Q9 3 12 3ZM5.5 11.5C5.5 15.3 8.3 18 12 18S18.5 15.3 18.5 11.5M12 18V21"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Microphone, filled.
pub const MICROPHONE_SOLID: Icon = Icon::layers("Microphone, filled", &[Layer::solid("M12 3Q15 3 15 6V11.5Q15 14.5 12 14.5T9 11.5V6Q9 3 12 3Z"), Layer::line("M12 3Q15 3 15 6V11.5Q15 14.5 12 14.5T9 11.5V6Q9 3 12 3Z"), Layer::line("M5.5 11.5C5.5 15.3 8.3 18 12 18S18.5 15.3 18.5 11.5M12 18V21")]);
/// Microscope.
pub const MICROSCOPE: Icon = Icon::line("Microscope", "M8.2 3.3H10.4Q11.6 3.3 11.6 4.5V12.1Q11.6 13.3 10.4 13.3H8.2Q7 13.3 7 12.1V4.5Q7 3.3 8.2 3.3ZM4.5 20.5H19.5M6.5 16.8H12.2M11.6 7.3Q18.3 7.8 18.3 14T14.2 20.5");
/// Microscope, filled.
pub const MICROSCOPE_SOLID: Icon = Icon::layers("Microscope, filled", &[Layer::solid("M8.2 3.3H10.4Q11.6 3.3 11.6 4.5V12.1Q11.6 13.3 10.4 13.3H8.2Q7 13.3 7 12.1V4.5Q7 3.3 8.2 3.3Z"), Layer::line("M8.2 3.3H10.4Q11.6 3.3 11.6 4.5V12.1Q11.6 13.3 10.4 13.3H8.2Q7 13.3 7 12.1V4.5Q7 3.3 8.2 3.3Z"), Layer::line("M4.5 20.5H19.5M6.5 16.8H12.2M11.6 7.3Q18.3 7.8 18.3 14T14.2 20.5")]);
/// Microwave.
pub const MICROWAVE: Icon = Icon::line("Microwave", "M5.5 5.5H18.5Q21 5.5 21 8V16Q21 18.5 18.5 18.5H5.5Q3 18.5 3 16V8Q3 5.5 5.5 5.5ZM16 5.5V18.5M6.8 9.2H12.4V14.8H6.8ZM18.5 9.5H18.6M18.5 13H18.6");
/// Microwave, filled.
pub const MICROWAVE_SOLID: Icon = Icon::layers("Microwave, filled", &[Layer::solid("M5.5 5.5H18.5Q21 5.5 21 8V16Q21 18.5 18.5 18.5H5.5Q3 18.5 3 16V8Q3 5.5 5.5 5.5Z"), Layer::line("M5.5 5.5H18.5Q21 5.5 21 8V16Q21 18.5 18.5 18.5H5.5Q3 18.5 3 16V8Q3 5.5 5.5 5.5Z"), Layer::line("M16 5.5V18.5M6.8 9.2H12.4V14.8H6.8ZM18.5 9.5H18.6M18.5 13H18.6").width(1.8).cut()]);
/// Milk.
pub const MILK: Icon = Icon::line("Milk", "M8.5 3.5H15.5V6.8L18 10.8V19Q18 20.5 16.5 20.5H7.5Q6 20.5 6 19V10.8L8.5 6.8ZM8.5 6.8H15.5M6 11.5H18");
/// Milk, filled.
pub const MILK_SOLID: Icon = Icon::layers("Milk, filled", &[Layer::solid("M8.5 3.5H15.5V6.8L18 10.8V19Q18 20.5 16.5 20.5H7.5Q6 20.5 6 19V10.8L8.5 6.8Z"), Layer::line("M8.5 3.5H15.5V6.8L18 10.8V19Q18 20.5 16.5 20.5H7.5Q6 20.5 6 19V10.8L8.5 6.8Z"), Layer::line("M8.5 6.8H15.5M6 11.5H18").width(1.8).cut()]);
/// Remove.
pub const MINUS: Icon = Icon::line("Remove", "M5 12H19");
/// Mirror.
pub const MIRROR: Icon = Icon::line("Mirror", "M6 9.5A6 6.5 0 1 0 18 9.5A6 6.5 0 1 0 6 9.5ZM9.5 10.3L12.8 7M12 16V20.7M8 20.7H16");
/// Mirror, filled.
pub const MIRROR_SOLID: Icon = Icon::layers("Mirror, filled", &[Layer::solid("M6 9.5A6 6.5 0 1 0 18 9.5A6 6.5 0 1 0 6 9.5Z"), Layer::line("M6 9.5A6 6.5 0 1 0 18 9.5A6 6.5 0 1 0 6 9.5Z"), Layer::line("M9.5 10.3L12.8 7").width(1.8).cut(), Layer::line("M12 16V20.7M8 20.7H16")]);
/// Mixer.
pub const MIXER: Icon = Icon::line("Mixer", "M6 3.5V11M6 16V20.5M12 3.5V6M12 11V20.5M18 3.5V13M18 18V20.5M3.5 13.5A2.5 2.5 0 1 0 8.5 13.5A2.5 2.5 0 1 0 3.5 13.5ZM9.5 8.5A2.5 2.5 0 1 0 14.5 8.5A2.5 2.5 0 1 0 9.5 8.5ZM15.5 15.5A2.5 2.5 0 1 0 20.5 15.5A2.5 2.5 0 1 0 15.5 15.5Z");
/// Mobile phone.
pub const MOBILE: Icon = Icon::line("Mobile phone", "M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13");
/// Mobile phone, problem.
pub const MOBILE_ALERT: Icon = Icon::layers("Mobile phone, problem", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Mobile phone, fast.
pub const MOBILE_BOLT: Icon = Icon::layers("Mobile phone, fast", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Mobile phone, done.
pub const MOBILE_CHECK: Icon = Icon::layers("Mobile phone, done", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Mobile phone, later.
pub const MOBILE_CLOCK: Icon = Icon::layers("Mobile phone, later", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Mobile phone, discard.
pub const MOBILE_CLOSE: Icon = Icon::layers("Mobile phone, discard", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Mobile phone, download.
pub const MOBILE_DOWNLOAD: Icon = Icon::layers("Mobile phone, download", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Mobile phone, edit.
pub const MOBILE_EDIT: Icon = Icon::layers("Mobile phone, edit", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Mobile phone, settings.
pub const MOBILE_GEAR: Icon = Icon::layers("Mobile phone, settings", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Mobile phone, help.
pub const MOBILE_HELP: Icon = Icon::layers("Mobile phone, help", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Mobile phone, link.
pub const MOBILE_LINK: Icon = Icon::layers("Mobile phone, link", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Mobile phone, locked.
pub const MOBILE_LOCK: Icon = Icon::layers("Mobile phone, locked", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Mobile phone, remove.
pub const MOBILE_MINUS: Icon = Icon::layers("Mobile phone, remove", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Mobile phone, off.
pub const MOBILE_OFF: Icon = Icon::layers("Mobile phone, off", &[Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8ZM11 17.8H13"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Mobile phone, add.
pub const MOBILE_PLUS: Icon = Icon::layers("Mobile phone, add", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Mobile phone, refresh.
pub const MOBILE_REFRESH: Icon = Icon::layers("Mobile phone, refresh", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Mobile phone, search.
pub const MOBILE_SEARCH: Icon = Icon::layers("Mobile phone, search", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Mobile phone, share.
pub const MOBILE_SHARE: Icon = Icon::layers("Mobile phone, share", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Mobile phone, filled.
pub const MOBILE_SOLID: Icon = Icon::layers("Mobile phone, filled", &[Layer::solid("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8Z"), Layer::line("M9.3 2.8H14.7Q17 2.8 17 5.1V18.9Q17 21.2 14.7 21.2H9.3Q7 21.2 7 18.9V5.1Q7 2.8 9.3 2.8Z"), Layer::line("M11 17.8H13").width(1.8).cut()]);
/// Mobile phone, smart.
pub const MOBILE_SPARKLE: Icon = Icon::layers("Mobile phone, smart", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Mobile phone, upload.
pub const MOBILE_UPLOAD: Icon = Icon::layers("Mobile phone, upload", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Mobile phone, person.
pub const MOBILE_USER: Icon = Icon::layers("Mobile phone, person", &[Layer::line("M4.43 2.5L8.97 2.5Q10.9 2.5 10.9 4.43L10.9 16.02Q10.9 17.96 8.97 17.96L4.43 17.96Q2.5 17.96 2.5 16.02L2.5 4.43Q2.5 2.5 4.43 2.5ZM5.86 15.1L7.54 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Money bag.
pub const MONEY_BAG: Icon = Icon::line("Money bag", "M9.3 8H14.7C17.7 10.3 20 13.3 20 16.2Q20 20.7 15.5 20.7H8.5Q4 20.7 4 16.2C4 13.3 6.3 10.3 9.3 8ZM9.8 14.6A2.2 2.2 0 1 0 14.2 14.6A2.2 2.2 0 1 0 9.8 14.6ZM9.3 8L7.6 3.8Q12 5.4 16.4 3.8L14.7 8");
/// Money bag, filled.
pub const MONEY_BAG_SOLID: Icon = Icon::layers("Money bag, filled", &[Layer::solid("M9.3 8H14.7C17.7 10.3 20 13.3 20 16.2Q20 20.7 15.5 20.7H8.5Q4 20.7 4 16.2C4 13.3 6.3 10.3 9.3 8Z"), Layer::line("M9.3 8H14.7C17.7 10.3 20 13.3 20 16.2Q20 20.7 15.5 20.7H8.5Q4 20.7 4 16.2C4 13.3 6.3 10.3 9.3 8Z"), Layer::line("M9.8 14.6A2.2 2.2 0 1 0 14.2 14.6A2.2 2.2 0 1 0 9.8 14.6Z").width(1.8).cut(), Layer::line("M9.3 8L7.6 3.8Q12 5.4 16.4 3.8L14.7 8")]);
/// Dark.
pub const MOON: Icon = Icon::solid("Dark", "M21.09 16.93C19.16 20.08 15.6 22.04 11.73 21.78C6.62 21.44 2.56 17.38 2.22 12.27C1.96 8.4 3.92 4.84 7.06 2.91C8.41 2.38 9.25 3.38 8.46 4.6C7.32 7.62 7.97 11.17 10.4 13.6C12.83 16.03 16.38 16.68 19.4 15.54C20.62 14.75 21.62 15.59 21.09 16.93Z");
/// Dark, outline.
pub const MOON_LINE: Icon = Icon::line("Dark, outline", "M20.18 16.44C18.44 19.27 15.24 21.04 11.76 20.8C7.16 20.5 3.5 16.84 3.2 12.24C2.96 8.76 4.73 5.56 7.55 3.82C8.77 3.34 9.53 4.24 8.81 5.34C7.79 8.06 8.37 11.25 10.56 13.44C12.75 15.63 15.94 16.21 18.66 15.19C19.76 14.47 20.66 15.23 20.18 16.44Z");
/// More.
pub const MORE: Icon = Icon::solid("More", "M3.6 12A1.8 1.8 0 1 0 7.2 12A1.8 1.8 0 1 0 3.6 12ZM10.2 12A1.8 1.8 0 1 0 13.8 12A1.8 1.8 0 1 0 10.2 12ZM16.8 12A1.8 1.8 0 1 0 20.4 12A1.8 1.8 0 1 0 16.8 12Z");
/// More.
pub const MORE_VERTICAL: Icon = Icon::solid("More", "M10.2 5.4A1.8 1.8 0 1 0 13.8 5.4A1.8 1.8 0 1 0 10.2 5.4ZM10.2 12A1.8 1.8 0 1 0 13.8 12A1.8 1.8 0 1 0 10.2 12ZM10.2 18.6A1.8 1.8 0 1 0 13.8 18.6A1.8 1.8 0 1 0 10.2 18.6Z");
/// Motorcycle.
pub const MOTORCYCLE: Icon = Icon::line("Motorcycle", "M2.7 16.3A3 3 0 1 0 8.7 16.3A3 3 0 1 0 2.7 16.3ZM15.3 16.3A3 3 0 1 0 21.3 16.3A3 3 0 1 0 15.3 16.3ZM5.7 16.3H11.7L15.3 11M3.8 10.5H8.5L11.5 13H14M12.8 6.8H15.2L18.3 16.3");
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
/// Mushroom.
pub const MUSHROOM: Icon = Icon::line("Mushroom", "M3.5 11.5C3.5 6.8 7.2 3.5 12 3.5C16.8 3.5 20.5 6.8 20.5 11.5Q20.5 13 19 13H15V17.5Q15 20.5 12 20.5T9 17.5V13H5Q3.5 13 3.5 11.5ZM9 13H15M7.9 9H8M12.2 7H12.3M15.9 9.4H16");
/// Mushroom, filled.
pub const MUSHROOM_SOLID: Icon = Icon::layers("Mushroom, filled", &[Layer::solid("M3.5 11.5C3.5 6.8 7.2 3.5 12 3.5C16.8 3.5 20.5 6.8 20.5 11.5Q20.5 13 19 13H15V17.5Q15 20.5 12 20.5T9 17.5V13H5Q3.5 13 3.5 11.5Z"), Layer::line("M3.5 11.5C3.5 6.8 7.2 3.5 12 3.5C16.8 3.5 20.5 6.8 20.5 11.5Q20.5 13 19 13H15V17.5Q15 20.5 12 20.5T9 17.5V13H5Q3.5 13 3.5 11.5Z"), Layer::line("M9 13H15M7.9 9H8M12.2 7H12.3M15.9 9.4H16").width(1.8).cut()]);
/// Music.
pub const MUSIC: Icon = Icon::line("Music", "M9 17.5V5.5L19.5 3.5V15.5M4 17.5A2.5 2.5 0 1 0 9 17.5A2.5 2.5 0 1 0 4 17.5ZM14.5 15.5A2.5 2.5 0 1 0 19.5 15.5A2.5 2.5 0 1 0 14.5 15.5Z");
/// Music, off.
pub const MUSIC_OFF: Icon = Icon::layers("Music, off", &[Layer::line("M9 17.5V5.5L19.5 3.5V15.5M4 17.5A2.5 2.5 0 1 0 9 17.5A2.5 2.5 0 1 0 4 17.5ZM14.5 15.5A2.5 2.5 0 1 0 19.5 15.5A2.5 2.5 0 1 0 14.5 15.5Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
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
/// Clear night.
pub const NIGHT: Icon = Icon::line("Clear night", "M19.5 14.5A8.3 8.3 0 1 1 9.7 4.2A6.9 6.9 0 0 0 19.5 14.5ZM17.3 3.2V8.6M14.6 5.9H20");
/// Clear night, filled.
pub const NIGHT_SOLID: Icon = Icon::layers("Clear night, filled", &[Layer::solid("M19.5 14.5A8.3 8.3 0 1 1 9.7 4.2A6.9 6.9 0 0 0 19.5 14.5Z"), Layer::line("M19.5 14.5A8.3 8.3 0 1 1 9.7 4.2A6.9 6.9 0 0 0 19.5 14.5Z"), Layer::line("M17.3 3.2V8.6M14.6 5.9H20")]);
/// Connected.
pub const NODES: Icon = Icon::line("Connected", "M3.3 12A2.7 2.7 0 1 0 8.7 12A2.7 2.7 0 1 0 3.3 12ZM14.8 5.8A2.7 2.7 0 1 0 20.2 5.8A2.7 2.7 0 1 0 14.8 5.8ZM14.8 18.2A2.7 2.7 0 1 0 20.2 18.2A2.7 2.7 0 1 0 14.8 18.2ZM8.4 10.7L15.1 7.1M8.4 13.3L15.1 16.9");
/// Connected, filled.
pub const NODES_SOLID: Icon = Icon::layers("Connected, filled", &[Layer::solid("M3.3 12A2.7 2.7 0 1 0 8.7 12A2.7 2.7 0 1 0 3.3 12ZM14.8 5.8A2.7 2.7 0 1 0 20.2 5.8A2.7 2.7 0 1 0 14.8 5.8ZM14.8 18.2A2.7 2.7 0 1 0 20.2 18.2A2.7 2.7 0 1 0 14.8 18.2Z"), Layer::line("M3.3 12A2.7 2.7 0 1 0 8.7 12A2.7 2.7 0 1 0 3.3 12ZM14.8 5.8A2.7 2.7 0 1 0 20.2 5.8A2.7 2.7 0 1 0 14.8 5.8ZM14.8 18.2A2.7 2.7 0 1 0 20.2 18.2A2.7 2.7 0 1 0 14.8 18.2Z"), Layer::line("M8.4 10.7L15.1 7.1M8.4 13.3L15.1 16.9")]);
/// Noodles.
pub const NOODLES: Icon = Icon::line("Noodles", "M3.5 12H20.5C20.5 16.5 17.5 20 13.5 20H10.5C6.5 20 3.5 16.5 3.5 12ZM8 12V6M11.7 12V5.2M15.4 12V4.4M4.5 6.7L20 3.4");
/// Noodles, filled.
pub const NOODLES_SOLID: Icon = Icon::layers("Noodles, filled", &[Layer::solid("M3.5 12H20.5C20.5 16.5 17.5 20 13.5 20H10.5C6.5 20 3.5 16.5 3.5 12Z"), Layer::line("M3.5 12H20.5C20.5 16.5 17.5 20 13.5 20H10.5C6.5 20 3.5 16.5 3.5 12Z"), Layer::line("M8 12V6M11.7 12V5.2M15.4 12V4.4M4.5 6.7L20 3.4")]);
/// Not equal.
pub const NOT_EQUAL: Icon = Icon::line("Not equal", "M5 8.7H19M5 15.3H19M16 4.3L8 19.7");
/// Note.
pub const NOTE: Icon = Icon::line("Note", "M5.5 3.5L18.5 3.5Q20.5 3.5 20.5 5.5L20.5 13.2Q20.5 14 19.93 14.57L14.57 19.93Q14 20.5 13.2 20.5L5.5 20.5Q3.5 20.5 3.5 18.5L3.5 5.5Q3.5 3.5 5.5 3.5ZM14 20V16Q14 14 16 14H20M7.5 8.5H16M7.5 12.5H11");
/// Note, problem.
pub const NOTE_ALERT: Icon = Icon::layers("Note, problem", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Note, fast.
pub const NOTE_BOLT: Icon = Icon::layers("Note, fast", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Note, done.
pub const NOTE_CHECK: Icon = Icon::layers("Note, done", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Note, later.
pub const NOTE_CLOCK: Icon = Icon::layers("Note, later", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Note, discard.
pub const NOTE_CLOSE: Icon = Icon::layers("Note, discard", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Note, download.
pub const NOTE_DOWNLOAD: Icon = Icon::layers("Note, download", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Note, edit.
pub const NOTE_EDIT: Icon = Icon::layers("Note, edit", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Note, settings.
pub const NOTE_GEAR: Icon = Icon::layers("Note, settings", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Note, favorite.
pub const NOTE_HEART: Icon = Icon::layers("Note, favorite", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Note, help.
pub const NOTE_HELP: Icon = Icon::layers("Note, help", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Note, link.
pub const NOTE_LINK: Icon = Icon::layers("Note, link", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Note, locked.
pub const NOTE_LOCK: Icon = Icon::layers("Note, locked", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Note, remove.
pub const NOTE_MINUS: Icon = Icon::layers("Note, remove", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Note, add.
pub const NOTE_PLUS: Icon = Icon::layers("Note, add", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Note, refresh.
pub const NOTE_REFRESH: Icon = Icon::layers("Note, refresh", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Note, search.
pub const NOTE_SEARCH: Icon = Icon::layers("Note, search", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Note, share.
pub const NOTE_SHARE: Icon = Icon::layers("Note, share", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Note, filled.
pub const NOTE_SOLID: Icon = Icon::layers("Note, filled", &[Layer::solid("M5.5 3.5L18.5 3.5Q20.5 3.5 20.5 5.5L20.5 13.2Q20.5 14 19.93 14.57L14.57 19.93Q14 20.5 13.2 20.5L5.5 20.5Q3.5 20.5 3.5 18.5L3.5 5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M5.5 3.5L18.5 3.5Q20.5 3.5 20.5 5.5L20.5 13.2Q20.5 14 19.93 14.57L14.57 19.93Q14 20.5 13.2 20.5L5.5 20.5Q3.5 20.5 3.5 18.5L3.5 5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M14 20V16Q14 14 16 14H20M7.5 8.5H16M7.5 12.5H11").width(1.8).cut()]);
/// Note, smart.
pub const NOTE_SPARKLE: Icon = Icon::layers("Note, smart", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Note, with a star.
pub const NOTE_STAR: Icon = Icon::layers("Note, with a star", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Note, upload.
pub const NOTE_UPLOAD: Icon = Icon::layers("Note, upload", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Note, person.
pub const NOTE_USER: Icon = Icon::layers("Note, person", &[Layer::line("M4.35 2.5L14.93 2.5Q16.78 2.5 16.78 4.35L16.78 14.93Q16.78 16.78 14.93 16.78L4.35 16.78Q2.5 16.78 2.5 14.93L2.5 4.35Q2.5 2.5 4.35 2.5ZM5.86 6.7L13 6.7M5.86 10.06L8.38 10.06"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Notebook.
pub const NOTEBOOK: Icon = Icon::line("Notebook", "M7.5 3.5H17.5Q19.5 3.5 19.5 5.5V18.5Q19.5 20.5 17.5 20.5H7.5Q5.5 20.5 5.5 18.5V5.5Q5.5 3.5 7.5 3.5ZM10 3.5V20.5M3.5 8H6.5M3.5 12H6.5M3.5 16H6.5");
/// Notebook, filled.
pub const NOTEBOOK_SOLID: Icon = Icon::layers("Notebook, filled", &[Layer::solid("M7.5 3.5H17.5Q19.5 3.5 19.5 5.5V18.5Q19.5 20.5 17.5 20.5H7.5Q5.5 20.5 5.5 18.5V5.5Q5.5 3.5 7.5 3.5Z"), Layer::line("M7.5 3.5H17.5Q19.5 3.5 19.5 5.5V18.5Q19.5 20.5 17.5 20.5H7.5Q5.5 20.5 5.5 18.5V5.5Q5.5 3.5 7.5 3.5Z"), Layer::line("M10 3.5V20.5").width(1.8).cut(), Layer::line("M3.5 8H6.5M3.5 12H6.5M3.5 16H6.5")]);
/// Numbered list.
pub const NUMBERED_LIST: Icon = Icon::line("Numbered list", "M10 6H20M10 12H20M10 18H20M3.8 4.8L5.2 4V8.5M3.6 15.2Q4.8 14 5.9 15.2T3.6 19H6.2");
/// Nut.
pub const NUT: Icon = Icon::line("Nut", "M14.5 4.21Q16.5 4.21 17.5 5.94L20 10.27Q21 12 20 13.73L17.5 18.06Q16.5 19.79 14.5 19.79L9.5 19.79Q7.5 19.79 6.5 18.06L4 13.73Q3 12 4 10.27L6.5 5.94Q7.5 4.21 9.5 4.21ZM9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12Z");
/// Nut, filled.
pub const NUT_SOLID: Icon = Icon::layers("Nut, filled", &[Layer::solid("M14.5 4.21Q16.5 4.21 17.5 5.94L20 10.27Q21 12 20 13.73L17.5 18.06Q16.5 19.79 14.5 19.79L9.5 19.79Q7.5 19.79 6.5 18.06L4 13.73Q3 12 4 10.27L6.5 5.94Q7.5 4.21 9.5 4.21Z"), Layer::line("M14.5 4.21Q16.5 4.21 17.5 5.94L20 10.27Q21 12 20 13.73L17.5 18.06Q16.5 19.79 14.5 19.79L9.5 19.79Q7.5 19.79 6.5 18.06L4 13.73Q3 12 4 10.27L6.5 5.94Q7.5 4.21 9.5 4.21Z"), Layer::solid("M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12Z").cut()]);
/// Align bottoms.
pub const OBJECTS_BOTTOM: Icon = Icon::line("Align bottoms", "M6.8 16.5L9.2 16.5Q10.2 16.5 10.2 15.5L10.2 4.5Q10.2 3.5 9.2 3.5L6.8 3.5Q5.8 3.5 5.8 4.5L5.8 15.5Q5.8 16.5 6.8 16.5ZM14.8 16.5L17.2 16.5Q18.2 16.5 18.2 15.5L18.2 10Q18.2 9 17.2 9L14.8 9Q13.8 9 13.8 10L13.8 15.5Q13.8 16.5 14.8 16.5ZM3.3 20.3L20.7 20.3");
/// Align bottoms, filled.
pub const OBJECTS_BOTTOM_SOLID: Icon = Icon::layers("Align bottoms, filled", &[Layer::solid("M6.8 16.5L9.2 16.5Q10.2 16.5 10.2 15.5L10.2 4.5Q10.2 3.5 9.2 3.5L6.8 3.5Q5.8 3.5 5.8 4.5L5.8 15.5Q5.8 16.5 6.8 16.5ZM14.8 16.5L17.2 16.5Q18.2 16.5 18.2 15.5L18.2 10Q18.2 9 17.2 9L14.8 9Q13.8 9 13.8 10L13.8 15.5Q13.8 16.5 14.8 16.5Z"), Layer::line("M6.8 16.5L9.2 16.5Q10.2 16.5 10.2 15.5L10.2 4.5Q10.2 3.5 9.2 3.5L6.8 3.5Q5.8 3.5 5.8 4.5L5.8 15.5Q5.8 16.5 6.8 16.5ZM14.8 16.5L17.2 16.5Q18.2 16.5 18.2 15.5L18.2 10Q18.2 9 17.2 9L14.8 9Q13.8 9 13.8 10L13.8 15.5Q13.8 16.5 14.8 16.5Z"), Layer::line("M3.3 20.3L20.7 20.3")]);
/// Align centers.
pub const OBJECTS_CENTER: Icon = Icon::line("Align centers", "M4.5 6.8L4.5 9.2Q4.5 10.2 5.5 10.2L18.5 10.2Q19.5 10.2 19.5 9.2L19.5 6.8Q19.5 5.8 18.5 5.8L5.5 5.8Q4.5 5.8 4.5 6.8ZM7.5 14.8L7.5 17.2Q7.5 18.2 8.5 18.2L15.5 18.2Q16.5 18.2 16.5 17.2L16.5 14.8Q16.5 13.8 15.5 13.8L8.5 13.8Q7.5 13.8 7.5 14.8ZM12 2.8L12 5.8M12 10.2L12 13.8M12 18.2L12 21.2");
/// Align centers, filled.
pub const OBJECTS_CENTER_SOLID: Icon = Icon::layers("Align centers, filled", &[Layer::solid("M4.5 6.8L4.5 9.2Q4.5 10.2 5.5 10.2L18.5 10.2Q19.5 10.2 19.5 9.2L19.5 6.8Q19.5 5.8 18.5 5.8L5.5 5.8Q4.5 5.8 4.5 6.8ZM7.5 14.8L7.5 17.2Q7.5 18.2 8.5 18.2L15.5 18.2Q16.5 18.2 16.5 17.2L16.5 14.8Q16.5 13.8 15.5 13.8L8.5 13.8Q7.5 13.8 7.5 14.8Z"), Layer::line("M4.5 6.8L4.5 9.2Q4.5 10.2 5.5 10.2L18.5 10.2Q19.5 10.2 19.5 9.2L19.5 6.8Q19.5 5.8 18.5 5.8L5.5 5.8Q4.5 5.8 4.5 6.8ZM7.5 14.8L7.5 17.2Q7.5 18.2 8.5 18.2L15.5 18.2Q16.5 18.2 16.5 17.2L16.5 14.8Q16.5 13.8 15.5 13.8L8.5 13.8Q7.5 13.8 7.5 14.8Z"), Layer::line("M12 2.8L12 5.8M12 10.2L12 13.8M12 18.2L12 21.2")]);
/// Align left edges.
pub const OBJECTS_LEFT: Icon = Icon::line("Align left edges", "M7.5 6.8L7.5 9.2Q7.5 10.2 8.5 10.2L19.5 10.2Q20.5 10.2 20.5 9.2L20.5 6.8Q20.5 5.8 19.5 5.8L8.5 5.8Q7.5 5.8 7.5 6.8ZM7.5 14.8L7.5 17.2Q7.5 18.2 8.5 18.2L14 18.2Q15 18.2 15 17.2L15 14.8Q15 13.8 14 13.8L8.5 13.8Q7.5 13.8 7.5 14.8ZM3.7 3.3L3.7 20.7");
/// Align left edges, filled.
pub const OBJECTS_LEFT_SOLID: Icon = Icon::layers("Align left edges, filled", &[Layer::solid("M7.5 6.8L7.5 9.2Q7.5 10.2 8.5 10.2L19.5 10.2Q20.5 10.2 20.5 9.2L20.5 6.8Q20.5 5.8 19.5 5.8L8.5 5.8Q7.5 5.8 7.5 6.8ZM7.5 14.8L7.5 17.2Q7.5 18.2 8.5 18.2L14 18.2Q15 18.2 15 17.2L15 14.8Q15 13.8 14 13.8L8.5 13.8Q7.5 13.8 7.5 14.8Z"), Layer::line("M7.5 6.8L7.5 9.2Q7.5 10.2 8.5 10.2L19.5 10.2Q20.5 10.2 20.5 9.2L20.5 6.8Q20.5 5.8 19.5 5.8L8.5 5.8Q7.5 5.8 7.5 6.8ZM7.5 14.8L7.5 17.2Q7.5 18.2 8.5 18.2L14 18.2Q15 18.2 15 17.2L15 14.8Q15 13.8 14 13.8L8.5 13.8Q7.5 13.8 7.5 14.8Z"), Layer::line("M3.7 3.3L3.7 20.7")]);
/// Align middles.
pub const OBJECTS_MIDDLE: Icon = Icon::line("Align middles", "M6.8 4.5H9.2Q10.2 4.5 10.2 5.5V18.5Q10.2 19.5 9.2 19.5H6.8Q5.8 19.5 5.8 18.5V5.5Q5.8 4.5 6.8 4.5ZM14.8 7.5H17.2Q18.2 7.5 18.2 8.5V15.5Q18.2 16.5 17.2 16.5H14.8Q13.8 16.5 13.8 15.5V8.5Q13.8 7.5 14.8 7.5ZM2.8 12H5.8M10.2 12H13.8M18.2 12H21.2");
/// Align middles, filled.
pub const OBJECTS_MIDDLE_SOLID: Icon = Icon::layers("Align middles, filled", &[Layer::solid("M6.8 4.5H9.2Q10.2 4.5 10.2 5.5V18.5Q10.2 19.5 9.2 19.5H6.8Q5.8 19.5 5.8 18.5V5.5Q5.8 4.5 6.8 4.5ZM14.8 7.5H17.2Q18.2 7.5 18.2 8.5V15.5Q18.2 16.5 17.2 16.5H14.8Q13.8 16.5 13.8 15.5V8.5Q13.8 7.5 14.8 7.5Z"), Layer::line("M6.8 4.5H9.2Q10.2 4.5 10.2 5.5V18.5Q10.2 19.5 9.2 19.5H6.8Q5.8 19.5 5.8 18.5V5.5Q5.8 4.5 6.8 4.5ZM14.8 7.5H17.2Q18.2 7.5 18.2 8.5V15.5Q18.2 16.5 17.2 16.5H14.8Q13.8 16.5 13.8 15.5V8.5Q13.8 7.5 14.8 7.5Z"), Layer::line("M2.8 12H5.8M10.2 12H13.8M18.2 12H21.2")]);
/// Align right edges.
pub const OBJECTS_RIGHT: Icon = Icon::line("Align right edges", "M16.5 6.8L16.5 9.2Q16.5 10.2 15.5 10.2L4.5 10.2Q3.5 10.2 3.5 9.2L3.5 6.8Q3.5 5.8 4.5 5.8L15.5 5.8Q16.5 5.8 16.5 6.8ZM16.5 14.8L16.5 17.2Q16.5 18.2 15.5 18.2L10 18.2Q9 18.2 9 17.2L9 14.8Q9 13.8 10 13.8L15.5 13.8Q16.5 13.8 16.5 14.8ZM20.3 3.3L20.3 20.7");
/// Align right edges, filled.
pub const OBJECTS_RIGHT_SOLID: Icon = Icon::layers("Align right edges, filled", &[Layer::solid("M16.5 6.8L16.5 9.2Q16.5 10.2 15.5 10.2L4.5 10.2Q3.5 10.2 3.5 9.2L3.5 6.8Q3.5 5.8 4.5 5.8L15.5 5.8Q16.5 5.8 16.5 6.8ZM16.5 14.8L16.5 17.2Q16.5 18.2 15.5 18.2L10 18.2Q9 18.2 9 17.2L9 14.8Q9 13.8 10 13.8L15.5 13.8Q16.5 13.8 16.5 14.8Z"), Layer::line("M16.5 6.8L16.5 9.2Q16.5 10.2 15.5 10.2L4.5 10.2Q3.5 10.2 3.5 9.2L3.5 6.8Q3.5 5.8 4.5 5.8L15.5 5.8Q16.5 5.8 16.5 6.8ZM16.5 14.8L16.5 17.2Q16.5 18.2 15.5 18.2L10 18.2Q9 18.2 9 17.2L9 14.8Q9 13.8 10 13.8L15.5 13.8Q16.5 13.8 16.5 14.8Z"), Layer::line("M20.3 3.3L20.3 20.7")]);
/// Align tops.
pub const OBJECTS_TOP: Icon = Icon::line("Align tops", "M6.8 7.5H9.2Q10.2 7.5 10.2 8.5V19.5Q10.2 20.5 9.2 20.5H6.8Q5.8 20.5 5.8 19.5V8.5Q5.8 7.5 6.8 7.5ZM14.8 7.5H17.2Q18.2 7.5 18.2 8.5V14Q18.2 15 17.2 15H14.8Q13.8 15 13.8 14V8.5Q13.8 7.5 14.8 7.5ZM3.3 3.7H20.7");
/// Align tops, filled.
pub const OBJECTS_TOP_SOLID: Icon = Icon::layers("Align tops, filled", &[Layer::solid("M6.8 7.5H9.2Q10.2 7.5 10.2 8.5V19.5Q10.2 20.5 9.2 20.5H6.8Q5.8 20.5 5.8 19.5V8.5Q5.8 7.5 6.8 7.5ZM14.8 7.5H17.2Q18.2 7.5 18.2 8.5V14Q18.2 15 17.2 15H14.8Q13.8 15 13.8 14V8.5Q13.8 7.5 14.8 7.5Z"), Layer::line("M6.8 7.5H9.2Q10.2 7.5 10.2 8.5V19.5Q10.2 20.5 9.2 20.5H6.8Q5.8 20.5 5.8 19.5V8.5Q5.8 7.5 6.8 7.5ZM14.8 7.5H17.2Q18.2 7.5 18.2 8.5V14Q18.2 15 17.2 15H14.8Q13.8 15 13.8 14V8.5Q13.8 7.5 14.8 7.5Z"), Layer::line("M3.3 3.7H20.7")]);
/// Octagon.
pub const OCTAGON: Icon = Icon::line("Octagon", "M9.6 3L14.4 3Q15.8 3 16.79 3.99L20.01 7.21Q21 8.2 21 9.6L21 14.4Q21 15.8 20.01 16.79L16.79 20.01Q15.8 21 14.4 21L9.6 21Q8.2 21 7.21 20.01L3.99 16.79Q3 15.8 3 14.4L3 9.6Q3 8.2 3.99 7.21L7.21 3.99Q8.2 3 9.6 3Z");
/// Octagon, filled.
pub const OCTAGON_SOLID: Icon = Icon::layers("Octagon, filled", &[Layer::solid("M9.6 3L14.4 3Q15.8 3 16.79 3.99L20.01 7.21Q21 8.2 21 9.6L21 14.4Q21 15.8 20.01 16.79L16.79 20.01Q15.8 21 14.4 21L9.6 21Q8.2 21 7.21 20.01L3.99 16.79Q3 15.8 3 14.4L3 9.6Q3 8.2 3.99 7.21L7.21 3.99Q8.2 3 9.6 3Z"), Layer::line("M9.6 3L14.4 3Q15.8 3 16.79 3.99L20.01 7.21Q21 8.2 21 9.6L21 14.4Q21 15.8 20.01 16.79L16.79 20.01Q15.8 21 14.4 21L9.6 21Q8.2 21 7.21 20.01L3.99 16.79Q3 15.8 3 14.4L3 9.6Q3 8.2 3.99 7.21L7.21 3.99Q8.2 3 9.6 3Z")]);
/// Omega.
pub const OMEGA: Icon = Icon::line("Omega", "M4.7 19.7H9.3V17.5A7.2 7.2 0 1 1 14.7 17.5V19.7H19.3");
/// Open outside.
pub const OPEN_OUTSIDE: Icon = Icon::line("Open outside", "M13.5 4H20V10.5M20 4L11 13M9.5 5.5H6Q4 5.5 4 7.5V18Q4 20 6 20H16.5Q18.5 20 18.5 18V14.5");
/// Organization.
pub const ORG_CHART: Icon = Icon::line("Organization", "M10.1 3.3H13.9Q15.2 3.3 15.2 4.6V7.2Q15.2 8.5 13.9 8.5H10.1Q8.8 8.5 8.8 7.2V4.6Q8.8 3.3 10.1 3.3ZM4.1 15.5H7.9Q9.2 15.5 9.2 16.8V19.4Q9.2 20.7 7.9 20.7H4.1Q2.8 20.7 2.8 19.4V16.8Q2.8 15.5 4.1 15.5ZM16.1 15.5H19.9Q21.2 15.5 21.2 16.8V19.4Q21.2 20.7 19.9 20.7H16.1Q14.8 20.7 14.8 19.4V16.8Q14.8 15.5 16.1 15.5ZM12 8.5V12M6 15.5V12H18V15.5");
/// Organization, filled.
pub const ORG_CHART_SOLID: Icon = Icon::layers("Organization, filled", &[Layer::solid("M10.1 3.3H13.9Q15.2 3.3 15.2 4.6V7.2Q15.2 8.5 13.9 8.5H10.1Q8.8 8.5 8.8 7.2V4.6Q8.8 3.3 10.1 3.3ZM4.1 15.5H7.9Q9.2 15.5 9.2 16.8V19.4Q9.2 20.7 7.9 20.7H4.1Q2.8 20.7 2.8 19.4V16.8Q2.8 15.5 4.1 15.5ZM16.1 15.5H19.9Q21.2 15.5 21.2 16.8V19.4Q21.2 20.7 19.9 20.7H16.1Q14.8 20.7 14.8 19.4V16.8Q14.8 15.5 16.1 15.5Z"), Layer::line("M10.1 3.3H13.9Q15.2 3.3 15.2 4.6V7.2Q15.2 8.5 13.9 8.5H10.1Q8.8 8.5 8.8 7.2V4.6Q8.8 3.3 10.1 3.3ZM4.1 15.5H7.9Q9.2 15.5 9.2 16.8V19.4Q9.2 20.7 7.9 20.7H4.1Q2.8 20.7 2.8 19.4V16.8Q2.8 15.5 4.1 15.5ZM16.1 15.5H19.9Q21.2 15.5 21.2 16.8V19.4Q21.2 20.7 19.9 20.7H16.1Q14.8 20.7 14.8 19.4V16.8Q14.8 15.5 16.1 15.5Z"), Layer::line("M12 8.5V12M6 15.5V12H18V15.5")]);
/// Owl.
pub const OWL: Icon = Icon::line("Owl", "M5 4.2Q8 5.6 12 5.6T19 4.2C19.6 6 19.5 8 19.5 10V13.5C19.5 17.6 16.3 20.8 12 20.8C7.7 20.8 4.5 17.6 4.5 13.5V10C4.5 8 4.4 6 5 4.2ZM7.2 10.6A1.5 1.5 0 1 0 10.2 10.6A1.5 1.5 0 1 0 7.2 10.6ZM13.8 10.6A1.5 1.5 0 1 0 16.8 10.6A1.5 1.5 0 1 0 13.8 10.6ZM11.2 14.3L12 15.3L12.8 14.3");
/// Owl, filled.
pub const OWL_SOLID: Icon = Icon::layers("Owl, filled", &[Layer::solid("M5 4.2Q8 5.6 12 5.6T19 4.2C19.6 6 19.5 8 19.5 10V13.5C19.5 17.6 16.3 20.8 12 20.8C7.7 20.8 4.5 17.6 4.5 13.5V10C4.5 8 4.4 6 5 4.2Z"), Layer::line("M5 4.2Q8 5.6 12 5.6T19 4.2C19.6 6 19.5 8 19.5 10V13.5C19.5 17.6 16.3 20.8 12 20.8C7.7 20.8 4.5 17.6 4.5 13.5V10C4.5 8 4.4 6 5 4.2Z"), Layer::line("M7.2 10.6A1.5 1.5 0 1 0 10.2 10.6A1.5 1.5 0 1 0 7.2 10.6ZM13.8 10.6A1.5 1.5 0 1 0 16.8 10.6A1.5 1.5 0 1 0 13.8 10.6ZM11.2 14.3L12 15.3L12.8 14.3").width(1.8).cut()]);
/// Package.
pub const PACKAGE: Icon = Icon::line("Package", "M13.24 3.45L18.76 6.35Q20 7 20 8.4L20 15.6Q20 17 18.76 17.65L13.24 20.55Q12 21.2 10.76 20.55L5.24 17.65Q4 17 4 15.6L4 8.4Q4 7 5.24 6.35L10.76 3.45Q12 2.8 13.24 3.45ZM4.5 7.4L12 11.3L19.5 7.4M12 11.3V20.5M8 5L16 9.2V12.5");
/// Package, problem.
pub const PACKAGE_ALERT: Icon = Icon::layers("Package, problem", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Package, fast.
pub const PACKAGE_BOLT: Icon = Icon::layers("Package, fast", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Package, done.
pub const PACKAGE_CHECK: Icon = Icon::layers("Package, done", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Package, later.
pub const PACKAGE_CLOCK: Icon = Icon::layers("Package, later", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Package, discard.
pub const PACKAGE_CLOSE: Icon = Icon::layers("Package, discard", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Package, download.
pub const PACKAGE_DOWNLOAD: Icon = Icon::layers("Package, download", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Package, edit.
pub const PACKAGE_EDIT: Icon = Icon::layers("Package, edit", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Package, settings.
pub const PACKAGE_GEAR: Icon = Icon::layers("Package, settings", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Package, favorite.
pub const PACKAGE_HEART: Icon = Icon::layers("Package, favorite", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Package, help.
pub const PACKAGE_HELP: Icon = Icon::layers("Package, help", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Package, link.
pub const PACKAGE_LINK: Icon = Icon::layers("Package, link", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Package, locked.
pub const PACKAGE_LOCK: Icon = Icon::layers("Package, locked", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Package, remove.
pub const PACKAGE_MINUS: Icon = Icon::layers("Package, remove", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Package, add.
pub const PACKAGE_PLUS: Icon = Icon::layers("Package, add", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Package, refresh.
pub const PACKAGE_REFRESH: Icon = Icon::layers("Package, refresh", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Package, search.
pub const PACKAGE_SEARCH: Icon = Icon::layers("Package, search", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Package, share.
pub const PACKAGE_SHARE: Icon = Icon::layers("Package, share", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Package, filled.
pub const PACKAGE_SOLID: Icon = Icon::layers("Package, filled", &[Layer::solid("M13.24 3.45L18.76 6.35Q20 7 20 8.4L20 15.6Q20 17 18.76 17.65L13.24 20.55Q12 21.2 10.76 20.55L5.24 17.65Q4 17 4 15.6L4 8.4Q4 7 5.24 6.35L10.76 3.45Q12 2.8 13.24 3.45Z"), Layer::line("M13.24 3.45L18.76 6.35Q20 7 20 8.4L20 15.6Q20 17 18.76 17.65L13.24 20.55Q12 21.2 10.76 20.55L5.24 17.65Q4 17 4 15.6L4 8.4Q4 7 5.24 6.35L10.76 3.45Q12 2.8 13.24 3.45Z"), Layer::line("M4.5 7.4L12 11.3L19.5 7.4M12 11.3V20.5M8 5L16 9.2V12.5").width(1.8).cut()]);
/// Package, smart.
pub const PACKAGE_SPARKLE: Icon = Icon::layers("Package, smart", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Package, with a star.
pub const PACKAGE_STAR: Icon = Icon::layers("Package, with a star", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Package, upload.
pub const PACKAGE_UPLOAD: Icon = Icon::layers("Package, upload", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Package, person.
pub const PACKAGE_USER: Icon = Icon::layers("Package, person", &[Layer::line("M10.4 2.82L14.76 5.23Q15.94 5.87 15.94 7.22L15.94 12.59Q15.94 13.94 14.76 14.58L10.4 16.99Q9.22 17.63 8.04 16.99L3.68 14.58Q2.5 13.94 2.5 12.59L2.5 7.22Q2.5 5.87 3.68 5.23L8.04 2.82Q9.22 2.18 10.4 2.82ZM2.92 6.21L9.22 9.74L15.52 6.21M9.22 9.74L9.22 17.13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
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
/// Palm tree.
pub const PALM_TREE: Icon = Icon::line("Palm tree", "M12.5 9.5Q13.7 15 11.5 20.5M12.5 9.5Q8 6.2 4 9.8M12.5 9.5Q10.5 4.3 6 4.3M12.5 9.5Q14 4.3 18.5 4.6M12.5 9.5Q17 6.5 20.3 11M6.5 20.5H17");
/// Pan.
pub const PAN: Icon = Icon::line("Pan", "M3 13.8A6 6 0 1 0 15 13.8A6 6 0 1 0 3 13.8ZM6 13.8A3 3 0 0 1 9 10.8M14 10.5L21 5.8");
/// Pan, filled.
pub const PAN_SOLID: Icon = Icon::layers("Pan, filled", &[Layer::solid("M3 13.8A6 6 0 1 0 15 13.8A6 6 0 1 0 3 13.8Z"), Layer::line("M3 13.8A6 6 0 1 0 15 13.8A6 6 0 1 0 3 13.8Z"), Layer::line("M6 13.8A3 3 0 0 1 9 10.8").width(1.8).cut(), Layer::line("M14 10.5L21 5.8")]);
/// Bottom panel.
pub const PANEL_BOTTOM: Icon = Icon::line("Bottom panel", "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 14.5H21");
/// Bottom panel, filled.
pub const PANEL_BOTTOM_SOLID: Icon = Icon::layers("Bottom panel, filled", &[Layer::solid("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M3 14.5H21").width(1.8).cut()]);
/// Pants.
pub const PANTS: Icon = Icon::line("Pants", "M6.5 3.5H17.5L19.2 20.5H14.2L12 10.8L9.8 20.5H4.8ZM6.1 7.3H17.9");
/// Pants, filled.
pub const PANTS_SOLID: Icon = Icon::layers("Pants, filled", &[Layer::solid("M6.5 3.5H17.5L19.2 20.5H14.2L12 10.8L9.8 20.5H4.8Z"), Layer::line("M6.5 3.5H17.5L19.2 20.5H14.2L12 10.8L9.8 20.5H4.8Z"), Layer::line("M6.1 7.3H17.9").width(1.8).cut()]);
/// Paragraph.
pub const PARAGRAPH: Icon = Icon::line("Paragraph", "M10.5 4.5H19M14 4.5V19.5M17.5 4.5V19.5M14 12.5H10.5A4 4 0 0 1 10.5 4.5");
/// Parallelogram.
pub const PARALLELOGRAM: Icon = Icon::line("Parallelogram", "M7.37 7.08Q8 5.5 9.7 5.5L19.5 5.5Q21.2 5.5 20.57 7.08L16.63 16.92Q16 18.5 14.3 18.5L4.5 18.5Q2.8 18.5 3.43 16.92Z");
/// Parallelogram, filled.
pub const PARALLELOGRAM_SOLID: Icon = Icon::layers("Parallelogram, filled", &[Layer::solid("M7.37 7.08Q8 5.5 9.7 5.5L19.5 5.5Q21.2 5.5 20.57 7.08L16.63 16.92Q16 18.5 14.3 18.5L4.5 18.5Q2.8 18.5 3.43 16.92Z"), Layer::line("M7.37 7.08Q8 5.5 9.7 5.5L19.5 5.5Q21.2 5.5 20.57 7.08L16.63 16.92Q16 18.5 14.3 18.5L4.5 18.5Q2.8 18.5 3.43 16.92Z")]);
/// Parking.
pub const PARKING: Icon = Icon::line("Parking", "M8.3 20V4.3H12.8A4.9 4.9 0 0 1 12.8 14.1H8.3");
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
/// Peace.
pub const PEACE: Icon = Icon::line("Peace", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 3V21M12 12L5.7 18.3M12 12L18.3 18.3");
/// Peace, filled.
pub const PEACE_SOLID: Icon = Icon::layers("Peace, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 3V21M12 12L5.7 18.3M12 12L18.3 18.3").width(1.8).cut()]);
/// Pear.
pub const PEAR: Icon = Icon::line("Pear", "M12 6.2C9.6 6.2 9.6 8.6 8.6 10.6C7.5 12.5 5.5 13.5 5.5 16.2C5.5 19 7.7 20.8 10 20.8Q11.2 20.8 12 20.4Q12.8 20.8 14 20.8C16.3 20.8 18.5 19 18.5 16.2C18.5 13.5 16.5 12.5 15.4 10.6C14.4 8.6 14.4 6.2 12 6.2ZM12 6.2Q12 4 14 3");
/// Pear, filled.
pub const PEAR_SOLID: Icon = Icon::layers("Pear, filled", &[Layer::solid("M12 6.2C9.6 6.2 9.6 8.6 8.6 10.6C7.5 12.5 5.5 13.5 5.5 16.2C5.5 19 7.7 20.8 10 20.8Q11.2 20.8 12 20.4Q12.8 20.8 14 20.8C16.3 20.8 18.5 19 18.5 16.2C18.5 13.5 16.5 12.5 15.4 10.6C14.4 8.6 14.4 6.2 12 6.2Z"), Layer::line("M12 6.2C9.6 6.2 9.6 8.6 8.6 10.6C7.5 12.5 5.5 13.5 5.5 16.2C5.5 19 7.7 20.8 10 20.8Q11.2 20.8 12 20.4Q12.8 20.8 14 20.8C16.3 20.8 18.5 19 18.5 16.2C18.5 13.5 16.5 12.5 15.4 10.6C14.4 8.6 14.4 6.2 12 6.2Z"), Layer::line("M12 6.2Q12 4 14 3")]);
/// Pen.
pub const PEN: Icon = Icon::line("Pen", "M12.6 3.62L17.4 11.08Q18 12 17.52 12.99L15.78 16.51Q15.3 17.5 14.2 17.5L9.8 17.5Q8.7 17.5 8.22 16.51L6.48 12.99Q6 12 6.6 11.08L11.4 3.62Q12 2.7 12.6 3.62ZM12 4V10.5M11 12A1 1 0 1 0 13 12A1 1 0 1 0 11 12ZM8.5 20.8H15.5");
/// Pen, filled.
pub const PEN_SOLID: Icon = Icon::layers("Pen, filled", &[Layer::solid("M12.6 3.62L17.4 11.08Q18 12 17.52 12.99L15.78 16.51Q15.3 17.5 14.2 17.5L9.8 17.5Q8.7 17.5 8.22 16.51L6.48 12.99Q6 12 6.6 11.08L11.4 3.62Q12 2.7 12.6 3.62Z"), Layer::line("M12.6 3.62L17.4 11.08Q18 12 17.52 12.99L15.78 16.51Q15.3 17.5 14.2 17.5L9.8 17.5Q8.7 17.5 8.22 16.51L6.48 12.99Q6 12 6.6 11.08L11.4 3.62Q12 2.7 12.6 3.62Z"), Layer::line("M12 4V10.5M11 12A1 1 0 1 0 13 12A1 1 0 1 0 11 12Z").width(1.8).cut(), Layer::line("M8.5 20.8H15.5")]);
/// Edit.
pub const PENCIL: Icon = Icon::line("Edit", "M4.26 18.83L4.74 16.67Q5 15.5 5.85 14.65L16.3 4.2Q17.3 3.2 18.4 4.3L19.7 5.6Q20.8 6.7 19.8 7.7L9.35 18.15Q8.5 19 7.33 19.26L5.17 19.74C4.34 19.92 4.08 19.66 4.26 18.83ZM14 6.5L17.5 10");
/// Edit, filled.
pub const PENCIL_SOLID: Icon = Icon::layers("Edit, filled", &[Layer::solid("M4.26 18.83L4.74 16.67Q5 15.5 5.85 14.65L16.3 4.2Q17.3 3.2 18.4 4.3L19.7 5.6Q20.8 6.7 19.8 7.7L9.35 18.15Q8.5 19 7.33 19.26L5.17 19.74C4.34 19.92 4.08 19.66 4.26 18.83Z"), Layer::line("M4.26 18.83L4.74 16.67Q5 15.5 5.85 14.65L16.3 4.2Q17.3 3.2 18.4 4.3L19.7 5.6Q20.8 6.7 19.8 7.7L9.35 18.15Q8.5 19 7.33 19.26L5.17 19.74C4.34 19.92 4.08 19.66 4.26 18.83Z"), Layer::line("M14 6.5L17.5 10").width(1.8).cut()]);
/// Penguin.
pub const PENGUIN: Icon = Icon::line("Penguin", "M12 3C8.6 3 7 5.4 7 8.6C7 11 5.2 12.5 5.2 15.5C5.2 18.9 8 20.7 12 20.7C16 20.7 18.8 18.9 18.8 15.5C18.8 12.5 17 11 17 8.6C17 5.4 15.4 3 12 3ZM10 7.6H10.1M13.9 7.6H14M11.4 10.4H12.6M8.9 13.7V16.3M15.1 13.7V16.3");
/// Penguin, filled.
pub const PENGUIN_SOLID: Icon = Icon::layers("Penguin, filled", &[Layer::solid("M12 3C8.6 3 7 5.4 7 8.6C7 11 5.2 12.5 5.2 15.5C5.2 18.9 8 20.7 12 20.7C16 20.7 18.8 18.9 18.8 15.5C18.8 12.5 17 11 17 8.6C17 5.4 15.4 3 12 3Z"), Layer::line("M12 3C8.6 3 7 5.4 7 8.6C7 11 5.2 12.5 5.2 15.5C5.2 18.9 8 20.7 12 20.7C16 20.7 18.8 18.9 18.8 15.5C18.8 12.5 17 11 17 8.6C17 5.4 15.4 3 12 3Z"), Layer::line("M10 7.6H10.1M13.9 7.6H14M11.4 10.4H12.6M8.9 13.7V16.3M15.1 13.7V16.3").width(1.8).cut()]);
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
pub const PHONE_OFF: Icon = Icon::layers("Phone, off", &[Layer::line("M6.5 3.5L7.85 3.5Q9 3.5 9.43 4.57L10.35 6.89Q10.8 8 9.85 8.74L9.45 9.06Q8.5 9.8 9.05 10.86Q10.56 13.44 13.14 14.95Q14.2 15.5 14.94 14.55L15.26 14.15Q16 13.2 17.11 13.65L19.43 14.57Q20.5 15 20.5 16.15L20.5 17.5Q20.5 20.5 17.5 20.5C9.8 20.5 3.5 14.2 3.5 6.5Q3.5 3.5 6.5 3.5Z"), Layer::line("M20 4L4 20").width(4.5).cut(), Layer::line("M20 4L4 20")]);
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
pub const PHOTO_ALERT: Icon = Icon::layers("Photo, problem", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Photo, fast.
pub const PHOTO_BOLT: Icon = Icon::layers("Photo, fast", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Photo, done.
pub const PHOTO_CHECK: Icon = Icon::layers("Photo, done", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Photo, later.
pub const PHOTO_CLOCK: Icon = Icon::layers("Photo, later", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Photo, discard.
pub const PHOTO_CLOSE: Icon = Icon::layers("Photo, discard", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Photo, download.
pub const PHOTO_DOWNLOAD: Icon = Icon::layers("Photo, download", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Photo, edit.
pub const PHOTO_EDIT: Icon = Icon::layers("Photo, edit", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Photo, settings.
pub const PHOTO_GEAR: Icon = Icon::layers("Photo, settings", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Photo, favorite.
pub const PHOTO_HEART: Icon = Icon::layers("Photo, favorite", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Photo, help.
pub const PHOTO_HELP: Icon = Icon::layers("Photo, help", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Photo, link.
pub const PHOTO_LINK: Icon = Icon::layers("Photo, link", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Photo, locked.
pub const PHOTO_LOCK: Icon = Icon::layers("Photo, locked", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Photo, remove.
pub const PHOTO_MINUS: Icon = Icon::layers("Photo, remove", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Photo, off.
pub const PHOTO_OFF: Icon = Icon::layers("Photo, off", &[Layer::line("M5.5 4L18.5 4Q21 4 21 6.5L21 17.5Q21 20 18.5 20L5.5 20Q3 20 3 17.5L3 6.5Q3 4 5.5 4ZM3.5 17L8.29 12.21Q9 11.5 9.71 12.21L12.79 15.29Q13.5 16 14.21 15.29L15.29 14.21Q16 13.5 16.71 14.21L20.5 18M14.3 8.8C14.3 9.46 14.84 10 15.5 10C16.16 10 16.7 9.46 16.7 8.8C16.7 8.14 16.16 7.6 15.5 7.6C14.84 7.6 14.3 8.14 14.3 8.8Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Photo, add.
pub const PHOTO_PLUS: Icon = Icon::layers("Photo, add", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Photo, refresh.
pub const PHOTO_REFRESH: Icon = Icon::layers("Photo, refresh", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Photo, search.
pub const PHOTO_SEARCH: Icon = Icon::layers("Photo, search", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Photo, share.
pub const PHOTO_SHARE: Icon = Icon::layers("Photo, share", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Photo, filled.
pub const PHOTO_SOLID: Icon = Icon::layers("Photo, filled", &[Layer::solid("M5.5 4L18.5 4Q21 4 21 6.5L21 17.5Q21 20 18.5 20L5.5 20Q3 20 3 17.5L3 6.5Q3 4 5.5 4Z"), Layer::line("M5.5 4L18.5 4Q21 4 21 6.5L21 17.5Q21 20 18.5 20L5.5 20Q3 20 3 17.5L3 6.5Q3 4 5.5 4Z"), Layer::line("M3.5 17L8.29 12.21Q9 11.5 9.71 12.21L12.79 15.29Q13.5 16 14.21 15.29L15.29 14.21Q16 13.5 16.71 14.21L20.5 18M14.3 8.8C14.3 9.46 14.84 10 15.5 10C16.16 10 16.7 9.46 16.7 8.8C16.7 8.14 16.16 7.6 15.5 7.6C14.84 7.6 14.3 8.14 14.3 8.8Z").width(1.8).cut()]);
/// Photo, smart.
pub const PHOTO_SPARKLE: Icon = Icon::layers("Photo, smart", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Photo, with a star.
pub const PHOTO_STAR: Icon = Icon::layers("Photo, with a star", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Photo, upload.
pub const PHOTO_UPLOAD: Icon = Icon::layers("Photo, upload", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Photo, person.
pub const PHOTO_USER: Icon = Icon::layers("Photo, person", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13.84Q17.62 15.94 15.52 15.94L4.6 15.94Q2.5 15.94 2.5 13.84L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.92 13.42L6.94 9.4Q7.54 8.8 8.14 9.4L10.72 11.98Q11.32 12.58 11.92 11.98L12.82 11.08Q13.42 10.48 14.02 11.08L17.2 14.26M11.99 6.53C11.99 7.09 12.45 7.54 13 7.54C13.55 7.54 14.01 7.09 14.01 6.53C14.01 5.98 13.55 5.52 13 5.52C12.45 5.52 11.99 5.98 11.99 6.53Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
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
/// Pickaxe.
pub const PICKAXE: Icon = Icon::line("Pickaxe", "M16.31 6.87L5.89 19.28M7.57 4.37Q18.56 4.19 20.29 15.04");
/// Small picture.
pub const PICTURE_IN_PICTURE: Icon = Icon::line("Small picture", "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM13 11.3H17Q18 11.3 18 12.3V15Q18 16 17 16H13Q12 16 12 15V12.3Q12 11.3 13 11.3Z");
/// Small picture, filled.
pub const PICTURE_IN_PICTURE_SOLID: Icon = Icon::layers("Small picture, filled", &[Layer::solid("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M13 11.3H17Q18 11.3 18 12.3V15Q18 16 17 16H13Q12 16 12 15V12.3Q12 11.3 13 11.3Z").width(1.8).cut()]);
/// Pie chart.
pub const PIE_CHART: Icon = Icon::line("Pie chart", "M9.03 4.87C5.46 5.86 2.92 9.18 3.04 13.01C3.17 17.35 6.65 20.83 10.99 20.96C14.82 21.08 18.14 18.54 19.13 14.97Q19.4 13.5 17.9 13.5L12 13.5Q10.5 13.5 10.5 12L10.5 6.1Q10.5 4.6 9.03 4.87ZM15.97 3.08C18.34 3.8 20.2 5.66 20.91 8.03Q21.2 9.5 19.7 9.5L16 9.5Q14.5 9.5 14.5 8L14.5 4.3Q14.5 2.8 15.97 3.08Z");
/// Pie chart, filled.
pub const PIE_CHART_SOLID: Icon = Icon::layers("Pie chart, filled", &[Layer::solid("M9.03 4.87C5.46 5.86 2.92 9.18 3.04 13.01C3.17 17.35 6.65 20.83 10.99 20.96C14.82 21.08 18.14 18.54 19.13 14.97Q19.4 13.5 17.9 13.5L12 13.5Q10.5 13.5 10.5 12L10.5 6.1Q10.5 4.6 9.03 4.87ZM15.97 3.08C18.34 3.8 20.2 5.66 20.91 8.03Q21.2 9.5 19.7 9.5L16 9.5Q14.5 9.5 14.5 8L14.5 4.3Q14.5 2.8 15.97 3.08Z"), Layer::line("M9.03 4.87C5.46 5.86 2.92 9.18 3.04 13.01C3.17 17.35 6.65 20.83 10.99 20.96C14.82 21.08 18.14 18.54 19.13 14.97Q19.4 13.5 17.9 13.5L12 13.5Q10.5 13.5 10.5 12L10.5 6.1Q10.5 4.6 9.03 4.87ZM15.97 3.08C18.34 3.8 20.2 5.66 20.91 8.03Q21.2 9.5 19.7 9.5L16 9.5Q14.5 9.5 14.5 8L14.5 4.3Q14.5 2.8 15.97 3.08Z")]);
/// Pig.
pub const PIG: Icon = Icon::line("Pig", "M6.8 6.6L5.2 4.3Q8 3.6 9.6 5.1Q12 4.5 14.4 5.1Q16 3.6 18.8 4.3L17.2 6.6C19.3 8.2 20.5 10.4 20.5 12.7C20.5 17 16.7 20.2 12 20.2C7.3 20.2 3.5 17 3.5 12.7C3.5 10.4 4.7 8.2 6.8 6.6ZM8 10.2H8.1M15.9 10.2H16M8.7 14.9A3.3 2.2 0 1 0 15.3 14.9A3.3 2.2 0 1 0 8.7 14.9Z");
/// Pig, filled.
pub const PIG_SOLID: Icon = Icon::layers("Pig, filled", &[Layer::solid("M6.8 6.6L5.2 4.3Q8 3.6 9.6 5.1Q12 4.5 14.4 5.1Q16 3.6 18.8 4.3L17.2 6.6C19.3 8.2 20.5 10.4 20.5 12.7C20.5 17 16.7 20.2 12 20.2C7.3 20.2 3.5 17 3.5 12.7C3.5 10.4 4.7 8.2 6.8 6.6Z"), Layer::line("M6.8 6.6L5.2 4.3Q8 3.6 9.6 5.1Q12 4.5 14.4 5.1Q16 3.6 18.8 4.3L17.2 6.6C19.3 8.2 20.5 10.4 20.5 12.7C20.5 17 16.7 20.2 12 20.2C7.3 20.2 3.5 17 3.5 12.7C3.5 10.4 4.7 8.2 6.8 6.6Z"), Layer::line("M8 10.2H8.1M15.9 10.2H16M8.7 14.9A3.3 2.2 0 1 0 15.3 14.9A3.3 2.2 0 1 0 8.7 14.9Z").width(1.8).cut()]);
/// Piggy bank.
pub const PIGGY_BANK: Icon = Icon::line("Piggy bank", "M3.7 12C3.7 8.6 6.8 6.3 11 6.3C12 6.3 13 6.4 14 6.7L17 4.6V8.3C17.9 9.1 18.5 9.9 18.8 11H20.6V15.2H18.6Q18 16.4 17 17.2V20.2H13.5V18.5H9.5V20.2H6V17.2C4.6 15.9 3.7 14.1 3.7 12ZM14.8 11.2H14.9M8.7 9.7Q10.3 9 12 9.3");
/// Piggy bank, filled.
pub const PIGGY_BANK_SOLID: Icon = Icon::layers("Piggy bank, filled", &[Layer::solid("M3.7 12C3.7 8.6 6.8 6.3 11 6.3C12 6.3 13 6.4 14 6.7L17 4.6V8.3C17.9 9.1 18.5 9.9 18.8 11H20.6V15.2H18.6Q18 16.4 17 17.2V20.2H13.5V18.5H9.5V20.2H6V17.2C4.6 15.9 3.7 14.1 3.7 12Z"), Layer::line("M3.7 12C3.7 8.6 6.8 6.3 11 6.3C12 6.3 13 6.4 14 6.7L17 4.6V8.3C17.9 9.1 18.5 9.9 18.8 11H20.6V15.2H18.6Q18 16.4 17 17.2V20.2H13.5V18.5H9.5V20.2H6V17.2C4.6 15.9 3.7 14.1 3.7 12Z"), Layer::line("M14.8 11.2H14.9M8.7 9.7Q10.3 9 12 9.3").width(1.8).cut()]);
/// Medicine.
pub const PILL: Icon = Icon::line("Medicine", "M4.6 13L13 4.6A4.5 4.5 0 0 1 19.4 11L11 19.4A4.5 4.5 0 0 1 4.6 13ZM8.8 8.8L15.2 15.2");
/// Medicine, filled.
pub const PILL_SOLID: Icon = Icon::layers("Medicine, filled", &[Layer::solid("M4.6 13L13 4.6A4.5 4.5 0 0 1 19.4 11L11 19.4A4.5 4.5 0 0 1 4.6 13Z"), Layer::line("M4.6 13L13 4.6A4.5 4.5 0 0 1 19.4 11L11 19.4A4.5 4.5 0 0 1 4.6 13Z"), Layer::line("M8.8 8.8L15.2 15.2").width(1.8).cut()]);
/// Keep on top.
pub const PIN: Icon = Icon::line("Keep on top", "M14 3.5L20.5 10M15.5 5L11.64 8.86Q11 9.5 10.12 9.68L6.88 10.32C6.33 10.43 6.24 10.74 6.64 11.14L12.86 17.36C13.26 17.76 13.57 17.67 13.68 17.12L14.32 13.88Q14.5 13 15.14 12.36L19 8.5M9.5 14.5L4 20");
/// Keep on top, off.
pub const PIN_OFF: Icon = Icon::layers("Keep on top, off", &[Layer::line("M14 3.5L20.5 10M15.5 5L11.64 8.86Q11 9.5 10.12 9.68L6.88 10.32C6.33 10.43 6.24 10.74 6.64 11.14L12.86 17.36C13.26 17.76 13.57 17.67 13.68 17.12L14.32 13.88Q14.5 13 15.14 12.36L19 8.5M9.5 14.5L4 20"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Pine tree.
pub const PINE_TREE: Icon = Icon::line("Pine tree", "M11.2 3.9Q12 2.7 12.8 3.9L16.4 9H15L18.4 13.8H16.8L20.3 18.3H3.7L7.2 13.8H5.6L9 9H7.6ZM12 18.3V21.2");
/// Pine tree, filled.
pub const PINE_TREE_SOLID: Icon = Icon::layers("Pine tree, filled", &[Layer::solid("M11.2 3.9Q12 2.7 12.8 3.9L16.4 9H15L18.4 13.8H16.8L20.3 18.3H3.7L7.2 13.8H5.6L9 9H7.6Z"), Layer::line("M11.2 3.9Q12 2.7 12.8 3.9L16.4 9H15L18.4 13.8H16.8L20.3 18.3H3.7L7.2 13.8H5.6L9 9H7.6Z"), Layer::line("M12 18.3V21.2")]);
/// Pineapple.
pub const PINEAPPLE: Icon = Icon::line("Pineapple", "M6.9 14.6A5.1 6.2 0 1 0 17.1 14.6A5.1 6.2 0 1 0 6.9 14.6ZM8.6 11L14.8 18.6M15.4 11L9.2 18.6M12 8.2V3M12 7.5Q10.5 4.8 7.3 4.6M12 7.5Q13.5 4.8 16.7 4.6");
/// Pineapple, filled.
pub const PINEAPPLE_SOLID: Icon = Icon::layers("Pineapple, filled", &[Layer::solid("M6.9 14.6A5.1 6.2 0 1 0 17.1 14.6A5.1 6.2 0 1 0 6.9 14.6Z"), Layer::line("M6.9 14.6A5.1 6.2 0 1 0 17.1 14.6A5.1 6.2 0 1 0 6.9 14.6Z"), Layer::line("M8.6 11L14.8 18.6M15.4 11L9.2 18.6").width(1.8).cut(), Layer::line("M12 8.2V3M12 7.5Q10.5 4.8 7.3 4.6M12 7.5Q13.5 4.8 16.7 4.6")]);
/// Pick a color.
pub const PIPETTE: Icon = Icon::line("Pick a color", "M19.9 4.1A2.6 2.6 0 0 1 19.9 7.8L17 10.7L13.3 7L16.2 4.1A2.6 2.6 0 0 1 19.9 4.1ZM11.5 6L18 12.5M13.2 8.8L5.5 16.5L4 20L7.5 18.5L15.2 10.8");
/// Pizza.
pub const PIZZA: Icon = Icon::line("Pizza", "M11.32 20.19L3.68 7.61Q3 6.5 4.18 5.95Q12 2.55 19.82 5.95Q21 6.5 20.32 7.61L12.68 20.19C12.21 20.95 11.79 20.95 11.32 20.19ZM10 9.7H10.1M14.3 11H14.4M11.8 15H11.9");
/// Pizza, filled.
pub const PIZZA_SOLID: Icon = Icon::layers("Pizza, filled", &[Layer::solid("M11.32 20.19L3.68 7.61Q3 6.5 4.18 5.95Q12 2.55 19.82 5.95Q21 6.5 20.32 7.61L12.68 20.19C12.21 20.95 11.79 20.95 11.32 20.19Z"), Layer::line("M11.32 20.19L3.68 7.61Q3 6.5 4.18 5.95Q12 2.55 19.82 5.95Q21 6.5 20.32 7.61L12.68 20.19C12.21 20.95 11.79 20.95 11.32 20.19Z"), Layer::line("M10 9.7H10.1M14.3 11H14.4M11.8 15H11.9").width(1.8).cut()]);
/// Planet.
pub const PLANET: Icon = Icon::layers("Planet", &[Layer::line("M6.2 12A5.8 5.8 0 1 0 17.8 12A5.8 5.8 0 1 0 6.2 12Z"), Layer::line("M20.83 7.31A10 3.3 -28 0 1 3.17 16.69").width(4.8).cut(), Layer::line("M18.67 6.47A10 3.3 -28 1 1 3.69 14.44")]);
/// Planet, filled.
pub const PLANET_SOLID: Icon = Icon::layers("Planet, filled", &[Layer::solid("M6.2 12A5.8 5.8 0 1 0 17.8 12A5.8 5.8 0 1 0 6.2 12Z"), Layer::line("M6.2 12A5.8 5.8 0 1 0 17.8 12A5.8 5.8 0 1 0 6.2 12Z"), Layer::line("M20.83 7.31A10 3.3 -28 0 1 3.17 16.69").width(4.8).cut(), Layer::line("M18.67 6.47A10 3.3 -28 1 1 3.69 14.44")]);
/// Plant.
pub const PLANT: Icon = Icon::line("Plant", "M6.5 14.5H17.5L16.3 19.3Q15.9 20.7 14.5 20.7H9.5Q8.1 20.7 7.7 19.3ZM12 14.5V8M12 11Q6.8 11.4 6 5.3Q11.6 5.2 12 11M12 9Q12.4 3.6 18 3.3Q18 8.6 12 9");
/// Plant, filled.
pub const PLANT_SOLID: Icon = Icon::layers("Plant, filled", &[Layer::solid("M6.5 14.5H17.5L16.3 19.3Q15.9 20.7 14.5 20.7H9.5Q8.1 20.7 7.7 19.3Z"), Layer::line("M6.5 14.5H17.5L16.3 19.3Q15.9 20.7 14.5 20.7H9.5Q8.1 20.7 7.7 19.3Z"), Layer::line("M12 14.5V8M12 11Q6.8 11.4 6 5.3Q11.6 5.2 12 11M12 9Q12.4 3.6 18 3.3Q18 8.6 12 9")]);
/// Play.
pub const PLAY: Icon = Icon::solid("Play", "M9.77 3.88L19.43 9.72C22.01 11.28 22.01 12.72 19.43 14.28L9.77 20.12C7.32 21.6 6 20.85 6 18L6 6C6 3.15 7.32 2.4 9.77 3.88Z");
/// Play, outline.
pub const PLAY_LINE: Icon = Icon::line("Play, outline", "M9.99 4.69L18.69 9.95C21.01 11.35 21.01 12.65 18.69 14.05L9.99 19.31C7.79 20.64 6.6 19.97 6.6 17.4L6.6 6.6C6.6 4.04 7.79 3.36 9.99 4.69Z");
/// Playing card.
pub const PLAYING_CARD: Icon = Icon::line("Playing card", "M7.5 2.8H16.5Q19 2.8 19 5.3V18.7Q19 21.2 16.5 21.2H7.5Q5 21.2 5 18.7V5.3Q5 2.8 7.5 2.8ZM12 8L15 12L12 16L9 12Z");
/// Playing card, filled.
pub const PLAYING_CARD_SOLID: Icon = Icon::layers("Playing card, filled", &[Layer::solid("M7.5 2.8H16.5Q19 2.8 19 5.3V18.7Q19 21.2 16.5 21.2H7.5Q5 21.2 5 18.7V5.3Q5 2.8 7.5 2.8Z"), Layer::line("M7.5 2.8H16.5Q19 2.8 19 5.3V18.7Q19 21.2 16.5 21.2H7.5Q5 21.2 5 18.7V5.3Q5 2.8 7.5 2.8Z"), Layer::solid("M12 8L15 12L12 16L9 12Z").cut()]);
/// Playlist.
pub const PLAYLIST: Icon = Icon::line("Playlist", "M4 6H15M4 11H15M4 16H9M12 17.5A2.5 2.5 0 1 0 17 17.5A2.5 2.5 0 1 0 12 17.5ZM17 17.5V9.5L20.5 8.5");
/// Plug.
pub const PLUG: Icon = Icon::line("Plug", "M7.3 8L16.7 8Q17.5 8 17.5 8.8L17.5 11.5C17.5 14.54 15.04 17 12 17C8.96 17 6.5 14.54 6.5 11.5L6.5 8.8Q6.5 8 7.3 8ZM9.5 3V8M14.5 3V8M12 17V21");
/// Plug, off.
pub const PLUG_OFF: Icon = Icon::layers("Plug, off", &[Layer::line("M7.3 8L16.7 8Q17.5 8 17.5 8.8L17.5 11.5C17.5 14.54 15.04 17 12 17C8.96 17 6.5 14.54 6.5 11.5L6.5 8.8Q6.5 8 7.3 8ZM9.5 3V8M14.5 3V8M12 17V21"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Plug, filled.
pub const PLUG_SOLID: Icon = Icon::layers("Plug, filled", &[Layer::solid("M7.3 8L16.7 8Q17.5 8 17.5 8.8L17.5 11.5C17.5 14.54 15.04 17 12 17C8.96 17 6.5 14.54 6.5 11.5L6.5 8.8Q6.5 8 7.3 8Z"), Layer::line("M7.3 8L16.7 8Q17.5 8 17.5 8.8L17.5 11.5C17.5 14.54 15.04 17 12 17C8.96 17 6.5 14.54 6.5 11.5L6.5 8.8Q6.5 8 7.3 8Z"), Layer::line("M9.5 3V8M14.5 3V8M12 17V21")]);
/// Add.
pub const PLUS: Icon = Icon::line("Add", "M12 5V19M5 12H19");
/// Plus or minus.
pub const PLUS_MINUS: Icon = Icon::line("Plus or minus", "M12 3.7V13.7M7 8.7H17M7 19.3H17");
/// Podcast.
pub const PODCAST: Icon = Icon::line("Podcast", "M10 10A2 2 0 1 0 14 10A2 2 0 1 0 10 10ZM7.5 14.5A6 6 0 1 1 16.5 14.5M6 18.3A9 9 0 1 1 18 18.3M12 14.8V20.5");
/// Podcast, filled.
pub const PODCAST_SOLID: Icon = Icon::layers("Podcast, filled", &[Layer::solid("M10 10A2 2 0 1 0 14 10A2 2 0 1 0 10 10Z"), Layer::line("M10 10A2 2 0 1 0 14 10A2 2 0 1 0 10 10Z"), Layer::line("M7.5 14.5A6 6 0 1 1 16.5 14.5M6 18.3A9 9 0 1 1 18 18.3M12 14.8V20.5")]);
/// Pointing hand.
pub const POINTING_HAND: Icon = Icon::line("Pointing hand", "M9 13V5A1.7 1.7 0 0 1 12.4 5V10L17.5 11Q19.8 11.5 19.5 14L18.8 18Q18.3 21 15.3 21H13Q10.8 21 9.5 19.2L5.8 14.5A1.7 1.7 0 0 1 8.3 12.2Z");
/// Pointing hand, filled.
pub const POINTING_HAND_SOLID: Icon = Icon::layers("Pointing hand, filled", &[Layer::solid("M9 13V5A1.7 1.7 0 0 1 12.4 5V10L17.5 11Q19.8 11.5 19.5 14L18.8 18Q18.3 21 15.3 21H13Q10.8 21 9.5 19.2L5.8 14.5A1.7 1.7 0 0 1 8.3 12.2Z"), Layer::line("M9 13V5A1.7 1.7 0 0 1 12.4 5V10L17.5 11Q19.8 11.5 19.5 14L18.8 18Q18.3 21 15.3 21H13Q10.8 21 9.5 19.2L5.8 14.5A1.7 1.7 0 0 1 8.3 12.2Z")]);
/// Popsicle.
pub const POPSICLE: Icon = Icon::line("Popsicle", "M7 8.5A5 5 0 0 1 17 8.5V14.5Q17 16 15.5 16H8.5Q7 16 7 14.5ZM10.3 9V12.2M13.7 9V12.2M12 16V21");
/// Popsicle, filled.
pub const POPSICLE_SOLID: Icon = Icon::layers("Popsicle, filled", &[Layer::solid("M7 8.5A5 5 0 0 1 17 8.5V14.5Q17 16 15.5 16H8.5Q7 16 7 14.5Z"), Layer::line("M7 8.5A5 5 0 0 1 17 8.5V14.5Q17 16 15.5 16H8.5Q7 16 7 14.5Z"), Layer::line("M10.3 9V12.2M13.7 9V12.2").width(1.8).cut(), Layer::line("M12 16V21")]);
/// Pot.
pub const POT: Icon = Icon::line("Pot", "M5 11H19V16.8Q19 20 15.8 20H8.2Q5 20 5 16.8ZM2.8 11H21.2M6.5 7.6H17.5M12 7.6V4.5");
/// Pot, filled.
pub const POT_SOLID: Icon = Icon::layers("Pot, filled", &[Layer::solid("M5 11H19V16.8Q19 20 15.8 20H8.2Q5 20 5 16.8Z"), Layer::line("M5 11H19V16.8Q19 20 15.8 20H8.2Q5 20 5 16.8Z"), Layer::line("M2.8 11H21.2M6.5 7.6H17.5M12 7.6V4.5")]);
/// Pound.
pub const POUND: Icon = Icon::line("Pound", "M17 7.5Q16 4.3 12.8 4.3Q9 4.3 9 8.5V15Q9 18 6.5 19.5H17.5M6 12.5H14");
/// On and off.
pub const POWER: Icon = Icon::line("On and off", "M12 3V11.5M7 6.5A8 8 0 1 0 17 6.5");
/// On and off, off.
pub const POWER_OFF: Icon = Icon::layers("On and off, off", &[Layer::line("M12 3V11.5M7 6.5A8 8 0 1 0 17 6.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Presentation.
pub const PRESENTATION: Icon = Icon::line("Presentation", "M5.5 4.5H18.5Q20 4.5 20 6V14Q20 15.5 18.5 15.5H5.5Q4 15.5 4 14V6Q4 4.5 5.5 4.5ZM8.3 12V10.7M12 12V8M15.7 12V9.5M3 4.5H21M12 15.5V17.5M8.3 21L12 17.3L15.7 21");
/// Presentation, filled.
pub const PRESENTATION_SOLID: Icon = Icon::layers("Presentation, filled", &[Layer::solid("M5.5 4.5H18.5Q20 4.5 20 6V14Q20 15.5 18.5 15.5H5.5Q4 15.5 4 14V6Q4 4.5 5.5 4.5Z"), Layer::line("M5.5 4.5H18.5Q20 4.5 20 6V14Q20 15.5 18.5 15.5H5.5Q4 15.5 4 14V6Q4 4.5 5.5 4.5Z"), Layer::line("M8.3 12V10.7M12 12V8M15.7 12V9.5").width(1.8).cut(), Layer::line("M3 4.5H21M12 15.5V17.5M8.3 21L12 17.3L15.7 21")]);
/// Print.
pub const PRINT: Icon = Icon::line("Print", "M7 8.5V3.5H17V8.5M7 17.5H5Q3 17.5 3 15.5V10.5Q3 8.5 5 8.5H19Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5H17M7 14H17V20.5H7ZM17.3 11.3H17.4");
/// Print, problem.
pub const PRINT_ALERT: Icon = Icon::layers("Print, problem", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Print, fast.
pub const PRINT_BOLT: Icon = Icon::layers("Print, fast", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Print, done.
pub const PRINT_CHECK: Icon = Icon::layers("Print, done", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Print, later.
pub const PRINT_CLOCK: Icon = Icon::layers("Print, later", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Print, discard.
pub const PRINT_CLOSE: Icon = Icon::layers("Print, discard", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Print, download.
pub const PRINT_DOWNLOAD: Icon = Icon::layers("Print, download", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Print, edit.
pub const PRINT_EDIT: Icon = Icon::layers("Print, edit", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Print, settings.
pub const PRINT_GEAR: Icon = Icon::layers("Print, settings", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Print, favorite.
pub const PRINT_HEART: Icon = Icon::layers("Print, favorite", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Print, help.
pub const PRINT_HELP: Icon = Icon::layers("Print, help", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Print, link.
pub const PRINT_LINK: Icon = Icon::layers("Print, link", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Print, locked.
pub const PRINT_LOCK: Icon = Icon::layers("Print, locked", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Print, remove.
pub const PRINT_MINUS: Icon = Icon::layers("Print, remove", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Print, off.
pub const PRINT_OFF: Icon = Icon::layers("Print, off", &[Layer::line("M7 8.5V3.5H17V8.5M7 17.5H5Q3 17.5 3 15.5V10.5Q3 8.5 5 8.5H19Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5H17M7 14H17V20.5H7ZM17.3 11.3H17.4"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Print, add.
pub const PRINT_PLUS: Icon = Icon::layers("Print, add", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Print, refresh.
pub const PRINT_REFRESH: Icon = Icon::layers("Print, refresh", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Print, search.
pub const PRINT_SEARCH: Icon = Icon::layers("Print, search", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Print, share.
pub const PRINT_SHARE: Icon = Icon::layers("Print, share", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Print, filled.
pub const PRINT_SOLID: Icon = Icon::layers("Print, filled", &[Layer::solid("M7 17.5H5Q3 17.5 3 15.5V10.5Q3 8.5 5 8.5H19Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5H17"), Layer::line("M7 17.5H5Q3 17.5 3 15.5V10.5Q3 8.5 5 8.5H19Q21 8.5 21 10.5V15.5Q21 17.5 19 17.5H17"), Layer::line("M17.3 11.3H17.4").width(1.8).cut(), Layer::line("M7 14H17V20.5H7Z").width(4.6).cut(), Layer::line("M7 8.5V3.5H17V8.5M7 14H17V20.5H7Z")]);
/// Print, smart.
pub const PRINT_SPARKLE: Icon = Icon::layers("Print, smart", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Print, with a star.
pub const PRINT_STAR: Icon = Icon::layers("Print, with a star", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Print, upload.
pub const PRINT_UPLOAD: Icon = Icon::layers("Print, upload", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Print, person.
pub const PRINT_USER: Icon = Icon::layers("Print, person", &[Layer::line("M5.86 6.7L5.86 2.5L14.26 2.5L14.26 6.7M5.86 14.26L4.18 14.26Q2.5 14.26 2.5 12.58L2.5 8.38Q2.5 6.7 4.18 6.7L15.94 6.7Q17.62 6.7 17.62 8.38L17.62 12.58Q17.62 14.26 15.94 14.26L14.26 14.26M5.86 11.32L14.26 11.32L14.26 16.78L5.86 16.78ZM14.51 9.05L14.6 9.05"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Processor.
pub const PROCESSOR: Icon = Icon::line("Processor", "M8 6H16Q18 6 18 8V16Q18 18 16 18H8Q6 18 6 16V8Q6 6 8 6ZM10 10H14V14H10ZM9.5 2.8V6M14.5 2.8V6M9.5 18V21.2M14.5 18V21.2M2.8 9.5H6M2.8 14.5H6M18 9.5H21.2M18 14.5H21.2");
/// Processor, filled.
pub const PROCESSOR_SOLID: Icon = Icon::layers("Processor, filled", &[Layer::solid("M8 6H16Q18 6 18 8V16Q18 18 16 18H8Q6 18 6 16V8Q6 6 8 6Z"), Layer::line("M8 6H16Q18 6 18 8V16Q18 18 16 18H8Q6 18 6 16V8Q6 6 8 6Z"), Layer::line("M10 10H14V14H10Z").width(1.8).cut(), Layer::line("M9.5 2.8V6M14.5 2.8V6M9.5 18V21.2M14.5 18V21.2M2.8 9.5H6M2.8 14.5H6M18 9.5H21.2M18 14.5H21.2")]);
/// Projector.
pub const PROJECTOR: Icon = Icon::line("Projector", "M5.5 8.5H18.5Q21 8.5 21 11V15Q21 17.5 18.5 17.5H5.5Q3 17.5 3 15V11Q3 8.5 5.5 8.5ZM13.4 13A1.9 1.9 0 1 0 17.2 13A1.9 1.9 0 1 0 13.4 13ZM6.7 13H9M6.7 17.5V20M17.3 17.5V20M15.3 5.5V3.3M11 5.8L9.8 4M19.6 5.8L20.8 4");
/// Projector, filled.
pub const PROJECTOR_SOLID: Icon = Icon::layers("Projector, filled", &[Layer::solid("M5.5 8.5H18.5Q21 8.5 21 11V15Q21 17.5 18.5 17.5H5.5Q3 17.5 3 15V11Q3 8.5 5.5 8.5Z"), Layer::line("M5.5 8.5H18.5Q21 8.5 21 11V15Q21 17.5 18.5 17.5H5.5Q3 17.5 3 15V11Q3 8.5 5.5 8.5Z"), Layer::line("M6.7 13H9").width(1.8).cut(), Layer::solid("M13.4 13A1.9 1.9 0 1 0 17.2 13A1.9 1.9 0 1 0 13.4 13Z").cut(), Layer::line("M6.7 17.5V20M17.3 17.5V20M15.3 5.5V3.3M11 5.8L9.8 4M19.6 5.8L20.8 4")]);
/// Activity.
pub const PULSE: Icon = Icon::line("Activity", "M3 12H7L9.5 5L14 19L16.5 12H21");
/// Pyramid.
pub const PYRAMID: Icon = Icon::line("Pyramid", "M11 4.3Q12 3 13 4.3L20.8 16Q21.4 17.1 20.3 17.7L13 20.6Q12 21 11 20.6L3.7 17.7Q2.6 17.1 3.2 16ZM12 3.7V20.8");
/// Pyramid, filled.
pub const PYRAMID_SOLID: Icon = Icon::layers("Pyramid, filled", &[Layer::solid("M11 4.3Q12 3 13 4.3L20.8 16Q21.4 17.1 20.3 17.7L13 20.6Q12 21 11 20.6L3.7 17.7Q2.6 17.1 3.2 16Z"), Layer::line("M11 4.3Q12 3 13 4.3L20.8 16Q21.4 17.1 20.3 17.7L13 20.6Q12 21 11 20.6L3.7 17.7Q2.6 17.1 3.2 16Z"), Layer::line("M12 3.7V20.8").width(1.8).cut()]);
/// QR code.
pub const QR_CODE: Icon = Icon::line("QR code", "M4.5 3.5H9Q10 3.5 10 4.5V9Q10 10 9 10H4.5Q3.5 10 3.5 9V4.5Q3.5 3.5 4.5 3.5ZM15 3.5H19.5Q20.5 3.5 20.5 4.5V9Q20.5 10 19.5 10H15Q14 10 14 9V4.5Q14 3.5 15 3.5ZM4.5 14H9Q10 14 10 15V19.5Q10 20.5 9 20.5H4.5Q3.5 20.5 3.5 19.5V15Q3.5 14 4.5 14ZM14 14H14.1M20.5 14V17M14 17.5V20.5H17M20.5 20.5H20.6M17.3 17.3H17.4");
/// Quote.
pub const QUOTE: Icon = Icon::line("Quote", "M10 7Q5 8.5 5 13.5V16.5H10V11.5H5.3M20 7Q15 8.5 15 13.5V16.5H20V11.5H15.3");
/// Rabbit.
pub const RABBIT: Icon = Icon::line("Rabbit", "M8.2 10.6C6.6 7.5 6.2 3.3 8 3.1C10 2.9 10.7 6.5 10.8 9.6Q12 9.4 13.2 9.6C13.3 6.5 14 2.9 16 3.1C17.8 3.3 17.4 7.5 15.8 10.6C17.4 11.7 18.3 13.3 18.3 15.1C18.3 18.4 15.5 20.7 12 20.7C8.5 20.7 5.7 18.4 5.7 15.1C5.7 13.3 6.6 11.7 8.2 10.6ZM9.4 14.2H9.5M14.5 14.2H14.6M11.2 17.2H12.8");
/// Rabbit, filled.
pub const RABBIT_SOLID: Icon = Icon::layers("Rabbit, filled", &[Layer::solid("M8.2 10.6C6.6 7.5 6.2 3.3 8 3.1C10 2.9 10.7 6.5 10.8 9.6Q12 9.4 13.2 9.6C13.3 6.5 14 2.9 16 3.1C17.8 3.3 17.4 7.5 15.8 10.6C17.4 11.7 18.3 13.3 18.3 15.1C18.3 18.4 15.5 20.7 12 20.7C8.5 20.7 5.7 18.4 5.7 15.1C5.7 13.3 6.6 11.7 8.2 10.6Z"), Layer::line("M8.2 10.6C6.6 7.5 6.2 3.3 8 3.1C10 2.9 10.7 6.5 10.8 9.6Q12 9.4 13.2 9.6C13.3 6.5 14 2.9 16 3.1C17.8 3.3 17.4 7.5 15.8 10.6C17.4 11.7 18.3 13.3 18.3 15.1C18.3 18.4 15.5 20.7 12 20.7C8.5 20.7 5.7 18.4 5.7 15.1C5.7 13.3 6.6 11.7 8.2 10.6Z"), Layer::line("M9.4 14.2H9.5M14.5 14.2H14.6M11.2 17.2H12.8").width(1.8).cut()]);
/// Racket.
pub const RACKET: Icon = Icon::line("Racket", "M10.59 5.59A5.2 5.8 40 1 0 18.55 12.28A5.2 5.8 40 1 0 10.59 5.59ZM18.3 4.49L10.84 13.38M10.59 5.59L18.55 12.28M10.84 13.38L5.7 19.51");
/// Racket, filled.
pub const RACKET_SOLID: Icon = Icon::layers("Racket, filled", &[Layer::solid("M10.59 5.59A5.2 5.8 40 1 0 18.55 12.28A5.2 5.8 40 1 0 10.59 5.59Z"), Layer::line("M10.59 5.59A5.2 5.8 40 1 0 18.55 12.28A5.2 5.8 40 1 0 10.59 5.59Z"), Layer::line("M18.3 4.49L10.84 13.38M10.59 5.59L18.55 12.28").width(1.8).cut(), Layer::line("M10.84 13.38L5.7 19.51")]);
/// Radiation.
pub const RADIATION: Icon = Icon::line("Radiation", "M9.93 8.12L7.77 4.05A9 9 0 0 1 16.23 4.05L14.07 8.12A4.4 4.4 0 0 0 9.93 8.12ZM16.4 12.15L20.99 12.31A9 9 0 0 1 16.77 19.63L14.33 15.73A4.4 4.4 0 0 0 16.4 12.15ZM9.67 15.73L7.23 19.63A9 9 0 0 1 3.01 12.31L7.6 12.15A4.4 4.4 0 0 0 9.67 15.73ZM11.2 12A0.8 0.8 0 1 0 12.8 12A0.8 0.8 0 1 0 11.2 12Z");
/// Radiation, filled.
pub const RADIATION_SOLID: Icon = Icon::layers("Radiation, filled", &[Layer::solid("M9.93 8.12L7.77 4.05A9 9 0 0 1 16.23 4.05L14.07 8.12A4.4 4.4 0 0 0 9.93 8.12ZM16.4 12.15L20.99 12.31A9 9 0 0 1 16.77 19.63L14.33 15.73A4.4 4.4 0 0 0 16.4 12.15ZM9.67 15.73L7.23 19.63A9 9 0 0 1 3.01 12.31L7.6 12.15A4.4 4.4 0 0 0 9.67 15.73Z"), Layer::line("M9.93 8.12L7.77 4.05A9 9 0 0 1 16.23 4.05L14.07 8.12A4.4 4.4 0 0 0 9.93 8.12ZM16.4 12.15L20.99 12.31A9 9 0 0 1 16.77 19.63L14.33 15.73A4.4 4.4 0 0 0 16.4 12.15ZM9.67 15.73L7.23 19.63A9 9 0 0 1 3.01 12.31L7.6 12.15A4.4 4.4 0 0 0 9.67 15.73Z"), Layer::line("M11.2 12A0.8 0.8 0 1 0 12.8 12A0.8 0.8 0 1 0 11.2 12Z")]);
/// Radio.
pub const RADIO: Icon = Icon::line("Radio", "M5 8.5H19Q21 8.5 21 10.5V18Q21 20 19 20H5Q3 20 3 18V10.5Q3 8.5 5 8.5ZM6 8.5L17 3.5M5.7 14.2A2.3 2.3 0 1 0 10.3 14.2A2.3 2.3 0 1 0 5.7 14.2ZM14 12.5H17.5M14 16H17.5");
/// Radio, off.
pub const RADIO_OFF: Icon = Icon::layers("Radio, off", &[Layer::line("M5 8.5H19Q21 8.5 21 10.5V18Q21 20 19 20H5Q3 20 3 18V10.5Q3 8.5 5 8.5ZM6 8.5L17 3.5M5.7 14.2A2.3 2.3 0 1 0 10.3 14.2A2.3 2.3 0 1 0 5.7 14.2ZM14 12.5H17.5M14 16H17.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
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
/// Recycle.
pub const RECYCLE: Icon = Icon::line("Recycle", "M7.2 10.4L10.7 4.4Q12 2.5 13.3 4.4L15.3 7.9M16.4 4.2L15.5 8.2L11.6 7.1M16.48 9.84L19.92 15.87Q20.92 17.95 18.62 18.13L14.59 18.11M17.25 20.91L14.23 18.13L17.14 15.3M12.32 18.16L5.38 18.13Q3.08 17.95 4.08 15.87L6.11 12.39M2.35 13.29L6.27 12.07L7.26 16");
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
pub const RESTAURANT_OFF: Icon = Icon::layers("Restaurant, off", &[Layer::line("M7 3V21M4 3V7.5Q4 10.5 7 10.5T10 7.5V3M17 21V3.2Q13.5 5 13.5 10.5Q13.5 13 17 13"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Rice.
pub const RICE: Icon = Icon::line("Rice", "M3.5 12H20.5C20.5 16.5 17.5 20 13.5 20H10.5C6.5 20 3.5 16.5 3.5 12ZM6 12C6 8 8.6 5.3 12 5.3C15.4 5.3 18 8 18 12M9.2 9.3H9.3M12 7.9H12.1M14.7 9.3H14.8");
/// Rice ball.
pub const RICE_BALL: Icon = Icon::line("Rice ball", "M9 6.8Q12 1.6 15 6.8L20.1 15.67Q22.6 20 17.6 20L6.4 20Q1.4 20 3.9 15.67ZM9 20V15.8Q9 14.5 10.3 14.5H13.7Q15 14.5 15 15.8V20");
/// Rice ball, filled.
pub const RICE_BALL_SOLID: Icon = Icon::layers("Rice ball, filled", &[Layer::solid("M9 6.8Q12 1.6 15 6.8L20.1 15.67Q22.6 20 17.6 20L6.4 20Q1.4 20 3.9 15.67Z"), Layer::line("M9 6.8Q12 1.6 15 6.8L20.1 15.67Q22.6 20 17.6 20L6.4 20Q1.4 20 3.9 15.67Z"), Layer::line("M9 20V15.8Q9 14.5 10.3 14.5H13.7Q15 14.5 15 15.8V20").width(1.8).cut()]);
/// Rice, filled.
pub const RICE_SOLID: Icon = Icon::layers("Rice, filled", &[Layer::solid("M3.5 12H20.5C20.5 16.5 17.5 20 13.5 20H10.5C6.5 20 3.5 16.5 3.5 12Z"), Layer::line("M3.5 12H20.5C20.5 16.5 17.5 20 13.5 20H10.5C6.5 20 3.5 16.5 3.5 12Z"), Layer::line("M6 12C6 8 8.6 5.3 12 5.3C15.4 5.3 18 8 18 12M9.2 9.3H9.3M12 7.9H12.1M14.7 9.3H14.8")]);
/// Ring.
pub const RING: Icon = Icon::line("Ring", "M9.2 3.2H14.8L16.7 5.6L12 9L7.3 5.6ZM6.1 15A5.9 5.9 0 1 0 17.9 15A5.9 5.9 0 1 0 6.1 15Z");
/// Ring, filled.
pub const RING_SOLID: Icon = Icon::layers("Ring, filled", &[Layer::solid("M9.2 3.2H14.8L16.7 5.6L12 9L7.3 5.6Z"), Layer::line("M9.2 3.2H14.8L16.7 5.6L12 9L7.3 5.6Z"), Layer::line("M6.1 15A5.9 5.9 0 1 0 17.9 15A5.9 5.9 0 1 0 6.1 15Z")]);
/// Road.
pub const ROAD: Icon = Icon::line("Road", "M6.8 4L3.3 20M17.2 4L20.7 20M12 4.5V7M12 11V13.5M12 17.5V20");
/// Robot.
pub const ROBOT: Icon = Icon::line("Robot", "M7 8H17Q19.5 8 19.5 10.5V17Q19.5 19.5 17 19.5H7Q4.5 19.5 4.5 17V10.5Q4.5 8 7 8ZM12 8V4M2.3 12V15.5M21.7 12V15.5M9 12.3H9.1M15 12.3H15.1M9.5 16H14.5");
/// Robot, off.
pub const ROBOT_OFF: Icon = Icon::layers("Robot, off", &[Layer::line("M7 8H17Q19.5 8 19.5 10.5V17Q19.5 19.5 17 19.5H7Q4.5 19.5 4.5 17V10.5Q4.5 8 7 8ZM12 8V4M2.3 12V15.5M21.7 12V15.5M9 12.3H9.1M15 12.3H15.1M9.5 16H14.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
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
pub const ROUTER_OFF: Icon = Icon::layers("Router, off", &[Layer::line("M5 13H19Q21 13 21 15V18Q21 20 19 20H5Q3 20 3 18V15Q3 13 5 13ZM7 16.5H7.1M10.5 16.5H10.6M17 13V9.5M13.8 7.3A4.5 4.5 0 0 1 20.2 7.3"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Router, filled.
pub const ROUTER_SOLID: Icon = Icon::layers("Router, filled", &[Layer::solid("M5 13H19Q21 13 21 15V18Q21 20 19 20H5Q3 20 3 18V15Q3 13 5 13Z"), Layer::line("M5 13H19Q21 13 21 15V18Q21 20 19 20H5Q3 20 3 18V15Q3 13 5 13Z"), Layer::line("M7 16.5H7.1M10.5 16.5H10.6").width(1.8).cut(), Layer::line("M17 13V9.5M13.8 7.3A4.5 4.5 0 0 1 20.2 7.3")]);
/// Rows.
pub const ROWS: Icon = Icon::line("Rows", "M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4ZM3 12H21");
/// Rows, filled.
pub const ROWS_SOLID: Icon = Icon::layers("Rows, filled", &[Layer::solid("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M5.5 4H18.5Q21 4 21 6.5V17.5Q21 20 18.5 20H5.5Q3 20 3 17.5V6.5Q3 4 5.5 4Z"), Layer::line("M3 12H21").width(1.8).cut()]);
/// Feed.
pub const RSS: Icon = Icon::line("Feed", "M5 11A8 8 0 0 1 13 19M5 5A14 14 0 0 1 19 19M5.8 18.2H5.9");
/// Ruble.
pub const RUBLE: Icon = Icon::line("Ruble", "M9 20.5V3.8H13.5A4.7 4.7 0 0 1 13.5 13.2H6M6 17H13.5");
/// Ruler.
pub const RULER: Icon = Icon::line("Ruler", "M3.79 14.01L14.01 3.79Q15 2.8 15.99 3.79L20.21 8.01Q21.2 9 20.21 9.99L9.99 20.21Q9 21.2 8.01 20.21L3.79 15.99Q2.8 15 3.79 14.01ZM7.2 10.8L9.5 13.1M10.6 7.4L13.6 10.4M14 4L16.3 6.3");
/// Ruler, filled.
pub const RULER_SOLID: Icon = Icon::layers("Ruler, filled", &[Layer::solid("M3.79 14.01L14.01 3.79Q15 2.8 15.99 3.79L20.21 8.01Q21.2 9 20.21 9.99L9.99 20.21Q9 21.2 8.01 20.21L3.79 15.99Q2.8 15 3.79 14.01Z"), Layer::line("M3.79 14.01L14.01 3.79Q15 2.8 15.99 3.79L20.21 8.01Q21.2 9 20.21 9.99L9.99 20.21Q9 21.2 8.01 20.21L3.79 15.99Q2.8 15 3.79 14.01Z"), Layer::line("M7.2 10.8L9.5 13.1M10.6 7.4L13.6 10.4M14 4L16.3 6.3").width(1.8).cut()]);
/// Run.
pub const RUN: Icon = Icon::line("Run", "M13.5 4.9A1.8 1.8 0 1 0 17.1 4.9A1.8 1.8 0 1 0 13.5 4.9ZM5 11L8 7.8L12.8 8.5L10.3 13.8L14.3 16.2L13.7 21M10.3 13.8L8.7 17.5H4.3M12.8 8.5L15.3 11.7H19");
/// Rupee.
pub const RUPEE: Icon = Icon::line("Rupee", "M6.5 4H17.5M6.5 8.5H17.5M6.5 4H10.5A4.5 4.5 0 0 1 10.5 13H6.5L14.7 20.3");
/// Sad.
pub const SAD: Icon = Icon::line("Sad", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8 16.2Q12 12.7 16 16.2M9 9.5H9.1M15 9.5H15.1");
/// Sad, filled.
pub const SAD_SOLID: Icon = Icon::layers("Sad, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8 16.2Q12 12.7 16 16.2M9 9.5H9.1M15 9.5H15.1").width(1.8).cut()]);
/// Safe.
pub const SAFE: Icon = Icon::line("Safe", "M5.5 3.5H18.5Q20.5 3.5 20.5 5.5V17Q20.5 19 18.5 19H5.5Q3.5 19 3.5 17V5.5Q3.5 3.5 5.5 3.5ZM8.8 11.3A3.2 3.2 0 1 0 15.2 11.3A3.2 3.2 0 1 0 8.8 11.3ZM7 19V21M17 19V21");
/// Safe, filled.
pub const SAFE_SOLID: Icon = Icon::layers("Safe, filled", &[Layer::solid("M5.5 3.5H18.5Q20.5 3.5 20.5 5.5V17Q20.5 19 18.5 19H5.5Q3.5 19 3.5 17V5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M5.5 3.5H18.5Q20.5 3.5 20.5 5.5V17Q20.5 19 18.5 19H5.5Q3.5 19 3.5 17V5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M8.8 11.3A3.2 3.2 0 1 0 15.2 11.3A3.2 3.2 0 1 0 8.8 11.3Z").width(1.8).cut(), Layer::line("M7 19V21M17 19V21")]);
/// Sailboat.
pub const SAILBOAT: Icon = Icon::line("Sailboat", "M10.6 3.6V14H4.2ZM14 6.5L19 14H14ZM3 17.3H21L19.5 19.6Q18.9 20.6 17.7 20.6H6.3Q5.1 20.6 4.5 19.6Z");
/// Sailboat, filled.
pub const SAILBOAT_SOLID: Icon = Icon::layers("Sailboat, filled", &[Layer::solid("M10.6 3.6V14H4.2ZM14 6.5L19 14H14ZM3 17.3H21L19.5 19.6Q18.9 20.6 17.7 20.6H6.3Q5.1 20.6 4.5 19.6Z"), Layer::line("M10.6 3.6V14H4.2ZM14 6.5L19 14H14ZM3 17.3H21L19.5 19.6Q18.9 20.6 17.7 20.6H6.3Q5.1 20.6 4.5 19.6Z")]);
/// Satellite.
pub const SATELLITE: Icon = Icon::line("Satellite", "M13.41 8.75L15.25 10.59Q15.96 11.29 15.25 12L12 15.25Q11.29 15.96 10.59 15.25L8.75 13.41Q8.04 12.71 8.75 12L12 8.75Q12.71 8.04 13.41 8.75ZM7.76 3.51L9.88 5.64Q10.44 6.2 9.88 6.77L6.77 9.88Q6.2 10.44 5.64 9.88L3.51 7.76Q2.95 7.19 3.51 6.63L6.63 3.51Q7.19 2.95 7.76 3.51ZM18.36 14.12L20.49 16.24Q21.05 16.81 20.49 17.37L17.37 20.49Q16.81 21.05 16.24 20.49L14.12 18.36Q13.56 17.8 14.12 17.23L17.23 14.12Q17.8 13.56 18.36 14.12ZM8.32 8.32L10.37 10.37M13.63 13.63L15.68 15.68");
/// Satellite dish.
pub const SATELLITE_DISH: Icon = Icon::line("Satellite dish", "M4.7 8L16 19.3C11.7 21.7 7.7 20.5 5.6 18.4C3.5 16.3 2.3 12.3 4.7 8ZM10.3 13.7L14.3 9.7M14 4.3A5.7 5.7 0 0 1 19.7 10");
/// Satellite dish, filled.
pub const SATELLITE_DISH_SOLID: Icon = Icon::layers("Satellite dish, filled", &[Layer::solid("M4.7 8L16 19.3C11.7 21.7 7.7 20.5 5.6 18.4C3.5 16.3 2.3 12.3 4.7 8Z"), Layer::line("M4.7 8L16 19.3C11.7 21.7 7.7 20.5 5.6 18.4C3.5 16.3 2.3 12.3 4.7 8Z"), Layer::line("M10.3 13.7L14.3 9.7M14 4.3A5.7 5.7 0 0 1 19.7 10")]);
/// Satellite, filled.
pub const SATELLITE_SOLID: Icon = Icon::layers("Satellite, filled", &[Layer::solid("M13.41 8.75L15.25 10.59Q15.96 11.29 15.25 12L12 15.25Q11.29 15.96 10.59 15.25L8.75 13.41Q8.04 12.71 8.75 12L12 8.75Q12.71 8.04 13.41 8.75ZM7.76 3.51L9.88 5.64Q10.44 6.2 9.88 6.77L6.77 9.88Q6.2 10.44 5.64 9.88L3.51 7.76Q2.95 7.19 3.51 6.63L6.63 3.51Q7.19 2.95 7.76 3.51ZM18.36 14.12L20.49 16.24Q21.05 16.81 20.49 17.37L17.37 20.49Q16.81 21.05 16.24 20.49L14.12 18.36Q13.56 17.8 14.12 17.23L17.23 14.12Q17.8 13.56 18.36 14.12Z"), Layer::line("M13.41 8.75L15.25 10.59Q15.96 11.29 15.25 12L12 15.25Q11.29 15.96 10.59 15.25L8.75 13.41Q8.04 12.71 8.75 12L12 8.75Q12.71 8.04 13.41 8.75ZM7.76 3.51L9.88 5.64Q10.44 6.2 9.88 6.77L6.77 9.88Q6.2 10.44 5.64 9.88L3.51 7.76Q2.95 7.19 3.51 6.63L6.63 3.51Q7.19 2.95 7.76 3.51ZM18.36 14.12L20.49 16.24Q21.05 16.81 20.49 17.37L17.37 20.49Q16.81 21.05 16.24 20.49L14.12 18.36Q13.56 17.8 14.12 17.23L17.23 14.12Q17.8 13.56 18.36 14.12Z"), Layer::line("M8.32 8.32L10.37 10.37M13.63 13.63L15.68 15.68")]);
/// Save.
pub const SAVE: Icon = Icon::line("Save", "M5.5 3.5H15.5L20.5 8.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5V5.5Q3.5 3.5 5.5 3.5ZM7.5 20.5V14Q7.5 13 8.5 13H15.5Q16.5 13 16.5 14V20.5M8 3.5V8H14");
/// Save, filled.
pub const SAVE_SOLID: Icon = Icon::layers("Save, filled", &[Layer::solid("M5.5 3.5H15.5L20.5 8.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5V5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M5.5 3.5H15.5L20.5 8.5V18.5Q20.5 20.5 18.5 20.5H5.5Q3.5 20.5 3.5 18.5V5.5Q3.5 3.5 5.5 3.5Z"), Layer::line("M7.5 20.5V14Q7.5 13 8.5 13H15.5Q16.5 13 16.5 14V20.5M8 3.5V8H14").width(1.8).cut()]);
/// Weight.
pub const SCALE: Icon = Icon::line("Weight", "M7 4H17Q20.5 4 20.5 7.5V17Q20.5 20.5 17 20.5H7Q3.5 20.5 3.5 17V7.5Q3.5 4 7 4ZM7.7 12.5A4.3 4.3 0 0 1 16.3 12.5ZM12 12.5L13.2 10.7");
/// Weight, filled.
pub const SCALE_SOLID: Icon = Icon::layers("Weight, filled", &[Layer::solid("M7 4H17Q20.5 4 20.5 7.5V17Q20.5 20.5 17 20.5H7Q3.5 20.5 3.5 17V7.5Q3.5 4 7 4Z"), Layer::line("M7 4H17Q20.5 4 20.5 7.5V17Q20.5 20.5 17 20.5H7Q3.5 20.5 3.5 17V7.5Q3.5 4 7 4Z"), Layer::line("M7.7 12.5A4.3 4.3 0 0 1 16.3 12.5ZM12 12.5L13.2 10.7").width(1.8).cut()]);
/// Scan.
pub const SCAN: Icon = Icon::line("Scan", "M4 8V6Q4 4 6 4H8M16 4H18Q20 4 20 6V8M20 16V18Q20 20 18 20H16M8 20H6Q4 20 4 18V16M3.5 12H20.5");
/// Scatter chart.
pub const SCATTER_CHART: Icon = Icon::line("Scatter chart", "M3.5 3.5V18.5Q3.5 20.5 5.5 20.5H20.5M8.5 15H8.6M11 9.5H11.1M15 13H15.1M18.5 7H18.6");
/// Scooter.
pub const SCOOTER: Icon = Icon::line("Scooter", "M3.3 18.2A2 2 0 1 0 7.3 18.2A2 2 0 1 0 3.3 18.2ZM16.7 18.2A2 2 0 1 0 20.7 18.2A2 2 0 1 0 16.7 18.2ZM14 4.5H16.4L18.4 16.2M7.3 18.2H12.5Q13.3 14.3 17.8 12.8");
/// Screw.
pub const SCREW: Icon = Icon::line("Screw", "M7.5 3.5H16.5V6Q16.5 7.7 14.8 7.7H9.2Q7.5 7.7 7.5 6ZM12 7.7V21M9.3 12.2L14.7 10.7M9.3 15.9L14.7 14.4M10 19.4L14 18.2");
/// Screw, filled.
pub const SCREW_SOLID: Icon = Icon::layers("Screw, filled", &[Layer::solid("M7.5 3.5H16.5V6Q16.5 7.7 14.8 7.7H9.2Q7.5 7.7 7.5 6Z"), Layer::line("M7.5 3.5H16.5V6Q16.5 7.7 14.8 7.7H9.2Q7.5 7.7 7.5 6Z"), Layer::line("M12 7.7V21M9.3 12.2L14.7 10.7M9.3 15.9L14.7 14.4M10 19.4L14 18.2")]);
/// Screwdriver.
pub const SCREWDRIVER: Icon = Icon::line("Screwdriver", "M18.36 4.65L19.35 5.64Q20.77 7.05 19.35 8.46L16.03 11.79Q14.62 13.2 13.2 11.79L12.21 10.8Q10.8 9.38 12.21 7.97L15.54 4.65Q16.95 3.23 18.36 4.65ZM16.81 7.19L14.83 9.17M12.71 11.29L5.14 18.86");
/// Screwdriver, filled.
pub const SCREWDRIVER_SOLID: Icon = Icon::layers("Screwdriver, filled", &[Layer::solid("M18.36 4.65L19.35 5.64Q20.77 7.05 19.35 8.46L16.03 11.79Q14.62 13.2 13.2 11.79L12.21 10.8Q10.8 9.38 12.21 7.97L15.54 4.65Q16.95 3.23 18.36 4.65Z"), Layer::line("M18.36 4.65L19.35 5.64Q20.77 7.05 19.35 8.46L16.03 11.79Q14.62 13.2 13.2 11.79L12.21 10.8Q10.8 9.38 12.21 7.97L15.54 4.65Q16.95 3.23 18.36 4.65Z"), Layer::line("M16.81 7.19L14.83 9.17").width(1.8).cut(), Layer::line("M12.71 11.29L5.14 18.86")]);
/// Memory card.
pub const SD_CARD: Icon = Icon::line("Memory card", "M7 3L13.1 3Q14 3 14.64 3.64L18.36 7.36Q19 8 19 8.9L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3ZM9 6.5V9M12.5 6.5V9");
/// Memory card, filled.
pub const SD_CARD_SOLID: Icon = Icon::layers("Memory card, filled", &[Layer::solid("M7 3L13.1 3Q14 3 14.64 3.64L18.36 7.36Q19 8 19 8.9L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3Z"), Layer::line("M7 3L13.1 3Q14 3 14.64 3.64L18.36 7.36Q19 8 19 8.9L19 19Q19 21 17 21L7 21Q5 21 5 19L5 5Q5 3 7 3Z"), Layer::line("M9 6.5V9M12.5 6.5V9").width(1.8).cut()]);
/// Search.
pub const SEARCH: Icon = Icon::line("Search", "M4 10.5A6.5 6.5 0 1 0 17 10.5A6.5 6.5 0 1 0 4 10.5ZM15.4 15.4L20.5 20.5");
/// Security camera.
pub const SECURITY_CAMERA: Icon = Icon::line("Security camera", "M3.1 9L5.6 4.4Q6.2 3.3 7.4 3.8L19.2 8.9Q20.7 9.6 19.9 11L18.2 14.2Q17.5 15.4 16.2 14.9L3.8 10.3Q2.6 9.9 3.1 9ZM15.8 11.2H15.9M10.5 12.8L9 17.3H3.5M3.5 14.3V20.3");
/// Security camera, off.
pub const SECURITY_CAMERA_OFF: Icon = Icon::layers("Security camera, off", &[Layer::line("M3.1 9L5.6 4.4Q6.2 3.3 7.4 3.8L19.2 8.9Q20.7 9.6 19.9 11L18.2 14.2Q17.5 15.4 16.2 14.9L3.8 10.3Q2.6 9.9 3.1 9ZM15.8 11.2H15.9M10.5 12.8L9 17.3H3.5M3.5 14.3V20.3"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Security camera, filled.
pub const SECURITY_CAMERA_SOLID: Icon = Icon::layers("Security camera, filled", &[Layer::solid("M3.1 9L5.6 4.4Q6.2 3.3 7.4 3.8L19.2 8.9Q20.7 9.6 19.9 11L18.2 14.2Q17.5 15.4 16.2 14.9L3.8 10.3Q2.6 9.9 3.1 9Z"), Layer::line("M3.1 9L5.6 4.4Q6.2 3.3 7.4 3.8L19.2 8.9Q20.7 9.6 19.9 11L18.2 14.2Q17.5 15.4 16.2 14.9L3.8 10.3Q2.6 9.9 3.1 9Z"), Layer::line("M15.8 11.2H15.9").width(1.8).cut(), Layer::line("M10.5 12.8L9 17.3H3.5M3.5 14.3V20.3")]);
/// Send.
pub const SEND: Icon = Icon::line("Send", "M20.12 5.45L15.38 18.55C14.91 19.87 13.93 19.94 13.28 18.71L11.72 15.79Q10.5 13.5 8.21 12.28L5.29 10.72C4.06 10.07 4.13 9.09 5.45 8.62L18.55 3.88C19.93 3.39 20.61 4.07 20.12 5.45ZM10.5 13.5L19.6 4.4");
/// Send, filled.
pub const SEND_SOLID: Icon = Icon::layers("Send, filled", &[Layer::solid("M20.12 5.45L15.38 18.55C14.91 19.87 13.93 19.94 13.28 18.71L11.72 15.79Q10.5 13.5 8.21 12.28L5.29 10.72C4.06 10.07 4.13 9.09 5.45 8.62L18.55 3.88C19.93 3.39 20.61 4.07 20.12 5.45Z"), Layer::line("M20.12 5.45L15.38 18.55C14.91 19.87 13.93 19.94 13.28 18.71L11.72 15.79Q10.5 13.5 8.21 12.28L5.29 10.72C4.06 10.07 4.13 9.09 5.45 8.62L18.55 3.88C19.93 3.39 20.61 4.07 20.12 5.45Z"), Layer::line("M10.5 13.5L19.6 4.4").width(1.8).cut()]);
/// Server.
pub const SERVER: Icon = Icon::line("Server", "M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM5.5 13H18.5Q20.5 13 20.5 15V18Q20.5 20 18.5 20H5.5Q3.5 20 3.5 18V15Q3.5 13 5.5 13ZM7 7.5H7.1M7 16.5H7.1M11 7.5H17M11 16.5H17");
/// Server, problem.
pub const SERVER_ALERT: Icon = Icon::layers("Server, problem", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Server, fast.
pub const SERVER_BOLT: Icon = Icon::layers("Server, fast", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Server, done.
pub const SERVER_CHECK: Icon = Icon::layers("Server, done", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Server, later.
pub const SERVER_CLOCK: Icon = Icon::layers("Server, later", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Server, discard.
pub const SERVER_CLOSE: Icon = Icon::layers("Server, discard", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Server, download.
pub const SERVER_DOWNLOAD: Icon = Icon::layers("Server, download", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Server, edit.
pub const SERVER_EDIT: Icon = Icon::layers("Server, edit", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Server, settings.
pub const SERVER_GEAR: Icon = Icon::layers("Server, settings", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Server, help.
pub const SERVER_HELP: Icon = Icon::layers("Server, help", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Server, link.
pub const SERVER_LINK: Icon = Icon::layers("Server, link", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Server, locked.
pub const SERVER_LOCK: Icon = Icon::layers("Server, locked", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Server, remove.
pub const SERVER_MINUS: Icon = Icon::layers("Server, remove", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Server, off.
pub const SERVER_OFF: Icon = Icon::layers("Server, off", &[Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM5.5 13H18.5Q20.5 13 20.5 15V18Q20.5 20 18.5 20H5.5Q3.5 20 3.5 18V15Q3.5 13 5.5 13ZM7 7.5H7.1M7 16.5H7.1M11 7.5H17M11 16.5H17"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Server, add.
pub const SERVER_PLUS: Icon = Icon::layers("Server, add", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Server, refresh.
pub const SERVER_REFRESH: Icon = Icon::layers("Server, refresh", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Server, search.
pub const SERVER_SEARCH: Icon = Icon::layers("Server, search", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Server, share.
pub const SERVER_SHARE: Icon = Icon::layers("Server, share", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Server, filled.
pub const SERVER_SOLID: Icon = Icon::layers("Server, filled", &[Layer::solid("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM5.5 13H18.5Q20.5 13 20.5 15V18Q20.5 20 18.5 20H5.5Q3.5 20 3.5 18V15Q3.5 13 5.5 13Z"), Layer::line("M5.5 4H18.5Q20.5 4 20.5 6V9Q20.5 11 18.5 11H5.5Q3.5 11 3.5 9V6Q3.5 4 5.5 4ZM5.5 13H18.5Q20.5 13 20.5 15V18Q20.5 20 18.5 20H5.5Q3.5 20 3.5 18V15Q3.5 13 5.5 13Z"), Layer::line("M7 7.5H7.1M7 16.5H7.1M11 7.5H17M11 16.5H17").width(1.8).cut()]);
/// Server, smart.
pub const SERVER_SPARKLE: Icon = Icon::layers("Server, smart", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Server, upload.
pub const SERVER_UPLOAD: Icon = Icon::layers("Server, upload", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Server, person.
pub const SERVER_USER: Icon = Icon::layers("Server, person", &[Layer::line("M4.18 2.5L15.1 2.5Q16.78 2.5 16.78 4.18L16.78 6.7Q16.78 8.38 15.1 8.38L4.18 8.38Q2.5 8.38 2.5 6.7L2.5 4.18Q2.5 2.5 4.18 2.5ZM4.18 10.06L15.1 10.06Q16.78 10.06 16.78 11.74L16.78 14.26Q16.78 15.94 15.1 15.94L4.18 15.94Q2.5 15.94 2.5 14.26L2.5 11.74Q2.5 10.06 4.18 10.06ZM5.44 5.44L5.52 5.44M5.44 13L5.52 13M8.8 5.44L13.84 5.44M8.8 13L13.84 13"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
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
/// Shield, fast.
pub const SHIELD_BOLT: Icon = Icon::layers("Shield, fast", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Shield, done.
pub const SHIELD_CHECK: Icon = Icon::layers("Shield, done", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Shield, later.
pub const SHIELD_CLOCK: Icon = Icon::layers("Shield, later", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Shield, discard.
pub const SHIELD_CLOSE: Icon = Icon::layers("Shield, discard", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Shield, download.
pub const SHIELD_DOWNLOAD: Icon = Icon::layers("Shield, download", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Shield, edit.
pub const SHIELD_EDIT: Icon = Icon::layers("Shield, edit", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Shield, settings.
pub const SHIELD_GEAR: Icon = Icon::layers("Shield, settings", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Shield, help.
pub const SHIELD_HELP: Icon = Icon::layers("Shield, help", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Shield, link.
pub const SHIELD_LINK: Icon = Icon::layers("Shield, link", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Shield, locked.
pub const SHIELD_LOCK: Icon = Icon::layers("Shield, locked", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Shield, remove.
pub const SHIELD_MINUS: Icon = Icon::layers("Shield, remove", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Shield, off.
pub const SHIELD_OFF: Icon = Icon::layers("Shield, off", &[Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Shield, add.
pub const SHIELD_PLUS: Icon = Icon::layers("Shield, add", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Shield, refresh.
pub const SHIELD_REFRESH: Icon = Icon::layers("Shield, refresh", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Shield, search.
pub const SHIELD_SEARCH: Icon = Icon::layers("Shield, search", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Shield, share.
pub const SHIELD_SHARE: Icon = Icon::layers("Shield, share", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Protection, filled.
pub const SHIELD_SOLID: Icon = Icon::layers("Protection, filled", &[Layer::solid("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::line("M13.5 3.56L18 5.24Q19.5 5.8 19.5 7.4L19.5 11.5C19.5 15.87 16.82 18.79 13.48 20.39Q12 21 10.52 20.39C7.18 18.79 4.5 15.87 4.5 11.5L4.5 7.4Q4.5 5.8 6 5.24L10.5 3.56Q12 3 13.5 3.56Z"), Layer::line("M8.8 11.8L10.1 13.1Q11.2 14.2 12.25 13.05L15.4 9.6").width(1.8).cut()]);
/// Shield, smart.
pub const SHIELD_SPARKLE: Icon = Icon::layers("Shield, smart", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Shield, upload.
pub const SHIELD_UPLOAD: Icon = Icon::layers("Shield, upload", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Shield, person.
pub const SHIELD_USER: Icon = Icon::layers("Shield, person", &[Layer::line("M10.06 2.74L13.84 4.15Q15.1 4.62 15.1 5.96L15.1 9.4C15.1 13.08 12.85 15.53 10.04 16.87Q8.8 17.38 7.56 16.87C4.75 15.53 2.5 13.08 2.5 9.4L2.5 5.96Q2.5 4.62 3.76 4.15L7.54 2.74Q8.8 2.26 10.06 2.74Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Ship.
pub const SHIP: Icon = Icon::line("Ship", "M4.14 12.62L10.86 10.38Q12 10 13.14 10.38L19.86 12.62Q21 13 20.5 14.09L18.5 18.41Q18 19.5 16.8 19.5L7.2 19.5Q6 19.5 5.5 18.41L3.5 14.09Q3 13 4.14 12.62ZM6.5 11.5V7H17.5V11.5M12 7V3.5");
/// Ship, filled.
pub const SHIP_SOLID: Icon = Icon::layers("Ship, filled", &[Layer::solid("M4.14 12.62L10.86 10.38Q12 10 13.14 10.38L19.86 12.62Q21 13 20.5 14.09L18.5 18.41Q18 19.5 16.8 19.5L7.2 19.5Q6 19.5 5.5 18.41L3.5 14.09Q3 13 4.14 12.62Z"), Layer::line("M4.14 12.62L10.86 10.38Q12 10 13.14 10.38L19.86 12.62Q21 13 20.5 14.09L18.5 18.41Q18 19.5 16.8 19.5L7.2 19.5Q6 19.5 5.5 18.41L3.5 14.09Q3 13 4.14 12.62Z"), Layer::line("M6.5 11.5V7H17.5V11.5M12 7V3.5")]);
/// Clothes.
pub const SHIRT: Icon = Icon::line("Clothes", "M9.32 4.23Q12 6.27 14.68 4.23Q15.5 3.5 16.44 4.07L20.36 6.43Q21.3 7 20.75 7.95L19.28 10.48Q18.8 11.3 17.97 10.84L17.83 10.76C17.27 10.45 17 10.61 17 11.25L17 19.4Q17 20.5 15.9 20.5L8.1 20.5Q7 20.5 7 19.4L7 11.25C7 10.61 6.73 10.45 6.17 10.76L6.03 10.84Q5.2 11.3 4.72 10.48L3.25 7.95Q2.7 7 3.64 6.43L7.56 4.07Q8.5 3.5 9.32 4.23Z");
/// Clothes, filled.
pub const SHIRT_SOLID: Icon = Icon::layers("Clothes, filled", &[Layer::solid("M9.32 4.23Q12 6.27 14.68 4.23Q15.5 3.5 16.44 4.07L20.36 6.43Q21.3 7 20.75 7.95L19.28 10.48Q18.8 11.3 17.97 10.84L17.83 10.76C17.27 10.45 17 10.61 17 11.25L17 19.4Q17 20.5 15.9 20.5L8.1 20.5Q7 20.5 7 19.4L7 11.25C7 10.61 6.73 10.45 6.17 10.76L6.03 10.84Q5.2 11.3 4.72 10.48L3.25 7.95Q2.7 7 3.64 6.43L7.56 4.07Q8.5 3.5 9.32 4.23Z"), Layer::line("M9.32 4.23Q12 6.27 14.68 4.23Q15.5 3.5 16.44 4.07L20.36 6.43Q21.3 7 20.75 7.95L19.28 10.48Q18.8 11.3 17.97 10.84L17.83 10.76C17.27 10.45 17 10.61 17 11.25L17 19.4Q17 20.5 15.9 20.5L8.1 20.5Q7 20.5 7 19.4L7 11.25C7 10.61 6.73 10.45 6.17 10.76L6.03 10.84Q5.2 11.3 4.72 10.48L3.25 7.95Q2.7 7 3.64 6.43L7.56 4.07Q8.5 3.5 9.32 4.23Z")]);
/// Shoe.
pub const SHOE: Icon = Icon::line("Shoe", "M3.3 7H8.3Q9.5 11 13 11.7L17.7 12.7Q20.8 13.4 20.8 16.5V19H3.3ZM3.3 15.7H20.7M11 9.4L9.4 11.3");
/// Shoe, filled.
pub const SHOE_SOLID: Icon = Icon::layers("Shoe, filled", &[Layer::solid("M3.3 7H8.3Q9.5 11 13 11.7L17.7 12.7Q20.8 13.4 20.8 16.5V19H3.3Z"), Layer::line("M3.3 7H8.3Q9.5 11 13 11.7L17.7 12.7Q20.8 13.4 20.8 16.5V19H3.3Z"), Layer::line("M3.3 15.7H20.7M11 9.4L9.4 11.3").width(1.8).cut()]);
/// Shovel.
pub const SHOVEL: Icon = Icon::line("Shovel", "M8.46 10.3L13.7 15.54L10.94 18.29Q8.96 20.27 5.07 18.93Q3.73 15.04 5.71 13.06ZM11.08 12.92L18.58 5.42M16.81 3.66L20.34 7.19");
/// Shovel, filled.
pub const SHOVEL_SOLID: Icon = Icon::layers("Shovel, filled", &[Layer::solid("M8.46 10.3L13.7 15.54L10.94 18.29Q8.96 20.27 5.07 18.93Q3.73 15.04 5.71 13.06Z"), Layer::line("M8.46 10.3L13.7 15.54L10.94 18.29Q8.96 20.27 5.07 18.93Q3.73 15.04 5.71 13.06Z"), Layer::line("M11.08 12.92L18.58 5.42M16.81 3.66L20.34 7.19")]);
/// Shower.
pub const SHOWER: Icon = Icon::line("Shower", "M5.5 12.3A6.5 6.5 0 0 1 18.5 12.3ZM12 5.8V3M8 15.7V16.9M12 15.7V16.9M16 15.7V16.9M8 19.9V21M12 19.9V21M16 19.9V21");
/// Shower, off.
pub const SHOWER_OFF: Icon = Icon::layers("Shower, off", &[Layer::line("M5.5 12.3A6.5 6.5 0 0 1 18.5 12.3ZM12 5.8V3M8 15.7V16.9M12 15.7V16.9M16 15.7V16.9M8 19.9V21M12 19.9V21M16 19.9V21"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Shower, filled.
pub const SHOWER_SOLID: Icon = Icon::layers("Shower, filled", &[Layer::solid("M5.5 12.3A6.5 6.5 0 0 1 18.5 12.3Z"), Layer::line("M5.5 12.3A6.5 6.5 0 0 1 18.5 12.3Z"), Layer::line("M12 5.8V3M8 15.7V16.9M12 15.7V16.9M16 15.7V16.9M8 19.9V21M12 19.9V21M16 19.9V21")]);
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
/// SIM card.
pub const SIM_CARD: Icon = Icon::line("SIM card", "M7 3.3H13.3L19 9V18.7Q19 20.7 17 20.7H7Q5 20.7 5 18.7V5.3Q5 3.3 7 3.3ZM8.7 11.7H15.3V17.2H8.7ZM12 11.7V17.2");
/// SIM card, filled.
pub const SIM_CARD_SOLID: Icon = Icon::layers("SIM card, filled", &[Layer::solid("M7 3.3H13.3L19 9V18.7Q19 20.7 17 20.7H7Q5 20.7 5 18.7V5.3Q5 3.3 7 3.3Z"), Layer::line("M7 3.3H13.3L19 9V18.7Q19 20.7 17 20.7H7Q5 20.7 5 18.7V5.3Q5 3.3 7 3.3Z"), Layer::line("M8.7 11.7H15.3V17.2H8.7ZM12 11.7V17.2").width(1.8).cut()]);
/// Emergency.
pub const SIREN: Icon = Icon::line("Emergency", "M6.5 16V11A5.5 5.5 0 0 1 17.5 11V16ZM5 16H19Q20 16 20 17V19.5Q20 20.5 19 20.5H5Q4 20.5 4 19.5V17Q4 16 5 16ZM12 2.3V2.4M4 5L5 6M20 5L19 6M6 16H18");
/// Emergency, off.
pub const SIREN_OFF: Icon = Icon::layers("Emergency, off", &[Layer::line("M6.5 16V11A5.5 5.5 0 0 1 17.5 11V16ZM5 16H19Q20 16 20 17V19.5Q20 20.5 19 20.5H5Q4 20.5 4 19.5V17Q4 16 5 16ZM12 2.3V2.4M4 5L5 6M20 5L19 6M6 16H18"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Emergency, filled.
pub const SIREN_SOLID: Icon = Icon::layers("Emergency, filled", &[Layer::solid("M6.5 16V11A5.5 5.5 0 0 1 17.5 11V16ZM5 16H19Q20 16 20 17V19.5Q20 20.5 19 20.5H5Q4 20.5 4 19.5V17Q4 16 5 16Z"), Layer::line("M6.5 16V11A5.5 5.5 0 0 1 17.5 11V16ZM5 16H19Q20 16 20 17V19.5Q20 20.5 19 20.5H5Q4 20.5 4 19.5V17Q4 16 5 16Z"), Layer::line("M6 16H18").width(1.8).cut(), Layer::line("M12 2.3V2.4M4 5L5 6M20 5L19 6")]);
/// Skateboard.
pub const SKATEBOARD: Icon = Icon::line("Skateboard", "M5.6 16.3A1.9 1.9 0 1 0 9.4 16.3A1.9 1.9 0 1 0 5.6 16.3ZM14.6 16.3A1.9 1.9 0 1 0 18.4 16.3A1.9 1.9 0 1 0 14.6 16.3ZM3 8.7Q4.3 11.5 7 11.5H17Q19.7 11.5 21 8.7");
/// Next track.
pub const SKIP_NEXT: Icon = Icon::solid("Next track", "M6.36 4.84L14.64 10.16Q17.5 12 14.64 13.84L6.36 19.16C4.55 20.32 3.5 19.75 3.5 17.6L3.5 6.4C3.5 4.25 4.55 3.68 6.36 4.84ZM19.1 4.5H19.1Q20.6 4.5 20.6 6V18Q20.6 19.5 19.1 19.5H19.1Q17.6 19.5 17.6 18V6Q17.6 4.5 19.1 4.5Z");
/// Previous track.
pub const SKIP_PREVIOUS: Icon = Icon::solid("Previous track", "M17.64 4.84L9.36 10.16Q6.5 12 9.36 13.84L17.64 19.16C19.45 20.32 20.5 19.75 20.5 17.6L20.5 6.4C20.5 4.25 19.45 3.68 17.64 4.84ZM4.9 4.5H4.9Q6.4 4.5 6.4 6V18Q6.4 19.5 4.9 19.5H4.9Q3.4 19.5 3.4 18V6Q3.4 4.5 4.9 4.5Z");
/// Danger.
pub const SKULL: Icon = Icon::line("Danger", "M8 19.8L8 17.7Q8 17 7.38 16.68Q3.8 14.68 3.8 10.8C3.8 6.27 7.47 2.6 12 2.6C16.53 2.6 20.2 6.27 20.2 10.8Q20.2 14.68 16.62 16.68Q16 17 16 17.7L16 19.8Q16 20.5 15.3 20.5L8.7 20.5Q8 20.5 8 19.8ZM9 11.5H9.1M15 11.5H15.1M12 17.5V20");
/// Danger, filled.
pub const SKULL_SOLID: Icon = Icon::layers("Danger, filled", &[Layer::solid("M8 19.8L8 17.7Q8 17 7.38 16.68Q3.8 14.68 3.8 10.8C3.8 6.27 7.47 2.6 12 2.6C16.53 2.6 20.2 6.27 20.2 10.8Q20.2 14.68 16.62 16.68Q16 17 16 17.7L16 19.8Q16 20.5 15.3 20.5L8.7 20.5Q8 20.5 8 19.8Z"), Layer::line("M8 19.8L8 17.7Q8 17 7.38 16.68Q3.8 14.68 3.8 10.8C3.8 6.27 7.47 2.6 12 2.6C16.53 2.6 20.2 6.27 20.2 10.8Q20.2 14.68 16.62 16.68Q16 17 16 17.7L16 19.8Q16 20.5 15.3 20.5L8.7 20.5Q8 20.5 8 19.8Z"), Layer::line("M9 11.5H9.1M15 11.5H15.1M12 17.5V20").width(1.8).cut()]);
/// Sleeping.
pub const SLEEPING: Icon = Icon::line("Sleeping", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM7.3 10.3Q8.8 11.8 10.3 10.3M13.7 10.3Q15.2 11.8 16.7 10.3M10.7 15.5H13.3");
/// Sleeping, filled.
pub const SLEEPING_SOLID: Icon = Icon::layers("Sleeping, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M7.3 10.3Q8.8 11.8 10.3 10.3M13.7 10.3Q15.2 11.8 16.7 10.3M10.7 15.5H13.3").width(1.8).cut()]);
/// Options.
pub const SLIDERS: Icon = Icon::line("Options", "M3 7H12.5M17.5 7H21M3 17H6.5M11.5 17H21M12.5 7A2.5 2.5 0 1 0 17.5 7A2.5 2.5 0 1 0 12.5 7ZM6.5 17A2.5 2.5 0 1 0 11.5 17A2.5 2.5 0 1 0 6.5 17Z");
/// Smartwatch.
pub const SMARTWATCH: Icon = Icon::line("Smartwatch", "M8.8 6.3H15.2Q18.2 6.3 18.2 9.3V14.7Q18.2 17.7 15.2 17.7H8.8Q5.8 17.7 5.8 14.7V9.3Q5.8 6.3 8.8 6.3ZM8.6 12H10.3L11.7 9.8L13 14L13.9 12H15.4M8.3 6.3L9.2 3H14.8L15.7 6.3M8.3 17.7L9.2 21H14.8L15.7 17.7");
/// Smartwatch, off.
pub const SMARTWATCH_OFF: Icon = Icon::layers("Smartwatch, off", &[Layer::line("M8.8 6.3H15.2Q18.2 6.3 18.2 9.3V14.7Q18.2 17.7 15.2 17.7H8.8Q5.8 17.7 5.8 14.7V9.3Q5.8 6.3 8.8 6.3ZM8.6 12H10.3L11.7 9.8L13 14L13.9 12H15.4M8.3 6.3L9.2 3H14.8L15.7 6.3M8.3 17.7L9.2 21H14.8L15.7 17.7"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Smartwatch, filled.
pub const SMARTWATCH_SOLID: Icon = Icon::layers("Smartwatch, filled", &[Layer::solid("M8.8 6.3H15.2Q18.2 6.3 18.2 9.3V14.7Q18.2 17.7 15.2 17.7H8.8Q5.8 17.7 5.8 14.7V9.3Q5.8 6.3 8.8 6.3Z"), Layer::line("M8.8 6.3H15.2Q18.2 6.3 18.2 9.3V14.7Q18.2 17.7 15.2 17.7H8.8Q5.8 17.7 5.8 14.7V9.3Q5.8 6.3 8.8 6.3Z"), Layer::line("M8.6 12H10.3L11.7 9.8L13 14L13.9 12H15.4").width(1.8).cut(), Layer::line("M8.3 6.3L9.2 3H14.8L15.7 6.3M8.3 17.7L9.2 21H14.8L15.7 17.7")]);
/// Happy.
pub const SMILE: Icon = Icon::line("Happy", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8 14Q12 18 16 14M9 9.5H9.1M15 9.5H15.1");
/// Happy, filled.
pub const SMILE_SOLID: Icon = Icon::layers("Happy, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8 14Q12 18 16 14M9 9.5H9.1M15 9.5H15.1").width(1.8).cut()]);
/// Snail.
pub const SNAIL: Icon = Icon::line("Snail", "M7.8 10.6A5.9 5.9 0 1 0 19.6 10.6A5.9 5.9 0 1 0 7.8 10.6ZM16.6 10.6A2.9 2.9 0 1 1 13.7 7.7M21 19.7H8Q4.6 19.7 4.6 16.3V11.3M4.6 11.3L3 8.3M4.6 11.3L6 8.5");
/// Snail, filled.
pub const SNAIL_SOLID: Icon = Icon::layers("Snail, filled", &[Layer::solid("M7.8 10.6A5.9 5.9 0 1 0 19.6 10.6A5.9 5.9 0 1 0 7.8 10.6Z"), Layer::line("M7.8 10.6A5.9 5.9 0 1 0 19.6 10.6A5.9 5.9 0 1 0 7.8 10.6Z"), Layer::line("M16.6 10.6A2.9 2.9 0 1 1 13.7 7.7").width(1.8).cut(), Layer::line("M21 19.7H8Q4.6 19.7 4.6 16.3V11.3M4.6 11.3L3 8.3M4.6 11.3L6 8.5")]);
/// Frost.
pub const SNOWFLAKE: Icon = Icon::line("Frost", "M12 3V21M4.2 7.5L19.8 16.5M19.8 7.5L4.2 16.5M9.5 4.5L12 7L14.5 4.5M9.5 19.5L12 17L14.5 19.5");
/// Soap.
pub const SOAP: Icon = Icon::line("Soap", "M7.5 12H16.5Q20.5 12 20.5 16V16.3Q20.5 20.3 16.5 20.3H7.5Q3.5 20.3 3.5 16.3V16Q3.5 12 7.5 12ZM9.5 16.2H14.5M6.2 6.7A1.8 1.8 0 1 0 9.8 6.7A1.8 1.8 0 1 0 6.2 6.7ZM12 5.8A2.5 2.5 0 1 0 17 5.8A2.5 2.5 0 1 0 12 5.8Z");
/// Soap, filled.
pub const SOAP_SOLID: Icon = Icon::layers("Soap, filled", &[Layer::solid("M7.5 12H16.5Q20.5 12 20.5 16V16.3Q20.5 20.3 16.5 20.3H7.5Q3.5 20.3 3.5 16.3V16Q3.5 12 7.5 12Z"), Layer::line("M7.5 12H16.5Q20.5 12 20.5 16V16.3Q20.5 20.3 16.5 20.3H7.5Q3.5 20.3 3.5 16.3V16Q3.5 12 7.5 12Z"), Layer::line("M9.5 16.2H14.5").width(1.8).cut(), Layer::line("M6.2 6.7A1.8 1.8 0 1 0 9.8 6.7A1.8 1.8 0 1 0 6.2 6.7ZM12 5.8A2.5 2.5 0 1 0 17 5.8A2.5 2.5 0 1 0 12 5.8Z")]);
/// Sock.
pub const SOCK: Icon = Icon::line("Sock", "M9 3.5H16.5V12.3Q16.5 14.3 15 15.5L9.7 19.8Q7.5 21.3 5.6 19.4Q3.8 17.4 5.8 15.4L7.8 13.6Q9 12.5 9 11ZM9 7.2H16.5");
/// Sock, filled.
pub const SOCK_SOLID: Icon = Icon::layers("Sock, filled", &[Layer::solid("M9 3.5H16.5V12.3Q16.5 14.3 15 15.5L9.7 19.8Q7.5 21.3 5.6 19.4Q3.8 17.4 5.8 15.4L7.8 13.6Q9 12.5 9 11Z"), Layer::line("M9 3.5H16.5V12.3Q16.5 14.3 15 15.5L9.7 19.8Q7.5 21.3 5.6 19.4Q3.8 17.4 5.8 15.4L7.8 13.6Q9 12.5 9 11Z"), Layer::line("M9 7.2H16.5").width(1.8).cut()]);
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
/// Spades.
pub const SPADE: Icon = Icon::line("Spades", "M12 3.2C9.8 7 4 9.3 4 13.7C4 16.1 5.8 17.7 8 17.7Q9.7 17.7 11 16.7L10.2 19.4Q9.9 20.8 11.2 20.8H12.8Q14.1 20.8 13.8 19.4L13 16.7Q14.3 17.7 16 17.7C18.2 17.7 20 16.1 20 13.7C20 9.3 14.2 7 12 3.2Z");
/// Spades, filled.
pub const SPADE_SOLID: Icon = Icon::layers("Spades, filled", &[Layer::solid("M12 3.2C9.8 7 4 9.3 4 13.7C4 16.1 5.8 17.7 8 17.7Q9.7 17.7 11 16.7L10.2 19.4Q9.9 20.8 11.2 20.8H12.8Q14.1 20.8 13.8 19.4L13 16.7Q14.3 17.7 16 17.7C18.2 17.7 20 16.1 20 13.7C20 9.3 14.2 7 12 3.2Z"), Layer::line("M12 3.2C9.8 7 4 9.3 4 13.7C4 16.1 5.8 17.7 8 17.7Q9.7 17.7 11 16.7L10.2 19.4Q9.9 20.8 11.2 20.8H12.8Q14.1 20.8 13.8 19.4L13 16.7Q14.3 17.7 16 17.7C18.2 17.7 20 16.1 20 13.7C20 9.3 14.2 7 12 3.2Z")]);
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
pub const SPEAKER_OFF: Icon = Icon::layers("Volume, off", &[Layer::line("M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8ZM15.5 9Q17.5 12 15.5 15M18.3 6.5Q22 12 18.3 17.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Volume, filled.
pub const SPEAKER_SOLID: Icon = Icon::layers("Volume, filled", &[Layer::solid("M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8Z"), Layer::line("M3.5 10.8L3.5 13.2Q3.5 14.5 4.8 14.5L5.7 14.5Q7 14.5 8.02 15.31L10.98 17.69C11.57 18.15 12 17.94 12 17.2L12 6.8C12 6.06 11.57 5.85 10.98 6.31L8.02 8.69Q7 9.5 5.7 9.5L4.8 9.5Q3.5 9.5 3.5 10.8Z"), Layer::line("M15.5 9Q17.5 12 15.5 15M18.3 6.5Q22 12 18.3 17.5")]);
/// Sphere.
pub const SPHERE: Icon = Icon::line("Sphere", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3 12C3 14.2 7 16 12 16C17 16 21 14.2 21 12");
/// Sphere, filled.
pub const SPHERE_SOLID: Icon = Icon::layers("Sphere, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12C3 14.2 7 16 12 16C17 16 21 14.2 21 12").width(1.8).cut()]);
/// Spider.
pub const SPIDER: Icon = Icon::line("Spider", "M8.4 13A3.6 4.2 0 1 0 15.6 13A3.6 4.2 0 1 0 8.4 13ZM8.8 11.2L5.5 9.5L4 5.5M8.4 13.8L4.8 14.5L3 18M15.2 11.2L18.5 9.5L20 5.5M15.6 13.8L19.2 14.5L21 18M12 8.8V3");
/// Spider, filled.
pub const SPIDER_SOLID: Icon = Icon::layers("Spider, filled", &[Layer::solid("M8.4 13A3.6 4.2 0 1 0 15.6 13A3.6 4.2 0 1 0 8.4 13Z"), Layer::line("M8.4 13A3.6 4.2 0 1 0 15.6 13A3.6 4.2 0 1 0 8.4 13Z"), Layer::line("M8.8 11.2L5.5 9.5L4 5.5M8.4 13.8L4.8 14.5L3 18M15.2 11.2L18.5 9.5L20 5.5M15.6 13.8L19.2 14.5L21 18M12 8.8V3")]);
/// Split.
pub const SPLIT: Icon = Icon::line("Split", "M12 20.5V15.5Q12 12.5 9 10L4.5 5.5M12 15.5Q12 12.5 15 10L19.5 5.5M4.5 10V5.5H9M15 5.5H19.5V10");
/// Spoon.
pub const SPOON: Icon = Icon::line("Spoon", "M8.8 7.4A3.2 4.2 0 1 0 15.2 7.4A3.2 4.2 0 1 0 8.8 7.4ZM12 11.6V21");
/// Spoon, filled.
pub const SPOON_SOLID: Icon = Icon::layers("Spoon, filled", &[Layer::solid("M8.8 7.4A3.2 4.2 0 1 0 15.2 7.4A3.2 4.2 0 1 0 8.8 7.4Z"), Layer::line("M8.8 7.4A3.2 4.2 0 1 0 15.2 7.4A3.2 4.2 0 1 0 8.8 7.4Z"), Layer::line("M12 11.6V21")]);
/// Spray bottle.
pub const SPRAY_BOTTLE: Icon = Icon::line("Spray bottle", "M8.7 11H13.3Q15.5 12.3 15.5 15V19.2Q15.5 20.7 14 20.7H8Q6.5 20.7 6.5 19.2V15Q6.5 12.3 8.7 11ZM9.3 11V3.7H14L16 5.7M12.7 11V7.3H9.3M19.3 3.9H19.4M19.3 7.3H19.4");
/// Spray bottle, filled.
pub const SPRAY_BOTTLE_SOLID: Icon = Icon::layers("Spray bottle, filled", &[Layer::solid("M8.7 11H13.3Q15.5 12.3 15.5 15V19.2Q15.5 20.7 14 20.7H8Q6.5 20.7 6.5 19.2V15Q6.5 12.3 8.7 11Z"), Layer::line("M8.7 11H13.3Q15.5 12.3 15.5 15V19.2Q15.5 20.7 14 20.7H8Q6.5 20.7 6.5 19.2V15Q6.5 12.3 8.7 11Z"), Layer::line("M9.3 11V3.7H14L16 5.7M12.7 11V7.3H9.3M19.3 3.9H19.4M19.3 7.3H19.4")]);
/// Growing.
pub const SPROUT: Icon = Icon::line("Growing", "M11.95 13.1Q11.41 8.32 4.9 8.02Q4 8 4.05 8.9Q4.59 13.68 11.1 13.98Q12 14 11.95 13.1ZM12.05 10.1Q12.59 5.32 19.1 5.02Q20 5 19.95 5.9Q19.41 10.68 12.9 10.98Q12 11 12.05 10.1ZM12 11V20.5");
/// Growing, filled.
pub const SPROUT_SOLID: Icon = Icon::layers("Growing, filled", &[Layer::solid("M11.95 13.1Q11.41 8.32 4.9 8.02Q4 8 4.05 8.9Q4.59 13.68 11.1 13.98Q12 14 11.95 13.1ZM12.05 10.1Q12.59 5.32 19.1 5.02Q20 5 19.95 5.9Q19.41 10.68 12.9 10.98Q12 11 12.05 10.1Z"), Layer::line("M11.95 13.1Q11.41 8.32 4.9 8.02Q4 8 4.05 8.9Q4.59 13.68 11.1 13.98Q12 14 11.95 13.1ZM12.05 10.1Q12.59 5.32 19.1 5.02Q20 5 19.95 5.9Q19.41 10.68 12.9 10.98Q12 11 12.05 10.1Z"), Layer::line("M12 11V20.5")]);
/// Square.
pub const SQUARE: Icon = Icon::line("Square", "M6.5 4H17.5Q20 4 20 6.5V17.5Q20 20 17.5 20H6.5Q4 20 4 17.5V6.5Q4 4 6.5 4Z");
/// Almost equal in a square.
pub const SQUARE_ALMOST_EQUAL: Icon = Icon::layers("Almost equal in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M7.35 10.57Q9.71 8.28 12 9.95T16.65 9.33M7.35 14.67Q9.71 12.37 12 14.05T16.65 13.43")]);
/// Almost equal in a full square.
pub const SQUARE_ALMOST_EQUAL_SOLID: Icon = Icon::layers("Almost equal in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M7.35 10.57Q9.71 8.28 12 9.95T16.65 9.33M7.35 14.67Q9.71 12.37 12 14.05T16.65 13.43").cut()]);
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
/// Cent in a square.
pub const SQUARE_CENT: Icon = Icon::layers("Cent in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M14.91 9.52A3.72 3.72 0 1 0 14.91 14.48M12 6.61L12 17.39")]);
/// Cent in a full square.
pub const SQUARE_CENT_SOLID: Icon = Icon::layers("Cent in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M14.91 9.52A3.72 3.72 0 1 0 14.91 14.48M12 6.61L12 17.39").cut()]);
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
/// Dashed square.
pub const SQUARE_DASHED: Icon = Icon::line("Dashed square", "M3.7 8L3.7 6.7Q3.7 3.7 6.7 3.7L8 3.7M11.3 3.7L12.7 3.7M16 3.7L17.3 3.7Q20.3 3.7 20.3 6.7L20.3 8M20.3 11.3L20.3 12.7M20.3 16L20.3 17.3Q20.3 20.3 17.3 20.3L16 20.3M12.7 20.3L11.3 20.3M8 20.3L6.7 20.3Q3.7 20.3 3.7 17.3L3.7 16M3.7 12.7L3.7 11.3");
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
/// Greater than in a square.
pub const SQUARE_GREATER_THAN: Icon = Icon::layers("Greater than in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.28 7.66L15.72 12L8.28 16.34")]);
/// Greater than in a full square.
pub const SQUARE_GREATER_THAN_SOLID: Icon = Icon::layers("Greater than in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.28 7.66L15.72 12L8.28 16.34").cut()]);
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
/// Less than in a square.
pub const SQUARE_LESS_THAN: Icon = Icon::layers("Less than in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M15.72 7.66L8.28 12L15.72 16.34")]);
/// Less than in a full square.
pub const SQUARE_LESS_THAN_SOLID: Icon = Icon::layers("Less than in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M15.72 7.66L8.28 12L15.72 16.34").cut()]);
/// Link in a square.
pub const SQUARE_LINK: Icon = Icon::layers("Link in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M10.76 13.24A2.6 2.6 0 0 0 14.48 13.24L16.59 11.13A2.6 2.6 0 0 0 12.87 7.41L12 8.28M13.24 10.76A2.6 2.6 0 0 0 9.52 10.76L7.41 12.87A2.6 2.6 0 0 0 11.13 16.59L12 15.72")]);
/// Link in a full square.
pub const SQUARE_LINK_SOLID: Icon = Icon::layers("Link in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M10.76 13.24A2.6 2.6 0 0 0 14.48 13.24L16.59 11.13A2.6 2.6 0 0 0 12.87 7.41L12 8.28M13.24 10.76A2.6 2.6 0 0 0 9.52 10.76L7.41 12.87A2.6 2.6 0 0 0 11.13 16.59L12 15.72").cut()]);
/// Lira in a square.
pub const SQUARE_LIRA: Icon = Icon::layers("Lira in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M10.45 6.92L10.45 17.08Q15.72 16.77 15.72 12.31M8.16 11.57L13.86 8.9M8.16 14.29L13.86 11.63").width(1.5)]);
/// Lira in a full square.
pub const SQUARE_LIRA_SOLID: Icon = Icon::layers("Lira in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M10.45 6.92L10.45 17.08Q15.72 16.77 15.72 12.31M8.16 11.57L13.86 8.9M8.16 14.29L13.86 11.63").width(1.5).cut()]);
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
/// Not equal in a square.
pub const SQUARE_NOT_EQUAL: Icon = Icon::layers("Not equal in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M7.66 9.95L16.34 9.95M7.66 14.05L16.34 14.05M14.48 7.23L9.52 16.77")]);
/// Not equal in a full square.
pub const SQUARE_NOT_EQUAL_SOLID: Icon = Icon::layers("Not equal in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M7.66 9.95L16.34 9.95M7.66 14.05L16.34 14.05M14.48 7.23L9.52 16.77").cut()]);
/// Parking in a square.
pub const SQUARE_PARKING: Icon = Icon::layers("Parking in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M9.71 16.96L9.71 7.23L12.5 7.23A3.04 3.04 0 0 1 12.5 13.3L9.71 13.3")]);
/// Parking in a full square.
pub const SQUARE_PARKING_SOLID: Icon = Icon::layers("Parking in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M9.71 16.96L9.71 7.23L12.5 7.23A3.04 3.04 0 0 1 12.5 13.3L9.71 13.3").cut()]);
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
/// Plus or minus in a square.
pub const SQUARE_PLUS_MINUS: Icon = Icon::layers("Plus or minus in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M12 6.85L12 13.05M8.9 9.95L15.1 9.95M8.9 16.53L15.1 16.53")]);
/// Plus or minus in a full square.
pub const SQUARE_PLUS_MINUS_SOLID: Icon = Icon::layers("Plus or minus in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M12 6.85L12 13.05M8.9 9.95L15.1 9.95M8.9 16.53L15.1 16.53").cut()]);
/// Add in a full square.
pub const SQUARE_PLUS_SOLID: Icon = Icon::layers("Add in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M12 7.66L12 16.34M7.66 12L16.34 12").cut()]);
/// Pound in a square.
pub const SQUARE_POUND: Icon = Icon::layers("Pound in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M15 9.3Q14.4 7.38 12.48 7.38Q10.2 7.38 10.2 9.9L10.2 13.8Q10.2 15.6 8.7 16.5L15.3 16.5M8.4 12.3L13.2 12.3")]);
/// Pound in a full square.
pub const SQUARE_POUND_SOLID: Icon = Icon::layers("Pound in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M15 9.3Q14.4 7.38 12.48 7.38Q10.2 7.38 10.2 9.9L10.2 13.8Q10.2 15.6 8.7 16.5L15.3 16.5M8.4 12.3L13.2 12.3").cut()]);
/// Square root.
pub const SQUARE_ROOT: Icon = Icon::line("Square root", "M3 12.5H5.5L9 19.5L13 4.5H21");
/// Ruble in a square.
pub const SQUARE_RUBLE: Icon = Icon::layers("Ruble in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M10.14 17.27L10.14 6.92L12.93 6.92A2.91 2.91 0 0 1 12.93 12.74L8.28 12.74M8.28 15.1L12.93 15.1").width(1.5)]);
/// Ruble in a full square.
pub const SQUARE_RUBLE_SOLID: Icon = Icon::layers("Ruble in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M10.14 17.27L10.14 6.92L12.93 6.92A2.91 2.91 0 0 1 12.93 12.74L8.28 12.74M8.28 15.1L12.93 15.1").width(1.5).cut()]);
/// Rupee in a square.
pub const SQUARE_RUPEE: Icon = Icon::layers("Rupee in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.59 7.04L15.41 7.04M8.59 9.83L15.41 9.83M8.59 7.04L11.07 7.04A2.79 2.79 0 0 1 11.07 12.62L8.59 12.62L13.67 17.15").width(1.5)]);
/// Rupee in a full square.
pub const SQUARE_RUPEE_SOLID: Icon = Icon::layers("Rupee in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.59 7.04L15.41 7.04M8.59 9.83L15.41 9.83M8.59 7.04L11.07 7.04A2.79 2.79 0 0 1 11.07 12.62L8.59 12.62L13.67 17.15").width(1.5).cut()]);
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
/// Falling in a square.
pub const SQUARE_TREND_DOWN: Icon = Icon::layers("Falling in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M6.73 8.9L10.14 12.31L12.62 9.83L17.27 14.48M13.86 14.79L17.27 14.79L17.27 11.38")]);
/// Falling in a full square.
pub const SQUARE_TREND_DOWN_SOLID: Icon = Icon::layers("Falling in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M6.73 8.9L10.14 12.31L12.62 9.83L17.27 14.48M13.86 14.79L17.27 14.79L17.27 11.38").cut()]);
/// Rising in a square.
pub const SQUARE_TREND_UP: Icon = Icon::layers("Rising in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M6.73 15.1L10.14 11.69L12.62 14.17L17.27 9.52M13.86 9.21L17.27 9.21L17.27 12.62")]);
/// Rising in a full square.
pub const SQUARE_TREND_UP_SOLID: Icon = Icon::layers("Rising in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M6.73 15.1L10.14 11.69L12.62 14.17L17.27 9.52M13.86 9.21L17.27 9.21L17.27 12.62").cut()]);
/// Person in a square.
pub const SQUARE_USER: Icon = Icon::layers("Person in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::solid("M9.8 9.53C9.8 10.74 10.78 11.72 12 11.72C13.22 11.72 14.2 10.74 14.2 9.53C14.2 8.31 13.22 7.32 12 7.32C10.78 7.32 9.8 8.31 9.8 9.53ZM7.6 15.96C7.6 14.09 9.53 12.82 12 12.82C14.47 12.82 16.4 14.09 16.4 15.96Q16.4 16.84 15.52 16.84L8.48 16.84Q7.6 16.84 7.6 15.96Z")]);
/// Person in a full square.
pub const SQUARE_USER_SOLID: Icon = Icon::layers("Person in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::solid("M9.8 9.53C9.8 10.74 10.78 11.72 12 11.72C13.22 11.72 14.2 10.74 14.2 9.53C14.2 8.31 13.22 7.32 12 7.32C10.78 7.32 9.8 8.31 9.8 9.53ZM7.6 15.96C7.6 14.09 9.53 12.82 12 12.82C14.47 12.82 16.4 14.09 16.4 15.96Q16.4 16.84 15.52 16.84L8.48 16.84Q7.6 16.84 7.6 15.96Z").cut()]);
/// Won in a square.
pub const SQUARE_WON: Icon = Icon::layers("Won in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M6.85 7.66L9.4 16.34L12 9.21L14.6 16.34L17.15 7.66M6.73 11.81L17.27 11.81").width(1.5)]);
/// Won in a full square.
pub const SQUARE_WON_SOLID: Icon = Icon::layers("Won in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M6.85 7.66L9.4 16.34L12 9.21L14.6 16.34L17.15 7.66M6.73 11.81L17.27 11.81").width(1.5).cut()]);
/// Yen in a square.
pub const SQUARE_YEN: Icon = Icon::layers("Yen in a square", &[Layer::line("M6.7 3.5H17.3Q20.5 3.5 20.5 6.7V17.3Q20.5 20.5 17.3 20.5H6.7Q3.5 20.5 3.5 17.3V6.7Q3.5 3.5 6.7 3.5Z"), Layer::line("M8.4 7.5L12 12L15.6 7.5M12 12L12 16.8M9.3 12.3L14.7 12.3M9.3 14.52L14.7 14.52")]);
/// Yen in a full square.
pub const SQUARE_YEN_SOLID: Icon = Icon::layers("Yen in a full square", &[Layer::solid("M6.75 2.55H17.25Q21.45 2.55 21.45 6.75V17.25Q21.45 21.45 17.25 21.45H6.75Q2.55 21.45 2.55 17.25V6.75Q2.55 2.55 6.75 2.55Z"), Layer::line("M8.4 7.5L12 12L15.6 7.5M12 12L12 16.8M9.3 12.3L14.7 12.3M9.3 14.52L14.7 14.52").cut()]);
/// Stairs.
pub const STAIRS: Icon = Icon::line("Stairs", "M3.5 20H8V16H12V12H16V8H20.5");
/// Stamp.
pub const STAMP: Icon = Icon::line("Stamp", "M9.7 11.7C9.7 9.3 8.4 8.6 8.4 6.6A3.6 3.6 0 0 1 15.6 6.6C15.6 8.6 14.3 9.3 14.3 11.7H17Q19.5 11.7 19.5 14.2V16.3H4.5V14.2Q4.5 11.7 7 11.7ZM5.3 20H18.7");
/// Stamp, filled.
pub const STAMP_SOLID: Icon = Icon::layers("Stamp, filled", &[Layer::solid("M9.7 11.7C9.7 9.3 8.4 8.6 8.4 6.6A3.6 3.6 0 0 1 15.6 6.6C15.6 8.6 14.3 9.3 14.3 11.7H17Q19.5 11.7 19.5 14.2V16.3H4.5V14.2Q4.5 11.7 7 11.7Z"), Layer::line("M9.7 11.7C9.7 9.3 8.4 8.6 8.4 6.6A3.6 3.6 0 0 1 15.6 6.6C15.6 8.6 14.3 9.3 14.3 11.7H17Q19.5 11.7 19.5 14.2V16.3H4.5V14.2Q4.5 11.7 7 11.7Z"), Layer::line("M5.3 20H18.7")]);
/// Star.
pub const STAR: Icon = Icon::solid("Star", "M13.28 4.3L14.01 5.77Q15.29 8.37 18.16 8.79L19.78 9.02C21.46 9.27 21.79 10.28 20.58 11.46L19.4 12.61Q17.33 14.63 17.82 17.49L18.09 19.1C18.38 20.77 17.52 21.4 16.02 20.61L14.57 19.85Q12 18.5 9.43 19.85L7.98 20.61C6.48 21.4 5.62 20.77 5.91 19.1L6.18 17.49Q6.67 14.63 4.6 12.61L3.42 11.46C2.21 10.28 2.54 9.27 4.22 9.02L5.84 8.79Q8.71 8.37 9.99 5.77L10.72 4.3C11.47 2.78 12.53 2.78 13.28 4.3Z");
/// Star, half.
pub const STAR_HALF: Icon = Icon::layers("Star, half", &[Layer::solid("M13.15 5.07L13.81 6.39Q14.96 8.73 17.54 9.11L19 9.32C20.51 9.54 20.81 10.45 19.72 11.51L18.66 12.55Q16.8 14.37 17.24 16.94L17.48 18.39C17.74 19.89 16.97 20.46 15.62 19.75L14.31 19.07Q12 17.85 9.69 19.07L8.38 19.75C7.03 20.46 6.26 19.89 6.52 18.39L6.76 16.94Q7.2 14.37 5.34 12.55L4.28 11.51C3.19 10.45 3.49 9.54 5 9.32L6.46 9.11Q9.04 8.73 10.19 6.39L10.85 5.07C11.52 3.7 12.48 3.7 13.15 5.07Z"), Layer::solid("M12 2V22H22V2Z").cut(), Layer::line("M13.15 5.07L13.81 6.39Q14.96 8.73 17.54 9.11L19 9.32C20.51 9.54 20.81 10.45 19.72 11.51L18.66 12.55Q16.8 14.37 17.24 16.94L17.48 18.39C17.74 19.89 16.97 20.46 15.62 19.75L14.31 19.07Q12 17.85 9.69 19.07L8.38 19.75C7.03 20.46 6.26 19.89 6.52 18.39L6.76 16.94Q7.2 14.37 5.34 12.55L4.28 11.51C3.19 10.45 3.49 9.54 5 9.32L6.46 9.11Q9.04 8.73 10.19 6.39L10.85 5.07C11.52 3.7 12.48 3.7 13.15 5.07Z")]);
/// Star, outline.
pub const STAR_LINE: Icon = Icon::line("Star, outline", "M13.15 5.07L13.81 6.39Q14.96 8.73 17.54 9.11L19 9.32C20.51 9.54 20.81 10.45 19.72 11.51L18.66 12.55Q16.8 14.37 17.24 16.94L17.48 18.39C17.74 19.89 16.97 20.46 15.62 19.75L14.31 19.07Q12 17.85 9.69 19.07L8.38 19.75C7.03 20.46 6.26 19.89 6.52 18.39L6.76 16.94Q7.2 14.37 5.34 12.55L4.28 11.51C3.19 10.45 3.49 9.54 5 9.32L6.46 9.11Q9.04 8.73 10.19 6.39L10.85 5.07C11.52 3.7 12.48 3.7 13.15 5.07Z");
/// Star, off.
pub const STAR_OFF: Icon = Icon::layers("Star, off", &[Layer::solid("M13.28 4.3L14.01 5.77Q15.29 8.37 18.16 8.79L19.78 9.02C21.46 9.27 21.79 10.28 20.58 11.46L19.4 12.61Q17.33 14.63 17.82 17.49L18.09 19.1C18.38 20.77 17.52 21.4 16.02 20.61L14.57 19.85Q12 18.5 9.43 19.85L7.98 20.61C6.48 21.4 5.62 20.77 5.91 19.1L6.18 17.49Q6.67 14.63 4.6 12.61L3.42 11.46C2.21 10.28 2.54 9.27 4.22 9.02L5.84 8.79Q8.71 8.37 9.99 5.77L10.72 4.3C11.47 2.78 12.53 2.78 13.28 4.3Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Steering wheel.
pub const STEERING_WHEEL: Icon = Icon::line("Steering wheel", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM10 12.5A2 2 0 1 0 14 12.5A2 2 0 1 0 10 12.5ZM10 12.2Q6.5 11 3.2 10.8M14 12.2Q17.5 11 20.8 10.8M12 14.5V20.8");
/// Steering wheel, filled.
pub const STEERING_WHEEL_SOLID: Icon = Icon::layers("Steering wheel, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M10 12.5A2 2 0 1 0 14 12.5A2 2 0 1 0 10 12.5ZM10 12.2Q6.5 11 3.2 10.8M14 12.2Q17.5 11 20.8 10.8M12 14.5V20.8").width(1.8).cut()]);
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
/// Stove.
pub const STOVE: Icon = Icon::line("Stove", "M6.5 3.5H17.5Q20 3.5 20 6V18Q20 20.5 17.5 20.5H6.5Q4 20.5 4 18V6Q4 3.5 6.5 3.5ZM4 9H20M8 12.7H16V16.7H8ZM8 6.3H8.1M12 6.3H12.1M15.9 6.3H16");
/// Stove, filled.
pub const STOVE_SOLID: Icon = Icon::layers("Stove, filled", &[Layer::solid("M6.5 3.5H17.5Q20 3.5 20 6V18Q20 20.5 17.5 20.5H6.5Q4 20.5 4 18V6Q4 3.5 6.5 3.5Z"), Layer::line("M6.5 3.5H17.5Q20 3.5 20 6V18Q20 20.5 17.5 20.5H6.5Q4 20.5 4 18V6Q4 3.5 6.5 3.5Z"), Layer::line("M4 9H20M8 12.7H16V16.7H8ZM8 6.3H8.1M12 6.3H12.1M15.9 6.3H16").width(1.8).cut()]);
/// Strawberry.
pub const STRAWBERRY: Icon = Icon::line("Strawberry", "M12 8C9 5.9 4.6 7.3 4.6 11.3C4.6 15.5 8.8 20.8 12 20.8C15.2 20.8 19.4 15.5 19.4 11.3C19.4 7.3 15 5.9 12 8ZM8.7 11.8H8.8M15.2 11.8H15.3M12 15.7H12.1M12 7.4Q11.7 4.2 8.3 3.4M12 7.4Q12.3 4.2 15.7 3.4");
/// Strawberry, filled.
pub const STRAWBERRY_SOLID: Icon = Icon::layers("Strawberry, filled", &[Layer::solid("M12 8C9 5.9 4.6 7.3 4.6 11.3C4.6 15.5 8.8 20.8 12 20.8C15.2 20.8 19.4 15.5 19.4 11.3C19.4 7.3 15 5.9 12 8Z"), Layer::line("M12 8C9 5.9 4.6 7.3 4.6 11.3C4.6 15.5 8.8 20.8 12 20.8C15.2 20.8 19.4 15.5 19.4 11.3C19.4 7.3 15 5.9 12 8Z"), Layer::line("M8.7 11.8H8.8M15.2 11.8H15.3M12 15.7H12.1").width(1.8).cut(), Layer::line("M12 7.4Q11.7 4.2 8.3 3.4M12 7.4Q12.3 4.2 15.7 3.4")]);
/// Strikethrough.
pub const STRIKETHROUGH: Icon = Icon::line("Strikethrough", "M4 12H20M17 7.5Q16 4.3 12 4.3Q7 4.3 7 8Q7 10.5 10 12M7 16Q7.5 19.7 12.3 19.7Q17 19.7 17 16Q17 14 15.5 12.8");
/// Submarine.
pub const SUBMARINE: Icon = Icon::line("Submarine", "M7.2 10.5H16.8Q21 10.5 21 14.7V14.8Q21 19 16.8 19H7.2Q3 19 3 14.8V14.7Q3 10.5 7.2 10.5ZM7.6 14.7H7.7M12 14.7H12.1M16.3 14.7H16.4M9.5 10.5V7H14V10.5M12 7V3.7H14.7");
/// Submarine, filled.
pub const SUBMARINE_SOLID: Icon = Icon::layers("Submarine, filled", &[Layer::solid("M7.2 10.5H16.8Q21 10.5 21 14.7V14.8Q21 19 16.8 19H7.2Q3 19 3 14.8V14.7Q3 10.5 7.2 10.5Z"), Layer::line("M7.2 10.5H16.8Q21 10.5 21 14.7V14.8Q21 19 16.8 19H7.2Q3 19 3 14.8V14.7Q3 10.5 7.2 10.5Z"), Layer::line("M7.6 14.7H7.7M12 14.7H12.1M16.3 14.7H16.4").width(1.8).cut(), Layer::line("M9.5 10.5V7H14V10.5M12 7V3.7H14.7")]);
/// Subscript.
pub const SUBSCRIPT: Icon = Icon::line("Subscript", "M3.5 5L13 16M13 5L3.5 16M16.6 16.5Q16.6 14.7 18.5 14.7T20.4 16.5Q20.4 17.9 16.6 20.7L20.7 20.7");
/// Subtitles.
pub const SUBTITLES: Icon = Icon::line("Subtitles", "M5.5 5H18.5Q21 5 21 7.5V16.5Q21 19 18.5 19H5.5Q3 19 3 16.5V7.5Q3 5 5.5 5ZM6.7 11H9M12 11H17.3M6.7 15H12M15 15H17.3");
/// Subtitles, off.
pub const SUBTITLES_OFF: Icon = Icon::layers("Subtitles, off", &[Layer::line("M5.5 5H18.5Q21 5 21 7.5V16.5Q21 19 18.5 19H5.5Q3 19 3 16.5V7.5Q3 5 5.5 5ZM6.7 11H9M12 11H17.3M6.7 15H12M15 15H17.3"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Subtitles, filled.
pub const SUBTITLES_SOLID: Icon = Icon::layers("Subtitles, filled", &[Layer::solid("M5.5 5H18.5Q21 5 21 7.5V16.5Q21 19 18.5 19H5.5Q3 19 3 16.5V7.5Q3 5 5.5 5Z"), Layer::line("M5.5 5H18.5Q21 5 21 7.5V16.5Q21 19 18.5 19H5.5Q3 19 3 16.5V7.5Q3 5 5.5 5Z"), Layer::line("M6.7 11H9M12 11H17.3M6.7 15H12M15 15H17.3").width(1.8).cut()]);
/// Light.
pub const SUN: Icon = Icon::line("Light", "M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12ZM12 2.5V4.5M12 19.5V21.5M2.5 12H4.5M19.5 12H21.5M5.3 5.3L6.7 6.7M17.3 17.3L18.7 18.7M18.7 5.3L17.3 6.7M6.7 17.3L5.3 18.7");
/// Light, off.
pub const SUN_OFF: Icon = Icon::layers("Light, off", &[Layer::line("M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12ZM12 2.5V4.5M12 19.5V21.5M2.5 12H4.5M19.5 12H21.5M5.3 5.3L6.7 6.7M17.3 17.3L18.7 18.7M18.7 5.3L17.3 6.7M6.7 17.3L5.3 18.7"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Light, filled.
pub const SUN_SOLID: Icon = Icon::layers("Light, filled", &[Layer::solid("M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12Z"), Layer::line("M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12Z"), Layer::line("M12 2.5V4.5M12 19.5V21.5M2.5 12H4.5M19.5 12H21.5M5.3 5.3L6.7 6.7M17.3 17.3L18.7 18.7M18.7 5.3L17.3 6.7M6.7 17.3L5.3 18.7")]);
/// Sunglasses.
pub const SUNGLASSES: Icon = Icon::line("Sunglasses", "M3.2 10H10.3V12.3Q10.3 16 6.8 16T3.2 12.3ZM13.7 10H20.8V12.3Q20.8 16 17.2 16T13.7 12.3ZM10.3 10.3Q12 9.3 13.7 10.3M3.2 10L5.2 6.5M20.8 10L18.8 6.5");
/// Sunglasses, filled.
pub const SUNGLASSES_SOLID: Icon = Icon::layers("Sunglasses, filled", &[Layer::solid("M3.2 10H10.3V12.3Q10.3 16 6.8 16T3.2 12.3ZM13.7 10H20.8V12.3Q20.8 16 17.2 16T13.7 12.3Z"), Layer::line("M3.2 10H10.3V12.3Q10.3 16 6.8 16T3.2 12.3ZM13.7 10H20.8V12.3Q20.8 16 17.2 16T13.7 12.3Z"), Layer::line("M10.3 10.3Q12 9.3 13.7 10.3M3.2 10L5.2 6.5M20.8 10L18.8 6.5")]);
/// Sunrise.
pub const SUNRISE: Icon = Icon::line("Sunrise", "M3 19.5H21M6.5 16A5.5 5.5 0 0 1 17.5 16M12 3V8M9.5 5.5L12 3L14.5 5.5M4 10L5 11M20 10L19 11");
/// Sunset.
pub const SUNSET: Icon = Icon::line("Sunset", "M3 19.5H21M6.5 16A5.5 5.5 0 0 1 17.5 16M12 3V8M9.5 5.5L12 8L14.5 5.5M4 10L5 11M20 10L19 11");
/// Superscript.
pub const SUPERSCRIPT: Icon = Icon::line("Superscript", "M3.5 8L13 19M13 8L3.5 19M16.6 5Q16.6 3.2 18.5 3.2T20.4 5Q20.4 6.4 16.6 9.2H20.7");
/// Surprised.
pub const SURPRISED: Icon = Icon::line("Surprised", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM10.4 15.3A1.6 1.6 0 1 0 13.6 15.3A1.6 1.6 0 1 0 10.4 15.3ZM9 9.5H9.1M15 9.5H15.1");
/// Surprised, filled.
pub const SURPRISED_SOLID: Icon = Icon::layers("Surprised, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M10.4 15.3A1.6 1.6 0 1 0 13.6 15.3A1.6 1.6 0 1 0 10.4 15.3ZM9 9.5H9.1M15 9.5H15.1").width(1.8).cut()]);
/// Swap.
pub const SWAP: Icon = Icon::line("Swap", "M4 7.5H20M16.5 4L20 7.5L16.5 11M20 16.5H4M7.5 13L4 16.5L7.5 20");
/// Swimming.
pub const SWIMMING: Icon = Icon::line("Swimming", "M15.9 10.3A2.1 2.1 0 1 0 20.1 10.3A2.1 2.1 0 1 0 15.9 10.3ZM3 16.7Q5.2 14.9 7.5 16.7T12 16.7T16.5 16.7T21 16.7M3 20.7Q5.2 18.9 7.5 20.7T12 20.7T16.5 20.7T21 20.7M5.5 12.7L10.7 9L7.7 5.5H12.7L15.3 12.7");
/// Sword.
pub const SWORD: Icon = Icon::line("Sword", "M9.17 12L15.04 6.13L18.58 5.42L17.87 8.96L12 14.83ZM7.55 10.37L13.63 16.45M10.59 13.41L5.64 18.36");
/// Sword, filled.
pub const SWORD_SOLID: Icon = Icon::layers("Sword, filled", &[Layer::solid("M9.17 12L15.04 6.13L18.58 5.42L17.87 8.96L12 14.83Z"), Layer::line("M9.17 12L15.04 6.13L18.58 5.42L17.87 8.96L12 14.83Z"), Layer::line("M7.55 10.37L13.63 16.45M10.59 13.41L5.64 18.36")]);
/// Synchronize.
pub const SYNC: Icon = Icon::line("Synchronize", "M20 11A8 8 0 0 0 5.5 7.5L4 9.5M4 4.5V9.5H9M4 13A8 8 0 0 0 18.5 16.5L20 14.5M20 19.5V14.5H15");
/// Syringe.
pub const SYRINGE: Icon = Icon::line("Syringe", "M14.12 7.05L16.95 9.88Q17.66 10.59 16.95 11.29L11.65 16.6Q10.94 17.3 10.23 16.6L7.4 13.77Q6.7 13.06 7.4 12.35L12.71 7.05Q13.41 6.34 14.12 7.05ZM11.15 8.61L12.99 10.44M8.96 10.8L10.8 12.64M8.82 15.18L5.07 18.93M15.54 8.46L18.36 5.64M16.74 4.01L19.99 7.26");
/// Syringe, filled.
pub const SYRINGE_SOLID: Icon = Icon::layers("Syringe, filled", &[Layer::solid("M14.12 7.05L16.95 9.88Q17.66 10.59 16.95 11.29L11.65 16.6Q10.94 17.3 10.23 16.6L7.4 13.77Q6.7 13.06 7.4 12.35L12.71 7.05Q13.41 6.34 14.12 7.05Z"), Layer::line("M14.12 7.05L16.95 9.88Q17.66 10.59 16.95 11.29L11.65 16.6Q10.94 17.3 10.23 16.6L7.4 13.77Q6.7 13.06 7.4 12.35L12.71 7.05Q13.41 6.34 14.12 7.05Z"), Layer::line("M11.15 8.61L12.99 10.44M8.96 10.8L10.8 12.64").width(1.8).cut(), Layer::line("M8.82 15.18L5.07 18.93M15.54 8.46L18.36 5.64M16.74 4.01L19.99 7.26")]);
/// Table.
pub const TABLE: Icon = Icon::line("Table", "M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM3 9.5H21M3 14.5H21M9.5 9.5V19.5");
/// Table, problem.
pub const TABLE_ALERT: Icon = Icon::layers("Table, problem", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Table, fast.
pub const TABLE_BOLT: Icon = Icon::layers("Table, fast", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Table, done.
pub const TABLE_CHECK: Icon = Icon::layers("Table, done", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Table, later.
pub const TABLE_CLOCK: Icon = Icon::layers("Table, later", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Table, discard.
pub const TABLE_CLOSE: Icon = Icon::layers("Table, discard", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Table, download.
pub const TABLE_DOWNLOAD: Icon = Icon::layers("Table, download", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Table, edit.
pub const TABLE_EDIT: Icon = Icon::layers("Table, edit", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Table, settings.
pub const TABLE_GEAR: Icon = Icon::layers("Table, settings", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Table, help.
pub const TABLE_HELP: Icon = Icon::layers("Table, help", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Table, link.
pub const TABLE_LINK: Icon = Icon::layers("Table, link", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Table, locked.
pub const TABLE_LOCK: Icon = Icon::layers("Table, locked", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Table, remove.
pub const TABLE_MINUS: Icon = Icon::layers("Table, remove", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Table, add.
pub const TABLE_PLUS: Icon = Icon::layers("Table, add", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Table, refresh.
pub const TABLE_REFRESH: Icon = Icon::layers("Table, refresh", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Table, search.
pub const TABLE_SEARCH: Icon = Icon::layers("Table, search", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Table, share.
pub const TABLE_SHARE: Icon = Icon::layers("Table, share", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Table, filled.
pub const TABLE_SOLID: Icon = Icon::layers("Table, filled", &[Layer::solid("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5Z"), Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5Z"), Layer::line("M3 9.5H21M3 14.5H21M9.5 9.5V19.5").width(1.8).cut()]);
/// Table, smart.
pub const TABLE_SPARKLE: Icon = Icon::layers("Table, smart", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Table, upload.
pub const TABLE_UPLOAD: Icon = Icon::layers("Table, upload", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Table, person.
pub const TABLE_USER: Icon = Icon::layers("Table, person", &[Layer::line("M4.18 2.5L15.94 2.5Q17.62 2.5 17.62 4.18L17.62 13.42Q17.62 15.1 15.94 15.1L4.18 15.1Q2.5 15.1 2.5 13.42L2.5 4.18Q2.5 2.5 4.18 2.5ZM2.5 6.7L17.62 6.7M2.5 10.9L17.62 10.9M7.96 6.7L7.96 15.1"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Tablet.
pub const TABLET: Icon = Icon::line("Tablet", "M7.2 3H16.8Q19 3 19 5.2V18.8Q19 21 16.8 21H7.2Q5 21 5 18.8V5.2Q5 3 7.2 3ZM11 17.8H13");
/// Tablet, filled.
pub const TABLET_SOLID: Icon = Icon::layers("Tablet, filled", &[Layer::solid("M7.2 3H16.8Q19 3 19 5.2V18.8Q19 21 16.8 21H7.2Q5 21 5 18.8V5.2Q5 3 7.2 3Z"), Layer::line("M7.2 3H16.8Q19 3 19 5.2V18.8Q19 21 16.8 21H7.2Q5 21 5 18.8V5.2Q5 3 7.2 3Z"), Layer::line("M11 17.8H13").width(1.8).cut()]);
/// Tag.
pub const TAG: Icon = Icon::line("Tag", "M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1");
/// Tag, problem.
pub const TAG_ALERT: Icon = Icon::layers("Tag, problem", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Tag, fast.
pub const TAG_BOLT: Icon = Icon::layers("Tag, fast", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Tag, done.
pub const TAG_CHECK: Icon = Icon::layers("Tag, done", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Tag, later.
pub const TAG_CLOCK: Icon = Icon::layers("Tag, later", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Tag, discard.
pub const TAG_CLOSE: Icon = Icon::layers("Tag, discard", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Tag, download.
pub const TAG_DOWNLOAD: Icon = Icon::layers("Tag, download", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Tag, edit.
pub const TAG_EDIT: Icon = Icon::layers("Tag, edit", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Tag, settings.
pub const TAG_GEAR: Icon = Icon::layers("Tag, settings", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Tag, help.
pub const TAG_HELP: Icon = Icon::layers("Tag, help", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Tag, link.
pub const TAG_LINK: Icon = Icon::layers("Tag, link", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Tag, locked.
pub const TAG_LOCK: Icon = Icon::layers("Tag, locked", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Tag, remove.
pub const TAG_MINUS: Icon = Icon::layers("Tag, remove", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Tag, off.
pub const TAG_OFF: Icon = Icon::layers("Tag, off", &[Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5ZM8 8H8.1"), Layer::line("M20 4L4 20").width(4.5).cut(), Layer::line("M20 4L4 20")]);
/// Tag, add.
pub const TAG_PLUS: Icon = Icon::layers("Tag, add", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Tag, refresh.
pub const TAG_REFRESH: Icon = Icon::layers("Tag, refresh", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Tag, search.
pub const TAG_SEARCH: Icon = Icon::layers("Tag, search", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Tag, share.
pub const TAG_SHARE: Icon = Icon::layers("Tag, share", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Tag, filled.
pub const TAG_SOLID: Icon = Icon::layers("Tag, filled", &[Layer::solid("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5Z"), Layer::line("M3.5 5.5Q3.5 3.5 5.5 3.5H11.5L20 12Q21.3 13.3 20 14.6L14.6 20Q13.3 21.3 12 20L3.5 11.5Z"), Layer::line("M8 8H8.1").width(1.8).cut()]);
/// Tag, smart.
pub const TAG_SPARKLE: Icon = Icon::layers("Tag, smart", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Tag, upload.
pub const TAG_UPLOAD: Icon = Icon::layers("Tag, upload", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Tag, person.
pub const TAG_USER: Icon = Icon::layers("Tag, person", &[Layer::line("M2.5 4.18Q2.5 2.5 4.18 2.5L9.22 2.5L16.36 9.64Q17.45 10.73 16.36 11.82L11.82 16.36Q10.73 17.45 9.64 16.36L2.5 9.22ZM6.28 6.28L6.36 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Target.
pub const TARGET: Icon = Icon::line("Target", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM7 12A5 5 0 1 0 17 12A5 5 0 1 0 7 12ZM12 12H12.1");
/// Taxi.
pub const TAXI: Icon = Icon::line("Taxi", "M3 14.7Q3 13.2 4.2 12.5L4.96 12.15Q5.5 11.9 5.72 11.34L7 8Q7.6 6.7 9 6.7L15 6.7Q16.4 6.7 17 8L18.28 11.34Q18.5 11.9 19.04 12.15L19.8 12.5Q21 13.2 21 14.7L21 17.6Q21 18.2 20.4 18.2L3.6 18.2Q3 18.2 3 17.6L3 14.7ZM7 15.2H7.1M16.9 15.2H17M6 11.9H18M5.5 18.2V20.4M18.5 18.2V20.4M10 6.7V3.7H14V6.7");
/// Taxi, filled.
pub const TAXI_SOLID: Icon = Icon::layers("Taxi, filled", &[Layer::solid("M3 14.7Q3 13.2 4.2 12.5L4.96 12.15Q5.5 11.9 5.72 11.34L7 8Q7.6 6.7 9 6.7L15 6.7Q16.4 6.7 17 8L18.28 11.34Q18.5 11.9 19.04 12.15L19.8 12.5Q21 13.2 21 14.7L21 17.6Q21 18.2 20.4 18.2L3.6 18.2Q3 18.2 3 17.6L3 14.7Z"), Layer::line("M3 14.7Q3 13.2 4.2 12.5L4.96 12.15Q5.5 11.9 5.72 11.34L7 8Q7.6 6.7 9 6.7L15 6.7Q16.4 6.7 17 8L18.28 11.34Q18.5 11.9 19.04 12.15L19.8 12.5Q21 13.2 21 14.7L21 17.6Q21 18.2 20.4 18.2L3.6 18.2Q3 18.2 3 17.6L3 14.7Z"), Layer::line("M7 15.2H7.1M16.9 15.2H17M6 11.9H18").width(1.8).cut(), Layer::line("M5.5 18.2V20.4M18.5 18.2V20.4M10 6.7V3.7H14V6.7")]);
/// People.
pub const TEAM: Icon = Icon::solid("People", "M5 8A3.6 3.6 0 1 0 12.2 8A3.6 3.6 0 1 0 5 8ZM1.8 18.6Q1.8 13.6 8.6 13.6T15.4 18.6Q15.4 20 14 20H3.2Q1.8 20 1.8 18.6ZM14 11.2A3.4 3.4 0 1 0 14 4.8A5.6 5.6 0 0 1 14 11.2ZM17.4 20H20.8Q22.2 20 22.2 18.6Q22.2 14 16 13.6Q17.6 15.4 17.6 18.4Q17.6 19.3 17.4 20Z");
/// Teapot.
pub const TEAPOT: Icon = Icon::line("Teapot", "M6.5 10H17.5C18.3 14 17.5 17 15.5 19.8H8.5C6.5 17 5.7 14 6.5 10ZM6.2 14.5L3 11M17.8 11.5H19Q21 11.5 21 13.4Q21 16 17 16.5M8.3 10Q8.7 6.8 12 6.8T15.7 10M12 6.8V4.3");
/// Teapot, filled.
pub const TEAPOT_SOLID: Icon = Icon::layers("Teapot, filled", &[Layer::solid("M6.5 10H17.5C18.3 14 17.5 17 15.5 19.8H8.5C6.5 17 5.7 14 6.5 10Z"), Layer::line("M6.5 10H17.5C18.3 14 17.5 17 15.5 19.8H8.5C6.5 17 5.7 14 6.5 10Z"), Layer::line("M6.2 14.5L3 11M17.8 11.5H19Q21 11.5 21 13.4Q21 16 17 16.5M8.3 10Q8.7 6.8 12 6.8T15.7 10M12 6.8V4.3")]);
/// Television.
pub const TELEVISION: Icon = Icon::line("Television", "M5.2 6.5H18.8Q21 6.5 21 8.7V16.3Q21 18.5 18.8 18.5H5.2Q3 18.5 3 16.3V8.7Q3 6.5 5.2 6.5ZM8 2.8L12 6.5L16 2.8M7.5 21.2H16.5");
/// Television, filled.
pub const TELEVISION_SOLID: Icon = Icon::layers("Television, filled", &[Layer::solid("M5.2 6.5H18.8Q21 6.5 21 8.7V16.3Q21 18.5 18.8 18.5H5.2Q3 18.5 3 16.3V8.7Q3 6.5 5.2 6.5Z"), Layer::line("M5.2 6.5H18.8Q21 6.5 21 8.7V16.3Q21 18.5 18.8 18.5H5.2Q3 18.5 3 16.3V8.7Q3 6.5 5.2 6.5Z"), Layer::line("M8 2.8L12 6.5L16 2.8M7.5 21.2H16.5")]);
/// Temple.
pub const TEMPLE: Icon = Icon::line("Temple", "M11.61 5.25Q12 4.8 12.39 5.25L16.04 9.5Q16.3 9.8 16.7 9.8L17.4 9.8Q18 9.8 18.3 10.32L20.4 13.98Q20.7 14.5 20.1 14.5L18.7 14.5Q18.5 14.5 18.5 14.7L18.5 19.7Q18.5 20.5 17.7 20.5L6.3 20.5Q5.5 20.5 5.5 19.7L5.5 14.7Q5.5 14.5 5.3 14.5L3.9 14.5Q3.3 14.5 3.6 13.98L5.7 10.32Q6 9.8 6.6 9.8L7.3 9.8Q7.7 9.8 7.96 9.5ZM7.7 9.8H16.3M5.5 14.5H18.5M10 20.5V17.7H14V20.5M12 5V2.8");
/// Temple, filled.
pub const TEMPLE_SOLID: Icon = Icon::layers("Temple, filled", &[Layer::solid("M11.61 5.25Q12 4.8 12.39 5.25L16.04 9.5Q16.3 9.8 16.7 9.8L17.4 9.8Q18 9.8 18.3 10.32L20.4 13.98Q20.7 14.5 20.1 14.5L18.7 14.5Q18.5 14.5 18.5 14.7L18.5 19.7Q18.5 20.5 17.7 20.5L6.3 20.5Q5.5 20.5 5.5 19.7L5.5 14.7Q5.5 14.5 5.3 14.5L3.9 14.5Q3.3 14.5 3.6 13.98L5.7 10.32Q6 9.8 6.6 9.8L7.3 9.8Q7.7 9.8 7.96 9.5Z"), Layer::line("M11.61 5.25Q12 4.8 12.39 5.25L16.04 9.5Q16.3 9.8 16.7 9.8L17.4 9.8Q18 9.8 18.3 10.32L20.4 13.98Q20.7 14.5 20.1 14.5L18.7 14.5Q18.5 14.5 18.5 14.7L18.5 19.7Q18.5 20.5 17.7 20.5L6.3 20.5Q5.5 20.5 5.5 19.7L5.5 14.7Q5.5 14.5 5.3 14.5L3.9 14.5Q3.3 14.5 3.6 13.98L5.7 10.32Q6 9.8 6.6 9.8L7.3 9.8Q7.7 9.8 7.96 9.5Z"), Layer::line("M7.7 9.8H16.3M5.5 14.5H18.5M10 20.5V17.7H14V20.5").width(1.8).cut(), Layer::line("M12 5V2.8")]);
/// Tennis ball.
pub const TENNIS_BALL: Icon = Icon::line("Tennis ball", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM3.2 10.5C7.5 10.5 10.5 7.5 10.5 3.2M13.5 20.8C13.5 16.5 16.5 13.5 20.8 13.5");
/// Tennis ball, filled.
pub const TENNIS_BALL_SOLID: Icon = Icon::layers("Tennis ball, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3.2 10.5C7.5 10.5 10.5 7.5 10.5 3.2M13.5 20.8C13.5 16.5 16.5 13.5 20.8 13.5").width(1.8).cut()]);
/// Camping.
pub const TENT: Icon = Icon::line("Camping", "M12.67 5.11L20.63 18.39C21.07 19.11 20.85 19.5 20 19.5L4 19.5C3.15 19.5 2.93 19.11 3.37 18.39L11.33 5.11C11.79 4.36 12.21 4.36 12.67 5.11ZM8.5 19.5L12 13L15.5 19.5");
/// Camping, filled.
pub const TENT_SOLID: Icon = Icon::layers("Camping, filled", &[Layer::solid("M12.67 5.11L20.63 18.39C21.07 19.11 20.85 19.5 20 19.5L4 19.5C3.15 19.5 2.93 19.11 3.37 18.39L11.33 5.11C11.79 4.36 12.21 4.36 12.67 5.11Z"), Layer::line("M12.67 5.11L20.63 18.39C21.07 19.11 20.85 19.5 20 19.5L4 19.5C3.15 19.5 2.93 19.11 3.37 18.39L11.33 5.11C11.79 4.36 12.21 4.36 12.67 5.11Z"), Layer::line("M8.5 19.5L12 13L15.5 19.5").width(1.8).cut()]);
/// Terminal.
pub const TERMINAL: Icon = Icon::line("Terminal", "M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5ZM7 9L10 12L7 15M12.5 15H16.5");
/// Terminal, filled.
pub const TERMINAL_SOLID: Icon = Icon::layers("Terminal, filled", &[Layer::solid("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5Z"), Layer::line("M5 4.5H19Q21 4.5 21 6.5V17.5Q21 19.5 19 19.5H5Q3 19.5 3 17.5V6.5Q3 4.5 5 4.5Z"), Layer::line("M7 9L10 12L7 15M12.5 15H16.5").width(1.8).cut()]);
/// Test tube.
pub const TEST_TUBE: Icon = Icon::line("Test tube", "M14.42 3.32L6.39 14.78Q4.55 17.41 7.01 19.13Q9.47 20.85 11.3 18.23L19.33 6.76ZM9.83 9.87L14.74 13.31M13.03 2.34L20.73 7.73");
/// Test tube, filled.
pub const TEST_TUBE_SOLID: Icon = Icon::layers("Test tube, filled", &[Layer::solid("M14.42 3.32L6.39 14.78Q4.55 17.41 7.01 19.13Q9.47 20.85 11.3 18.23L19.33 6.76Z"), Layer::line("M14.42 3.32L6.39 14.78Q4.55 17.41 7.01 19.13Q9.47 20.85 11.3 18.23L19.33 6.76Z"), Layer::line("M9.83 9.87L14.74 13.31").width(1.8).cut(), Layer::line("M13.03 2.34L20.73 7.73")]);
/// Text.
pub const TEXT: Icon = Icon::line("Text", "M5 7.5V5H19V7.5M12 5V19.5M9 19.5H15");
/// Text cursor.
pub const TEXT_CURSOR: Icon = Icon::line("Text cursor", "M8.3 3.7Q12 3.7 12 7.2V16.8Q12 20.3 8.3 20.3M15.7 3.7Q12 3.7 12 7.2M12 16.8Q12 20.3 15.7 20.3M9.8 12H14.2");
/// Text size.
pub const TEXT_SIZE: Icon = Icon::line("Text size", "M3 7V5H15V7M9 5V19M7 19H11M14.5 13.5V12H21.5V13.5M18 12V19");
/// Temperature.
pub const THERMOMETER: Icon = Icon::line("Temperature", "M9.3 14V5.5A2.7 2.7 0 0 1 14.7 5.5V14A4.5 4.5 0 1 1 9.3 14ZM12 9V17.5");
/// Temperature, filled.
pub const THERMOMETER_SOLID: Icon = Icon::layers("Temperature, filled", &[Layer::solid("M9.3 14V5.5A2.7 2.7 0 0 1 14.7 5.5V14A4.5 4.5 0 1 1 9.3 14Z"), Layer::line("M9.3 14V5.5A2.7 2.7 0 0 1 14.7 5.5V14A4.5 4.5 0 1 1 9.3 14Z"), Layer::line("M12 9V17.5").width(1.8).cut()]);
/// Theta.
pub const THETA: Icon = Icon::line("Theta", "M6 12A6 8.8 0 1 0 18 12A6 8.8 0 1 0 6 12ZM6 12H18");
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
/// Tie.
pub const TIE: Icon = Icon::line("Tie", "M9.3 3.3H14.7L13.6 7.7L16.3 17L12 20.8L7.7 17L10.4 7.7ZM10.4 7.7H13.6");
/// Tie, filled.
pub const TIE_SOLID: Icon = Icon::layers("Tie, filled", &[Layer::solid("M9.3 3.3H14.7L13.6 7.7L16.3 17L12 20.8L7.7 17L10.4 7.7Z"), Layer::line("M9.3 3.3H14.7L13.6 7.7L16.3 17L12 20.8L7.7 17L10.4 7.7Z"), Layer::line("M10.4 7.7H13.6").width(1.8).cut()]);
/// Timer.
pub const TIMER: Icon = Icon::line("Timer", "M4.5 13.5A7.5 7.5 0 1 0 19.5 13.5A7.5 7.5 0 1 0 4.5 13.5ZM12 9.5V13.5M9.5 2.8H14.5M18.5 7L20 5.5");
/// Timer, filled.
pub const TIMER_SOLID: Icon = Icon::layers("Timer, filled", &[Layer::solid("M4.5 13.5A7.5 7.5 0 1 0 19.5 13.5A7.5 7.5 0 1 0 4.5 13.5Z"), Layer::line("M4.5 13.5A7.5 7.5 0 1 0 19.5 13.5A7.5 7.5 0 1 0 4.5 13.5Z"), Layer::line("M12 9.5V13.5").width(1.8).cut(), Layer::line("M9.5 2.8H14.5M18.5 7L20 5.5")]);
/// Toaster.
pub const TOASTER: Icon = Icon::line("Toaster", "M6.5 10H17.5Q20 10 20 12.5V16Q20 18.5 17.5 18.5H6.5Q4 18.5 4 16V12.5Q4 10 6.5 10ZM8 14.2H12M7.5 10V6.8Q7.5 4.3 10 4.3H14Q16.5 4.3 16.5 6.8V10M7 18.5V20.5M17 18.5V20.5");
/// Toaster, filled.
pub const TOASTER_SOLID: Icon = Icon::layers("Toaster, filled", &[Layer::solid("M6.5 10H17.5Q20 10 20 12.5V16Q20 18.5 17.5 18.5H6.5Q4 18.5 4 16V12.5Q4 10 6.5 10Z"), Layer::line("M6.5 10H17.5Q20 10 20 12.5V16Q20 18.5 17.5 18.5H6.5Q4 18.5 4 16V12.5Q4 10 6.5 10Z"), Layer::line("M8 14.2H12").width(1.8).cut(), Layer::line("M7.5 10V6.8Q7.5 4.3 10 4.3H14Q16.5 4.3 16.5 6.8V10M7 18.5V20.5M17 18.5V20.5")]);
/// Switch.
pub const TOGGLE: Icon = Icon::line("Switch", "M8 6.5H16Q21.5 6.5 21.5 12V12Q21.5 17.5 16 17.5H8Q2.5 17.5 2.5 12V12Q2.5 6.5 8 6.5ZM13.8 12A2.2 2.2 0 1 0 18.2 12A2.2 2.2 0 1 0 13.8 12Z");
/// Switch, filled.
pub const TOGGLE_SOLID: Icon = Icon::layers("Switch, filled", &[Layer::solid("M8 6.5H16Q21.5 6.5 21.5 12V12Q21.5 17.5 16 17.5H8Q2.5 17.5 2.5 12V12Q2.5 6.5 8 6.5Z"), Layer::line("M8 6.5H16Q21.5 6.5 21.5 12V12Q21.5 17.5 16 17.5H8Q2.5 17.5 2.5 12V12Q2.5 6.5 8 6.5Z"), Layer::line("M13.8 12A2.2 2.2 0 1 0 18.2 12A2.2 2.2 0 1 0 13.8 12Z").width(1.8).cut()]);
/// Toilet.
pub const TOILET: Icon = Icon::line("Toilet", "M6 3.3H9Q10 3.3 10 4.3V11Q10 12 9 12H6Q5 12 5 11V4.3Q5 3.3 6 3.3ZM5 12H19.5C19.5 15.5 17.2 17.2 14.6 17.6L15.2 20.7H8L8.5 17.6C6.3 16.7 5 14.8 5 12ZM5 12H19.5");
/// Toilet, filled.
pub const TOILET_SOLID: Icon = Icon::layers("Toilet, filled", &[Layer::solid("M6 3.3H9Q10 3.3 10 4.3V11Q10 12 9 12H6Q5 12 5 11V4.3Q5 3.3 6 3.3ZM5 12H19.5C19.5 15.5 17.2 17.2 14.6 17.6L15.2 20.7H8L8.5 17.6C6.3 16.7 5 14.8 5 12Z"), Layer::line("M6 3.3H9Q10 3.3 10 4.3V11Q10 12 9 12H6Q5 12 5 11V4.3Q5 3.3 6 3.3ZM5 12H19.5C19.5 15.5 17.2 17.2 14.6 17.6L15.2 20.7H8L8.5 17.6C6.3 16.7 5 14.8 5 12Z"), Layer::line("M5 12H19.5").width(1.8).cut()]);
/// Tongue out.
pub const TONGUE: Icon = Icon::line("Tongue out", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM9 9.5H9.1M14.9 9.5H15M8 13.5H16M12.5 13.5V15.7A1.6 1.6 0 0 0 15.7 15.7V13.5");
/// Tongue out, filled.
pub const TONGUE_SOLID: Icon = Icon::layers("Tongue out, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M9 9.5H9.1M14.9 9.5H15M8 13.5H16M12.5 13.5V15.7A1.6 1.6 0 0 0 15.7 15.7V13.5").width(1.8).cut()]);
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
/// Traffic cone.
pub const TRAFFIC_CONE: Icon = Icon::line("Traffic cone", "M10.6 4.3Q11 3.2 12 3.2T13.4 4.3L18.3 20H5.7ZM8.9 9.5H15.1M7.3 14.7H16.7M3.3 20H20.7");
/// Traffic cone, filled.
pub const TRAFFIC_CONE_SOLID: Icon = Icon::layers("Traffic cone, filled", &[Layer::solid("M10.6 4.3Q11 3.2 12 3.2T13.4 4.3L18.3 20H5.7Z"), Layer::line("M10.6 4.3Q11 3.2 12 3.2T13.4 4.3L18.3 20H5.7Z"), Layer::line("M8.9 9.5H15.1M7.3 14.7H16.7").width(1.8).cut(), Layer::line("M3.3 20H20.7")]);
/// Traffic light.
pub const TRAFFIC_LIGHT: Icon = Icon::line("Traffic light", "M10 2.8H14Q17 2.8 17 5.8V18.2Q17 21.2 14 21.2H10Q7 21.2 7 18.2V5.8Q7 2.8 10 2.8ZM12 7H12.1M12 12H12.1M12 17H12.1");
/// Traffic light, filled.
pub const TRAFFIC_LIGHT_SOLID: Icon = Icon::layers("Traffic light, filled", &[Layer::solid("M10 2.8H14Q17 2.8 17 5.8V18.2Q17 21.2 14 21.2H10Q7 21.2 7 18.2V5.8Q7 2.8 10 2.8Z"), Layer::line("M10 2.8H14Q17 2.8 17 5.8V18.2Q17 21.2 14 21.2H10Q7 21.2 7 18.2V5.8Q7 2.8 10 2.8Z"), Layer::line("M12 7H12.1M12 12H12.1M12 17H12.1").width(1.8).cut()]);
/// Train.
pub const TRAIN: Icon = Icon::line("Train", "M8.5 3H15.5Q18.5 3 18.5 6V14Q18.5 17 15.5 17H8.5Q5.5 17 5.5 14V6Q5.5 3 8.5 3ZM5.5 10.3H18.5M9 13.8H9.1M15 13.8H15.1M9 17L6.5 21M15 17L17.5 21");
/// Train, filled.
pub const TRAIN_SOLID: Icon = Icon::layers("Train, filled", &[Layer::solid("M8.5 3H15.5Q18.5 3 18.5 6V14Q18.5 17 15.5 17H8.5Q5.5 17 5.5 14V6Q5.5 3 8.5 3Z"), Layer::line("M8.5 3H15.5Q18.5 3 18.5 6V14Q18.5 17 15.5 17H8.5Q5.5 17 5.5 14V6Q5.5 3 8.5 3Z"), Layer::line("M5.5 10.3H18.5M9 13.8H9.1M15 13.8H15.1").width(1.8).cut(), Layer::line("M9 17L6.5 21M15 17L17.5 21")]);
/// Tram.
pub const TRAM: Icon = Icon::line("Tram", "M8 6.2H16Q18.5 6.2 18.5 8.7V15.3Q18.5 17.8 16 17.8H8Q5.5 17.8 5.5 15.3V8.7Q5.5 6.2 8 6.2ZM5.5 12.2H18.5M9 15H9.1M14.9 15H15M8.5 3H15.5M12 3V6.2M8.7 17.8L7 21M15.3 17.8L17 21");
/// Tram, filled.
pub const TRAM_SOLID: Icon = Icon::layers("Tram, filled", &[Layer::solid("M8 6.2H16Q18.5 6.2 18.5 8.7V15.3Q18.5 17.8 16 17.8H8Q5.5 17.8 5.5 15.3V8.7Q5.5 6.2 8 6.2Z"), Layer::line("M8 6.2H16Q18.5 6.2 18.5 8.7V15.3Q18.5 17.8 16 17.8H8Q5.5 17.8 5.5 15.3V8.7Q5.5 6.2 8 6.2Z"), Layer::line("M5.5 12.2H18.5M9 15H9.1M14.9 15H15").width(1.8).cut(), Layer::line("M8.5 3H15.5M12 3V6.2M8.7 17.8L7 21M15.3 17.8L17 21")]);
/// Translate.
pub const TRANSLATE: Icon = Icon::line("Translate", "M3 6H13M8 3.5V6M11 6Q9.5 12 3.5 14.5M5.5 8.5Q7.5 12.5 11.5 14M12.5 20.5L16.5 11L20.5 20.5M13.8 17.5H19.2");
/// Trapezoid.
pub const TRAPEZOID: Icon = Icon::line("Trapezoid", "M6.92 7.1Q7.5 5.5 9.2 5.5L14.8 5.5Q16.5 5.5 17.08 7.1L20.62 16.9Q21.2 18.5 19.5 18.5L4.5 18.5Q2.8 18.5 3.38 16.9Z");
/// Trapezoid, filled.
pub const TRAPEZOID_SOLID: Icon = Icon::layers("Trapezoid, filled", &[Layer::solid("M6.92 7.1Q7.5 5.5 9.2 5.5L14.8 5.5Q16.5 5.5 17.08 7.1L20.62 16.9Q21.2 18.5 19.5 18.5L4.5 18.5Q2.8 18.5 3.38 16.9Z"), Layer::line("M6.92 7.1Q7.5 5.5 9.2 5.5L14.8 5.5Q16.5 5.5 17.08 7.1L20.62 16.9Q21.2 18.5 19.5 18.5L4.5 18.5Q2.8 18.5 3.38 16.9Z")]);
/// Delete.
pub const TRASH: Icon = Icon::line("Delete", "M4 6.5H20M9 6.5V5Q9 3.5 10.5 3.5H13.5Q15 3.5 15 5V6.5M6 6.5L6.9 19Q7 20.5 8.5 20.5H15.5Q17 20.5 17.1 19L18 6.5M10 10.5V16.5M14 10.5V16.5");
/// Delete, filled.
pub const TRASH_SOLID: Icon = Icon::layers("Delete, filled", &[Layer::solid("M6 6.5L6.9 19Q7 20.5 8.5 20.5H15.5Q17 20.5 17.1 19L18 6.5"), Layer::line("M6 6.5L6.9 19Q7 20.5 8.5 20.5H15.5Q17 20.5 17.1 19L18 6.5"), Layer::line("M10 10.5V16.5M14 10.5V16.5").width(1.8).cut(), Layer::line("M4 6.5H20M9 6.5V5Q9 3.5 10.5 3.5H13.5Q15 3.5 15 5V6.5")]);
/// Treasure chest.
pub const TREASURE_CHEST: Icon = Icon::line("Treasure chest", "M3.3 11Q3.3 5.5 8.3 5.5H15.7Q20.7 5.5 20.7 11V18Q20.7 19.5 19.2 19.5H4.8Q3.3 19.5 3.3 18ZM3.3 12H10M14 12H20.7M11 10.2H13Q14 10.2 14 11.2V13.8Q14 14.8 13 14.8H11Q10 14.8 10 13.8V11.2Q10 10.2 11 10.2Z");
/// Treasure chest, filled.
pub const TREASURE_CHEST_SOLID: Icon = Icon::layers("Treasure chest, filled", &[Layer::solid("M3.3 11Q3.3 5.5 8.3 5.5H15.7Q20.7 5.5 20.7 11V18Q20.7 19.5 19.2 19.5H4.8Q3.3 19.5 3.3 18Z"), Layer::line("M3.3 11Q3.3 5.5 8.3 5.5H15.7Q20.7 5.5 20.7 11V18Q20.7 19.5 19.2 19.5H4.8Q3.3 19.5 3.3 18Z"), Layer::line("M3.3 12H10M14 12H20.7M11 10.2H13Q14 10.2 14 11.2V13.8Q14 14.8 13 14.8H11Q10 14.8 10 13.8V11.2Q10 10.2 11 10.2Z").width(1.8).cut()]);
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
/// Tripod.
pub const TRIPOD: Icon = Icon::line("Tripod", "M8.2 3.3H15.8Q17.5 3.3 17.5 5V8.6Q17.5 10.3 15.8 10.3H8.2Q6.5 10.3 6.5 8.6V5Q6.5 3.3 8.2 3.3ZM11 6.8A1 1 0 1 0 13 6.8A1 1 0 1 0 11 6.8ZM12 10.3V20.7M12 13L7 20.7M12 13L17 20.7");
/// Tripod, filled.
pub const TRIPOD_SOLID: Icon = Icon::layers("Tripod, filled", &[Layer::solid("M8.2 3.3H15.8Q17.5 3.3 17.5 5V8.6Q17.5 10.3 15.8 10.3H8.2Q6.5 10.3 6.5 8.6V5Q6.5 3.3 8.2 3.3Z"), Layer::line("M8.2 3.3H15.8Q17.5 3.3 17.5 5V8.6Q17.5 10.3 15.8 10.3H8.2Q6.5 10.3 6.5 8.6V5Q6.5 3.3 8.2 3.3Z"), Layer::solid("M11 6.8A1 1 0 1 0 13 6.8A1 1 0 1 0 11 6.8Z").cut(), Layer::line("M12 10.3V20.7M12 13L7 20.7M12 13L17 20.7")]);
/// Trophy.
pub const TROPHY: Icon = Icon::line("Trophy", "M7.8 3.5L16.2 3.5Q17 3.5 17 4.3L17 9.5C17 12.26 14.76 14.5 12 14.5C9.24 14.5 7 12.26 7 9.5L7 4.3Q7 3.5 7.8 3.5ZM7 5.5H3.5V7Q3.5 10.5 7.3 11M17 5.5H20.5V7Q20.5 10.5 16.7 11M12 14.5V18M9.5 20.5Q9.5 18 12 18T14.5 20.5M8 20.5H16");
/// Trophy, filled.
pub const TROPHY_SOLID: Icon = Icon::layers("Trophy, filled", &[Layer::solid("M7.8 3.5L16.2 3.5Q17 3.5 17 4.3L17 9.5C17 12.26 14.76 14.5 12 14.5C9.24 14.5 7 12.26 7 9.5L7 4.3Q7 3.5 7.8 3.5Z"), Layer::line("M7.8 3.5L16.2 3.5Q17 3.5 17 4.3L17 9.5C17 12.26 14.76 14.5 12 14.5C9.24 14.5 7 12.26 7 9.5L7 4.3Q7 3.5 7.8 3.5Z"), Layer::line("M7 5.5H3.5V7Q3.5 10.5 7.3 11M17 5.5H20.5V7Q20.5 10.5 16.7 11M12 14.5V18M9.5 20.5Q9.5 18 12 18T14.5 20.5M8 20.5H16")]);
/// Delivery.
pub const TRUCK: Icon = Icon::line("Delivery", "M3.5 6H13Q14 6 14 7V16.5H3.5Q2.5 16.5 2.5 15.5V7Q2.5 6 3.5 6ZM14.8 10L17.2 10Q18 10 18.57 10.57L20.93 12.93Q21.5 13.5 21.5 14.3L21.5 15.7Q21.5 16.5 20.7 16.5L14.8 16.5Q14 16.5 14 15.7L14 10.8Q14 10 14.8 10ZM14 10V16.5M5 17.3A2 2 0 1 0 9 17.3A2 2 0 1 0 5 17.3ZM15.5 17.3A2 2 0 1 0 19.5 17.3A2 2 0 1 0 15.5 17.3Z");
/// Delivery, problem.
pub const TRUCK_ALERT: Icon = Icon::layers("Delivery, problem", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Delivery, fast.
pub const TRUCK_BOLT: Icon = Icon::layers("Delivery, fast", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Delivery, done.
pub const TRUCK_CHECK: Icon = Icon::layers("Delivery, done", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Delivery, later.
pub const TRUCK_CLOCK: Icon = Icon::layers("Delivery, later", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Delivery, discard.
pub const TRUCK_CLOSE: Icon = Icon::layers("Delivery, discard", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Delivery, download.
pub const TRUCK_DOWNLOAD: Icon = Icon::layers("Delivery, download", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Delivery, edit.
pub const TRUCK_EDIT: Icon = Icon::layers("Delivery, edit", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Delivery, settings.
pub const TRUCK_GEAR: Icon = Icon::layers("Delivery, settings", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Delivery, favorite.
pub const TRUCK_HEART: Icon = Icon::layers("Delivery, favorite", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Delivery, help.
pub const TRUCK_HELP: Icon = Icon::layers("Delivery, help", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Delivery, link.
pub const TRUCK_LINK: Icon = Icon::layers("Delivery, link", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Delivery, locked.
pub const TRUCK_LOCK: Icon = Icon::layers("Delivery, locked", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Delivery, remove.
pub const TRUCK_MINUS: Icon = Icon::layers("Delivery, remove", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Delivery, add.
pub const TRUCK_PLUS: Icon = Icon::layers("Delivery, add", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Delivery, refresh.
pub const TRUCK_REFRESH: Icon = Icon::layers("Delivery, refresh", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Delivery, search.
pub const TRUCK_SEARCH: Icon = Icon::layers("Delivery, search", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Delivery, share.
pub const TRUCK_SHARE: Icon = Icon::layers("Delivery, share", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Delivery, filled.
pub const TRUCK_SOLID: Icon = Icon::layers("Delivery, filled", &[Layer::solid("M3.5 6H13Q14 6 14 7V16.5H3.5Q2.5 16.5 2.5 15.5V7Q2.5 6 3.5 6ZM14.8 10L17.2 10Q18 10 18.57 10.57L20.93 12.93Q21.5 13.5 21.5 14.3L21.5 15.7Q21.5 16.5 20.7 16.5L14.8 16.5Q14 16.5 14 15.7L14 10.8Q14 10 14.8 10Z"), Layer::line("M3.5 6H13Q14 6 14 7V16.5H3.5Q2.5 16.5 2.5 15.5V7Q2.5 6 3.5 6ZM14.8 10L17.2 10Q18 10 18.57 10.57L20.93 12.93Q21.5 13.5 21.5 14.3L21.5 15.7Q21.5 16.5 20.7 16.5L14.8 16.5Q14 16.5 14 15.7L14 10.8Q14 10 14.8 10Z"), Layer::line("M14 10V16.5").width(1.8).cut(), Layer::line("M5 17.3A2 2 0 1 0 9 17.3A2 2 0 1 0 5 17.3ZM15.5 17.3A2 2 0 1 0 19.5 17.3A2 2 0 1 0 15.5 17.3Z").width(4.6).cut(), Layer::line("M5 17.3A2 2 0 1 0 9 17.3A2 2 0 1 0 5 17.3ZM15.5 17.3A2 2 0 1 0 19.5 17.3A2 2 0 1 0 15.5 17.3Z")]);
/// Delivery, smart.
pub const TRUCK_SPARKLE: Icon = Icon::layers("Delivery, smart", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Delivery, with a star.
pub const TRUCK_STAR: Icon = Icon::layers("Delivery, with a star", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Delivery, upload.
pub const TRUCK_UPLOAD: Icon = Icon::layers("Delivery, upload", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Delivery, person.
pub const TRUCK_USER: Icon = Icon::layers("Delivery, person", &[Layer::line("M3.34 2.5L11.32 2.5Q12.16 2.5 12.16 3.34L12.16 11.32L3.34 11.32Q2.5 11.32 2.5 10.48L2.5 3.34Q2.5 2.5 3.34 2.5ZM12.83 5.86L14.85 5.86Q15.52 5.86 16 6.34L17.98 8.32Q18.46 8.8 18.46 9.47L18.46 10.65Q18.46 11.32 17.79 11.32L12.83 11.32Q12.16 11.32 12.16 10.65L12.16 6.53Q12.16 5.86 12.83 5.86ZM12.16 5.86L12.16 11.32M4.6 11.99A1.68 1.68 0 1 0 7.96 11.99A1.68 1.68 0 1 0 4.6 11.99ZM13.42 11.99A1.68 1.68 0 1 0 16.78 11.99A1.68 1.68 0 1 0 13.42 11.99Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Tuk-tuk.
pub const TUK_TUK: Icon = Icon::layers("Tuk-tuk", &[Layer::line("M4 5.3H15.8L18.6 12H19.5Q21 12 21 13.5V15.7Q21 17.2 19.5 17.2H4.5Q3 17.2 3 15.7V6.3Q3 5.3 4 5.3ZM3 12H18.6M11 5.3V12"), Layer::solid("M4.55 17.2A2.95 2.95 0 1 0 10.45 17.2A2.95 2.95 0 1 0 4.55 17.2Z").cut(), Layer::solid("M13.55 17.2A2.95 2.95 0 1 0 19.45 17.2A2.95 2.95 0 1 0 13.55 17.2Z").cut(), Layer::line("M5.5 17.2A2 2 0 1 0 9.5 17.2A2 2 0 1 0 5.5 17.2ZM14.5 17.2A2 2 0 1 0 18.5 17.2A2 2 0 1 0 14.5 17.2Z")]);
/// Tuk-tuk, filled.
pub const TUK_TUK_SOLID: Icon = Icon::layers("Tuk-tuk, filled", &[Layer::solid("M4 5.3H15.8L18.6 12H19.5Q21 12 21 13.5V15.7Q21 17.2 19.5 17.2H4.5Q3 17.2 3 15.7V6.3Q3 5.3 4 5.3Z"), Layer::line("M4 5.3H15.8L18.6 12H19.5Q21 12 21 13.5V15.7Q21 17.2 19.5 17.2H4.5Q3 17.2 3 15.7V6.3Q3 5.3 4 5.3Z"), Layer::line("M3 12H18.6M11 5.3V12").width(1.8).cut(), Layer::solid("M3.3 17.2A4.2 4.2 0 1 0 11.7 17.2A4.2 4.2 0 1 0 3.3 17.2Z").cut(), Layer::solid("M12.3 17.2A4.2 4.2 0 1 0 20.7 17.2A4.2 4.2 0 1 0 12.3 17.2Z").cut(), Layer::line("M5.5 17.2A2 2 0 1 0 9.5 17.2A2 2 0 1 0 5.5 17.2ZM14.5 17.2A2 2 0 1 0 18.5 17.2A2 2 0 1 0 14.5 17.2Z")]);
/// Tulip.
pub const TULIP: Icon = Icon::line("Tulip", "M6 4.8L9 7.4L12 3.4L15 7.4L18 4.8V9C18 12.4 15.4 14.5 12 14.5C8.6 14.5 6 12.4 6 9ZM12 14.5V21M12 20.8Q7.5 20.8 6 16.8M12 20.8Q16.5 20.8 18 16.8");
/// Tulip, filled.
pub const TULIP_SOLID: Icon = Icon::layers("Tulip, filled", &[Layer::solid("M6 4.8L9 7.4L12 3.4L15 7.4L18 4.8V9C18 12.4 15.4 14.5 12 14.5C8.6 14.5 6 12.4 6 9Z"), Layer::line("M6 4.8L9 7.4L12 3.4L15 7.4L18 4.8V9C18 12.4 15.4 14.5 12 14.5C8.6 14.5 6 12.4 6 9Z"), Layer::line("M12 14.5V21M12 20.8Q7.5 20.8 6 16.8M12 20.8Q16.5 20.8 18 16.8")]);
/// Turn down and left.
pub const TURN_DOWN_LEFT: Icon = Icon::line("Turn down and left", "M19.3 4L19.3 10.5Q19.3 15 14.8 15L4.7 15M9.3 10.2L4.5 15L9.3 19.8");
/// Turn down and right.
pub const TURN_DOWN_RIGHT: Icon = Icon::line("Turn down and right", "M4.7 4V10.5Q4.7 15 9.2 15H19.3M14.7 10.2L19.5 15L14.7 19.8");
/// Turn left and down.
pub const TURN_LEFT_DOWN: Icon = Icon::line("Turn left and down", "M20 4.7L13.5 4.7Q9 4.7 9 9.2L9 19.3M13.8 14.7L9 19.5L4.2 14.7");
/// Turn left and up.
pub const TURN_LEFT_UP: Icon = Icon::line("Turn left and up", "M20 19.3L13.5 19.3Q9 19.3 9 14.8L9 4.7M13.8 9.3L9 4.5L4.2 9.3");
/// Turn right and down.
pub const TURN_RIGHT_DOWN: Icon = Icon::line("Turn right and down", "M4 4.7L10.5 4.7Q15 4.7 15 9.2L15 19.3M10.2 14.7L15 19.5L19.8 14.7");
/// Turn right and up.
pub const TURN_RIGHT_UP: Icon = Icon::line("Turn right and up", "M4 19.3L10.5 19.3Q15 19.3 15 14.8L15 4.7M10.2 9.3L15 4.5L19.8 9.3");
/// Turn up and left.
pub const TURN_UP_LEFT: Icon = Icon::line("Turn up and left", "M19.3 20L19.3 13.5Q19.3 9 14.8 9L4.7 9M9.3 13.8L4.5 9L9.3 4.2");
/// Turn up and right.
pub const TURN_UP_RIGHT: Icon = Icon::line("Turn up and right", "M4.7 20L4.7 13.5Q4.7 9 9.2 9L19.3 9M14.7 13.8L19.5 9L14.7 4.2");
/// Turtle.
pub const TURTLE: Icon = Icon::line("Turtle", "M4 15.5C4 11 7 7.5 10.8 7.5C14.6 7.5 17.4 11 17.4 15.5ZM8 15.5L9.2 11.5H12.4L13.6 15.5M6.8 15.5V18.5M14.6 15.5V18.5M16.6 11.8Q17 9.2 19 9.2Q21 9.2 21 11.2Q21 14.3 17.4 14.6");
/// Turtle, filled.
pub const TURTLE_SOLID: Icon = Icon::layers("Turtle, filled", &[Layer::solid("M4 15.5C4 11 7 7.5 10.8 7.5C14.6 7.5 17.4 11 17.4 15.5Z"), Layer::line("M4 15.5C4 11 7 7.5 10.8 7.5C14.6 7.5 17.4 11 17.4 15.5Z"), Layer::line("M8 15.5L9.2 11.5H12.4L13.6 15.5").width(1.8).cut(), Layer::line("M6.8 15.5V18.5M14.6 15.5V18.5M16.6 11.8Q17 9.2 19 9.2Q21 9.2 21 11.2Q21 14.3 17.4 14.6")]);
/// Turn around.
pub const U_TURN: Icon = Icon::line("Turn around", "M18.5 20V9.8A5.8 5.8 0 0 0 6.9 9.8V17.3M3 13.5L6.9 17.5L10.8 13.5");
/// Umbrella.
pub const UMBRELLA: Icon = Icon::line("Umbrella", "M3.03 11.7C3.44 7.1 7.3 3.5 12 3.5C16.7 3.5 20.56 7.1 20.97 11.7Q21 12.5 20.2 12.5L3.8 12.5Q3 12.5 3.03 11.7ZM12 12.5V18.5A2 2 0 0 0 16 18.5");
/// Umbrella, off.
pub const UMBRELLA_OFF: Icon = Icon::layers("Umbrella, off", &[Layer::line("M3.03 11.7C3.44 7.1 7.3 3.5 12 3.5C16.7 3.5 20.56 7.1 20.97 11.7Q21 12.5 20.2 12.5L3.8 12.5Q3 12.5 3.03 11.7ZM12 12.5V18.5A2 2 0 0 0 16 18.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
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
/// USB.
pub const USB: Icon = Icon::line("USB", "M12 18V3.5M9.7 5.8L12 3.3L14.3 5.8M12 16.5L7 13.7V11M12 13.7L17 11V8.3M10.7 19.5A1.3 1.3 0 1 0 13.3 19.5A1.3 1.3 0 1 0 10.7 19.5Z");
/// USB drive.
pub const USB_DRIVE: Icon = Icon::line("USB drive", "M9.5 10H14.5Q16.5 10 16.5 12V19Q16.5 21 14.5 21H9.5Q7.5 21 7.5 19V12Q7.5 10 9.5 10ZM9.5 10V3.5H14.5V10");
/// USB drive, filled.
pub const USB_DRIVE_SOLID: Icon = Icon::layers("USB drive, filled", &[Layer::solid("M9.5 10H14.5Q16.5 10 16.5 12V19Q16.5 21 14.5 21H9.5Q7.5 21 7.5 19V12Q7.5 10 9.5 10Z"), Layer::line("M9.5 10H14.5Q16.5 10 16.5 12V19Q16.5 21 14.5 21H9.5Q7.5 21 7.5 19V12Q7.5 10 9.5 10Z"), Layer::line("M9.5 10V3.5H14.5V10")]);
/// Person.
pub const USER: Icon = Icon::solid("Person", "M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z");
/// Person, problem.
pub const USER_ALERT: Icon = Icon::layers("Person, problem", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Person, fast.
pub const USER_BOLT: Icon = Icon::layers("Person, fast", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Person, done.
pub const USER_CHECK: Icon = Icon::layers("Person, done", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Person, later.
pub const USER_CLOCK: Icon = Icon::layers("Person, later", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Person, discard.
pub const USER_CLOSE: Icon = Icon::layers("Person, discard", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Person, download.
pub const USER_DOWNLOAD: Icon = Icon::layers("Person, download", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Person, edit.
pub const USER_EDIT: Icon = Icon::layers("Person, edit", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Person, settings.
pub const USER_GEAR: Icon = Icon::layers("Person, settings", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Person, favorite.
pub const USER_HEART: Icon = Icon::layers("Person, favorite", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Person, help.
pub const USER_HELP: Icon = Icon::layers("Person, help", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Person, outline.
pub const USER_LINE: Icon = Icon::line("Person, outline", "M8.4 7.95C8.4 9.94 10.01 11.55 12 11.55C13.99 11.55 15.6 9.94 15.6 7.95C15.6 5.96 13.99 4.35 12 4.35C10.01 4.35 8.4 5.96 8.4 7.95ZM4.8 18.48C4.8 15.42 7.95 13.35 12 13.35C16.05 13.35 19.2 15.42 19.2 18.48Q19.2 19.92 17.76 19.92L6.24 19.92Q4.8 19.92 4.8 18.48Z");
/// Person, link.
pub const USER_LINK: Icon = Icon::layers("Person, link", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Person, locked.
pub const USER_LOCK: Icon = Icon::layers("Person, locked", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Person, remove.
pub const USER_MINUS: Icon = Icon::layers("Person, remove", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Person, off.
pub const USER_OFF: Icon = Icon::layers("Person, off", &[Layer::solid("M8 7.5A4 4 0 1 0 16 7.5A4 4 0 1 0 8 7.5ZM4 19.2C4 15.8 7.5 13.5 12 13.5S20 15.8 20 19.2Q20 20.8 18.4 20.8H5.6Q4 20.8 4 19.2Z"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Person, add.
pub const USER_PLUS: Icon = Icon::layers("Person, add", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Person, refresh.
pub const USER_REFRESH: Icon = Icon::layers("Person, refresh", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Person, search.
pub const USER_SEARCH: Icon = Icon::layers("Person, search", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Person, share.
pub const USER_SHARE: Icon = Icon::layers("Person, share", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Person, smart.
pub const USER_SPARKLE: Icon = Icon::layers("Person, smart", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Person, with a star.
pub const USER_STAR: Icon = Icon::layers("Person, with a star", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Person, upload.
pub const USER_UPLOAD: Icon = Icon::layers("Person, upload", &[Layer::solid("M5.86 5.86A3.36 3.36 0 1 0 12.58 5.86A3.36 3.36 0 1 0 5.86 5.86ZM2.5 15.69C2.5 12.83 5.44 10.9 9.22 10.9S15.94 12.83 15.94 15.69Q15.94 17.03 14.6 17.03L3.84 17.03Q2.5 17.03 2.5 15.69Z"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Van.
pub const VAN: Icon = Icon::layers("Van", &[Layer::line("M3 7.5Q3 6 4.5 6H14.2Q15.3 6 16 6.8L20 11.2Q21 12.3 21 13.6V15.7Q21 17.2 19.5 17.2H4.5Q3 17.2 3 15.7ZM13 6V11.5H20.2"), Layer::solid("M4.55 17.2A2.95 2.95 0 1 0 10.45 17.2A2.95 2.95 0 1 0 4.55 17.2Z").cut(), Layer::solid("M13.55 17.2A2.95 2.95 0 1 0 19.45 17.2A2.95 2.95 0 1 0 13.55 17.2Z").cut(), Layer::line("M5.5 17.2A2 2 0 1 0 9.5 17.2A2 2 0 1 0 5.5 17.2ZM14.5 17.2A2 2 0 1 0 18.5 17.2A2 2 0 1 0 14.5 17.2Z")]);
/// Van, filled.
pub const VAN_SOLID: Icon = Icon::layers("Van, filled", &[Layer::solid("M3 7.5Q3 6 4.5 6H14.2Q15.3 6 16 6.8L20 11.2Q21 12.3 21 13.6V15.7Q21 17.2 19.5 17.2H4.5Q3 17.2 3 15.7Z"), Layer::line("M3 7.5Q3 6 4.5 6H14.2Q15.3 6 16 6.8L20 11.2Q21 12.3 21 13.6V15.7Q21 17.2 19.5 17.2H4.5Q3 17.2 3 15.7Z"), Layer::line("M13 6V11.5H20.2").width(1.8).cut(), Layer::solid("M3.3 17.2A4.2 4.2 0 1 0 11.7 17.2A4.2 4.2 0 1 0 3.3 17.2Z").cut(), Layer::solid("M12.3 17.2A4.2 4.2 0 1 0 20.7 17.2A4.2 4.2 0 1 0 12.3 17.2Z").cut(), Layer::line("M5.5 17.2A2 2 0 1 0 9.5 17.2A2 2 0 1 0 5.5 17.2ZM14.5 17.2A2 2 0 1 0 18.5 17.2A2 2 0 1 0 14.5 17.2Z")]);
/// Overlap.
pub const VENN_DIAGRAM: Icon = Icon::line("Overlap", "M3 12A6 6 0 1 0 15 12A6 6 0 1 0 3 12ZM9 12A6 6 0 1 0 21 12A6 6 0 1 0 9 12Z");
/// Video.
pub const VIDEO: Icon = Icon::line("Video", "M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5");
/// Video, problem.
pub const VIDEO_ALERT: Icon = Icon::layers("Video, problem", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Video, fast.
pub const VIDEO_BOLT: Icon = Icon::layers("Video, fast", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Video, done.
pub const VIDEO_CHECK: Icon = Icon::layers("Video, done", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Video, later.
pub const VIDEO_CLOCK: Icon = Icon::layers("Video, later", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Video, discard.
pub const VIDEO_CLOSE: Icon = Icon::layers("Video, discard", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Video, download.
pub const VIDEO_DOWNLOAD: Icon = Icon::layers("Video, download", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Video, edit.
pub const VIDEO_EDIT: Icon = Icon::layers("Video, edit", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Video, settings.
pub const VIDEO_GEAR: Icon = Icon::layers("Video, settings", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Video, favorite.
pub const VIDEO_HEART: Icon = Icon::layers("Video, favorite", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Video, help.
pub const VIDEO_HELP: Icon = Icon::layers("Video, help", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Video, link.
pub const VIDEO_LINK: Icon = Icon::layers("Video, link", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Video, locked.
pub const VIDEO_LOCK: Icon = Icon::layers("Video, locked", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Video, remove.
pub const VIDEO_MINUS: Icon = Icon::layers("Video, remove", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Video, off.
pub const VIDEO_OFF: Icon = Icon::layers("Video, off", &[Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Video, add.
pub const VIDEO_PLUS: Icon = Icon::layers("Video, add", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Video, refresh.
pub const VIDEO_REFRESH: Icon = Icon::layers("Video, refresh", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Video, search.
pub const VIDEO_SEARCH: Icon = Icon::layers("Video, search", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Video, share.
pub const VIDEO_SHARE: Icon = Icon::layers("Video, share", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Video, filled.
pub const VIDEO_SOLID: Icon = Icon::layers("Video, filled", &[Layer::solid("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5"), Layer::line("M4.5 6L14 6Q16 6 16 8L16 16Q16 18 14 18L4.5 18Q2.5 18 2.5 16L2.5 8Q2.5 6 4.5 6ZM16 10.5L20.4 7.7C21.1 7.25 21.5 7.47 21.5 8.3L21.5 15.7C21.5 16.53 21.1 16.75 20.4 16.3L16 13.5")]);
/// Video, smart.
pub const VIDEO_SPARKLE: Icon = Icon::layers("Video, smart", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Video, with a star.
pub const VIDEO_STAR: Icon = Icon::layers("Video, with a star", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Video, upload.
pub const VIDEO_UPLOAD: Icon = Icon::layers("Video, upload", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Video, person.
pub const VIDEO_USER: Icon = Icon::layers("Video, person", &[Layer::line("M4.18 2.5L12.16 2.5Q13.84 2.5 13.84 4.18L13.84 10.9Q13.84 12.58 12.16 12.58L4.18 12.58Q2.5 12.58 2.5 10.9L2.5 4.18Q2.5 2.5 4.18 2.5ZM13.84 6.28L17.54 3.93C18.12 3.55 18.46 3.73 18.46 4.43L18.46 10.65C18.46 11.35 18.12 11.53 17.54 11.15L13.84 8.8"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Virus.
pub const VIRUS: Icon = Icon::line("Virus", "M7 12A5 5 0 1 0 17 12A5 5 0 1 0 7 12ZM12 7V3M12 21V17M3 12H7M17 12H21M5.6 5.6L8.5 8.5M15.5 15.5L18.4 18.4M18.4 5.6L15.5 8.5M8.5 15.5L5.6 18.4M10.7 11H10.8M13.5 13H13.6");
/// Virus, filled.
pub const VIRUS_SOLID: Icon = Icon::layers("Virus, filled", &[Layer::solid("M7 12A5 5 0 1 0 17 12A5 5 0 1 0 7 12Z"), Layer::line("M7 12A5 5 0 1 0 17 12A5 5 0 1 0 7 12Z"), Layer::line("M10.7 11H10.8M13.5 13H13.6").width(1.8).cut(), Layer::line("M12 7V3M12 21V17M3 12H7M17 12H21M5.6 5.6L8.5 8.5M15.5 15.5L18.4 18.4M18.4 5.6L15.5 8.5M8.5 15.5L5.6 18.4")]);
/// Voicemail.
pub const VOICEMAIL: Icon = Icon::line("Voicemail", "M3.5 12A3.5 3.5 0 1 0 10.5 12A3.5 3.5 0 1 0 3.5 12ZM13.5 12A3.5 3.5 0 1 0 20.5 12A3.5 3.5 0 1 0 13.5 12ZM7 15.5H17");
/// Volcano.
pub const VOLCANO: Icon = Icon::line("Volcano", "M9.5 9.5H14.5L20.8 18.9Q21.4 20.5 19.8 20.5H4.2Q2.6 20.5 3.2 18.9ZM7.9 12.2L10.2 14.5L12 12.7L13.8 14.5L16.1 12.2M12 6.3V3.3M8.3 6.6L7 4.4M15.7 6.6L17 4.4");
/// Volcano, filled.
pub const VOLCANO_SOLID: Icon = Icon::layers("Volcano, filled", &[Layer::solid("M9.5 9.5H14.5L20.8 18.9Q21.4 20.5 19.8 20.5H4.2Q2.6 20.5 3.2 18.9Z"), Layer::line("M9.5 9.5H14.5L20.8 18.9Q21.4 20.5 19.8 20.5H4.2Q2.6 20.5 3.2 18.9Z"), Layer::line("M7.9 12.2L10.2 14.5L12 12.7L13.8 14.5L16.1 12.2").width(1.8).cut(), Layer::line("M12 6.3V3.3M8.3 6.6L7 4.4M15.7 6.6L17 4.4")]);
/// Volleyball.
pub const VOLLEYBALL: Icon = Icon::line("Volleyball", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM12 12C12.5 8.5 11.5 5.3 9.5 3.4M12 12C8.7 13.3 6.5 15.7 5.7 18.4M12 12C14.7 14.2 17.9 15 20.6 14.4");
/// Volleyball, filled.
pub const VOLLEYBALL_SOLID: Icon = Icon::layers("Volleyball, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M12 12C12.5 8.5 11.5 5.3 9.5 3.4M12 12C8.7 13.3 6.5 15.7 5.7 18.4M12 12C14.7 14.2 17.9 15 20.6 14.4").width(1.8).cut()]);
/// VR headset.
pub const VR_HEADSET: Icon = Icon::line("VR headset", "M6 6.8H18Q21 6.8 21 9.8V14.5Q21 17.5 18 17.5H15.8Q14.7 17.5 14 16.4L12.9 14.9Q12 13.8 11.1 14.9L10 16.4Q9.3 17.5 8.2 17.5H6Q3 17.5 3 14.5V9.8Q3 6.8 6 6.8ZM7.3 10.7H16.7");
/// VR headset, filled.
pub const VR_HEADSET_SOLID: Icon = Icon::layers("VR headset, filled", &[Layer::solid("M6 6.8H18Q21 6.8 21 9.8V14.5Q21 17.5 18 17.5H15.8Q14.7 17.5 14 16.4L12.9 14.9Q12 13.8 11.1 14.9L10 16.4Q9.3 17.5 8.2 17.5H6Q3 17.5 3 14.5V9.8Q3 6.8 6 6.8Z"), Layer::line("M6 6.8H18Q21 6.8 21 9.8V14.5Q21 17.5 18 17.5H15.8Q14.7 17.5 14 16.4L12.9 14.9Q12 13.8 11.1 14.9L10 16.4Q9.3 17.5 8.2 17.5H6Q3 17.5 3 14.5V9.8Q3 6.8 6 6.8Z"), Layer::line("M7.3 10.7H16.7").width(1.8).cut()]);
/// Walking.
pub const WALK: Icon = Icon::line("Walking", "M11.2 4.3A1.8 1.8 0 1 0 14.8 4.3A1.8 1.8 0 1 0 11.2 4.3ZM12.5 9L11.3 14L14.5 16.5L15.5 21M11 16.5L8.3 21M12.5 9L8.5 10.5L7.5 13.5M12.5 9L15 11.8L18 12.5");
/// Walkie-talkie.
pub const WALKIE_TALKIE: Icon = Icon::line("Walkie-talkie", "M8.5 8.3H15.5Q17.5 8.3 17.5 10.3V18.8Q17.5 20.8 15.5 20.8H8.5Q6.5 20.8 6.5 18.8V10.3Q6.5 8.3 8.5 8.3ZM10 12.3H14M10 15.7H14M9.5 8.3V3.2M14.5 8.3V6.3");
/// Walkie-talkie, filled.
pub const WALKIE_TALKIE_SOLID: Icon = Icon::layers("Walkie-talkie, filled", &[Layer::solid("M8.5 8.3H15.5Q17.5 8.3 17.5 10.3V18.8Q17.5 20.8 15.5 20.8H8.5Q6.5 20.8 6.5 18.8V10.3Q6.5 8.3 8.5 8.3Z"), Layer::line("M8.5 8.3H15.5Q17.5 8.3 17.5 10.3V18.8Q17.5 20.8 15.5 20.8H8.5Q6.5 20.8 6.5 18.8V10.3Q6.5 8.3 8.5 8.3Z"), Layer::line("M10 12.3H14M10 15.7H14").width(1.8).cut(), Layer::line("M9.5 8.3V3.2M14.5 8.3V6.3")]);
/// Wallet.
pub const WALLET: Icon = Icon::line("Wallet", "M5.5 5H18Q20 5 20 7V17.5Q20 19.5 18 19.5H5.5Q3.5 19.5 3.5 17.5V7Q3.5 5 5.5 5ZM20 10.3H16Q14 10.3 14 12.3T16 14.3H20");
/// Wallet, problem.
pub const WALLET_ALERT: Icon = Icon::layers("Wallet, problem", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Wallet, fast.
pub const WALLET_BOLT: Icon = Icon::layers("Wallet, fast", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Wallet, done.
pub const WALLET_CHECK: Icon = Icon::layers("Wallet, done", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Wallet, later.
pub const WALLET_CLOCK: Icon = Icon::layers("Wallet, later", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Wallet, discard.
pub const WALLET_CLOSE: Icon = Icon::layers("Wallet, discard", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Wallet, download.
pub const WALLET_DOWNLOAD: Icon = Icon::layers("Wallet, download", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Wallet, edit.
pub const WALLET_EDIT: Icon = Icon::layers("Wallet, edit", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Wallet, settings.
pub const WALLET_GEAR: Icon = Icon::layers("Wallet, settings", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Wallet, favorite.
pub const WALLET_HEART: Icon = Icon::layers("Wallet, favorite", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M17.19 21.44C15.01 19.76 13.97 18.32 13.97 16.74C13.97 15.48 14.93 14.56 16.07 14.56C16.56 14.56 16.99 14.7 17.35 14.97Q18 15.73 18.65 14.97C19.01 14.7 19.44 14.56 19.93 14.56C21.07 14.56 22.03 15.48 22.03 16.74C22.03 18.32 20.99 19.76 18.81 21.44Q18 22.03 17.19 21.44Z")]);
/// Wallet, help.
pub const WALLET_HELP: Icon = Icon::layers("Wallet, help", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Wallet, link.
pub const WALLET_LINK: Icon = Icon::layers("Wallet, link", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Wallet, locked.
pub const WALLET_LOCK: Icon = Icon::layers("Wallet, locked", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Wallet, remove.
pub const WALLET_MINUS: Icon = Icon::layers("Wallet, remove", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Wallet, add.
pub const WALLET_PLUS: Icon = Icon::layers("Wallet, add", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Wallet, refresh.
pub const WALLET_REFRESH: Icon = Icon::layers("Wallet, refresh", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Wallet, search.
pub const WALLET_SEARCH: Icon = Icon::layers("Wallet, search", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Wallet, share.
pub const WALLET_SHARE: Icon = Icon::layers("Wallet, share", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Wallet, filled.
pub const WALLET_SOLID: Icon = Icon::layers("Wallet, filled", &[Layer::solid("M5.5 5H18Q20 5 20 7V17.5Q20 19.5 18 19.5H5.5Q3.5 19.5 3.5 17.5V7Q3.5 5 5.5 5Z"), Layer::line("M5.5 5H18Q20 5 20 7V17.5Q20 19.5 18 19.5H5.5Q3.5 19.5 3.5 17.5V7Q3.5 5 5.5 5Z"), Layer::line("M20 10.3H16Q14 10.3 14 12.3T16 14.3H20").width(1.8).cut()]);
/// Wallet, smart.
pub const WALLET_SPARKLE: Icon = Icon::layers("Wallet, smart", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Wallet, with a star.
pub const WALLET_STAR: Icon = Icon::layers("Wallet, with a star", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.59 14.46L18.92 15.13Q19.51 16.33 20.83 16.52L21.58 16.63C22.35 16.74 22.5 17.21 21.95 17.75L21.4 18.28Q20.45 19.21 20.68 20.53L20.8 21.27C20.93 22.03 20.54 22.32 19.85 21.96L19.18 21.61Q18 20.99 16.82 21.61L16.15 21.96C15.46 22.32 15.07 22.03 15.2 21.27L15.32 20.53Q15.55 19.21 14.6 18.28L14.05 17.75C13.5 17.21 13.65 16.74 14.42 16.63L15.17 16.52Q16.49 16.33 17.08 15.13L17.41 14.46C17.76 13.76 18.24 13.76 18.59 14.46Z")]);
/// Wallet, upload.
pub const WALLET_UPLOAD: Icon = Icon::layers("Wallet, upload", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Wallet, person.
pub const WALLET_USER: Icon = Icon::layers("Wallet, person", &[Layer::line("M4.18 2.5L14.68 2.5Q16.36 2.5 16.36 4.18L16.36 13Q16.36 14.68 14.68 14.68L4.18 14.68Q2.5 14.68 2.5 13L2.5 4.18Q2.5 2.5 4.18 2.5ZM16.36 6.95L13 6.95Q11.32 6.95 11.32 8.63T13 10.31L16.36 10.31"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Magic.
pub const WAND: Icon = Icon::line("Magic", "M4.09 17.91L13.71 8.29Q14.2 7.8 14.69 8.29L15.71 9.31Q16.2 9.8 15.71 10.29L6.09 19.91Q5.6 20.4 5.11 19.91L4.09 18.89Q3.6 18.4 4.09 17.91ZM18.3 3V6.6M16.5 4.8H20.1M20 12.2V14.8M18.7 13.5H21.3M8.5 3.4V6M7.2 4.7H9.8");
/// Magic, filled.
pub const WAND_SOLID: Icon = Icon::layers("Magic, filled", &[Layer::solid("M4.09 17.91L13.71 8.29Q14.2 7.8 14.69 8.29L15.71 9.31Q16.2 9.8 15.71 10.29L6.09 19.91Q5.6 20.4 5.11 19.91L4.09 18.89Q3.6 18.4 4.09 17.91Z"), Layer::line("M4.09 17.91L13.71 8.29Q14.2 7.8 14.69 8.29L15.71 9.31Q16.2 9.8 15.71 10.29L6.09 19.91Q5.6 20.4 5.11 19.91L4.09 18.89Q3.6 18.4 4.09 17.91Z"), Layer::line("M18.3 3V6.6M16.5 4.8H20.1M20 12.2V14.8M18.7 13.5H21.3M8.5 3.4V6M7.2 4.7H9.8")]);
/// Warehouse.
pub const WAREHOUSE: Icon = Icon::line("Warehouse", "M11.17 4.05Q12 3.5 12.83 4.05L19.87 8.75Q20.7 9.3 20.7 10.3L20.7 19.3Q20.7 20.3 19.7 20.3L4.3 20.3Q3.3 20.3 3.3 19.3L3.3 10.3Q3.3 9.3 4.13 8.75ZM7.5 20.3V12.3H16.5V20.3M7.5 16.3H16.5");
/// Warehouse, filled.
pub const WAREHOUSE_SOLID: Icon = Icon::layers("Warehouse, filled", &[Layer::solid("M11.17 4.05Q12 3.5 12.83 4.05L19.87 8.75Q20.7 9.3 20.7 10.3L20.7 19.3Q20.7 20.3 19.7 20.3L4.3 20.3Q3.3 20.3 3.3 19.3L3.3 10.3Q3.3 9.3 4.13 8.75Z"), Layer::line("M11.17 4.05Q12 3.5 12.83 4.05L19.87 8.75Q20.7 9.3 20.7 10.3L20.7 19.3Q20.7 20.3 19.7 20.3L4.3 20.3Q3.3 20.3 3.3 19.3L3.3 10.3Q3.3 9.3 4.13 8.75Z"), Layer::line("M7.5 20.3V12.3H16.5V20.3M7.5 16.3H16.5").width(1.8).cut()]);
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
pub const WEBCAM_OFF: Icon = Icon::layers("Webcam, off", &[Layer::line("M5 10A7 7 0 1 0 19 10A7 7 0 1 0 5 10ZM9.5 10A2.5 2.5 0 1 0 14.5 10A2.5 2.5 0 1 0 9.5 10ZM8 20.5H16M12 17V20.5"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Webcam, filled.
pub const WEBCAM_SOLID: Icon = Icon::layers("Webcam, filled", &[Layer::solid("M5 10A7 7 0 1 0 19 10A7 7 0 1 0 5 10Z"), Layer::line("M5 10A7 7 0 1 0 19 10A7 7 0 1 0 5 10Z"), Layer::line("M9.5 10A2.5 2.5 0 1 0 14.5 10A2.5 2.5 0 1 0 9.5 10Z").width(1.8).cut(), Layer::line("M8 20.5H16M12 17V20.5")]);
/// Whale.
pub const WHALE: Icon = Icon::line("Whale", "M3 12.5C3 9.8 5 8.2 7.5 8.2C11.5 8.2 12.5 13.2 15.6 13.2C17 13.2 17 11.5 17 9.7C15.2 9.4 14.5 8 14.6 5.8Q16.6 5.9 18 7.2Q19.4 5.9 21.2 5.8C21.3 8 20.7 9.4 19 9.7V12.5C19 16.8 15.6 19.7 11 19.7C6.3 19.7 3 16.8 3 12.5ZM7 12.6H7.1");
/// Whale, filled.
pub const WHALE_SOLID: Icon = Icon::layers("Whale, filled", &[Layer::solid("M3 12.5C3 9.8 5 8.2 7.5 8.2C11.5 8.2 12.5 13.2 15.6 13.2C17 13.2 17 11.5 17 9.7C15.2 9.4 14.5 8 14.6 5.8Q16.6 5.9 18 7.2Q19.4 5.9 21.2 5.8C21.3 8 20.7 9.4 19 9.7V12.5C19 16.8 15.6 19.7 11 19.7C6.3 19.7 3 16.8 3 12.5Z"), Layer::line("M3 12.5C3 9.8 5 8.2 7.5 8.2C11.5 8.2 12.5 13.2 15.6 13.2C17 13.2 17 11.5 17 9.7C15.2 9.4 14.5 8 14.6 5.8Q16.6 5.9 18 7.2Q19.4 5.9 21.2 5.8C21.3 8 20.7 9.4 19 9.7V12.5C19 16.8 15.6 19.7 11 19.7C6.3 19.7 3 16.8 3 12.5Z"), Layer::line("M7 12.6H7.1").width(1.8).cut()]);
/// Wheat.
pub const WHEAT: Icon = Icon::line("Wheat", "M12 21V3.5M12 9.5Q8 9.5 7.3 5.7M12 9.5Q16 9.5 16.7 5.7M12 14Q8 14 7.3 10.2M12 14Q16 14 16.7 10.2M12 18.5Q8 18.5 7.3 14.7M12 18.5Q16 18.5 16.7 14.7");
/// Wheelchair.
pub const WHEELCHAIR: Icon = Icon::line("Wheelchair", "M8.2 4.3A1.8 1.8 0 1 0 11.8 4.3A1.8 1.8 0 1 0 8.2 4.3ZM10 9V14.5H15L17.5 19.5H19.5M10 11.5H14.5M7.7 12A5 5 0 1 0 14.3 17.8");
/// Whistle.
pub const WHISTLE: Icon = Icon::line("Whistle", "M10 7.5H20.5V11.7H15.1A5.9 5.9 0 1 1 10 7.5ZM7.9 13.3A1.5 1.5 0 1 0 10.9 13.3A1.5 1.5 0 1 0 7.9 13.3ZM14.5 4.5V3");
/// Whistle, filled.
pub const WHISTLE_SOLID: Icon = Icon::layers("Whistle, filled", &[Layer::solid("M10 7.5H20.5V11.7H15.1A5.9 5.9 0 1 1 10 7.5Z"), Layer::line("M10 7.5H20.5V11.7H15.1A5.9 5.9 0 1 1 10 7.5Z"), Layer::solid("M7.9 13.3A1.5 1.5 0 1 0 10.9 13.3A1.5 1.5 0 1 0 7.9 13.3Z").cut(), Layer::line("M14.5 4.5V3")]);
/// Wi-Fi.
pub const WIFI: Icon = Icon::line("Wi-Fi", "M3 9.5Q12 1.8 21 9.5M6.3 13.2Q12 8.2 17.7 13.2M9.4 16.7Q12 14.6 14.6 16.7M12 19.8H12.1");
/// Wi-Fi, off.
pub const WIFI_OFF: Icon = Icon::layers("Wi-Fi, off", &[Layer::line("M3 9.5Q12 1.8 21 9.5M6.3 13.2Q12 8.2 17.7 13.2M9.4 16.7Q12 14.6 14.6 16.7M12 19.8H12.1"), Layer::line("M4 4L20 20").width(4.5).cut(), Layer::line("M4 4L20 20")]);
/// Wind.
pub const WIND: Icon = Icon::line("Wind", "M3 9H13A2.7 2.7 0 1 0 10.3 6.3M3 13H18A2.8 2.8 0 1 1 15.2 15.8M3 17H9A2 2 0 1 1 7 19");
/// Wind turbine.
pub const WIND_TURBINE: Icon = Icon::line("Wind turbine", "M12 9C10.7 7 10.9 4.5 12 2.8C13.1 4.5 13.3 7 12 9ZM12.87 10.5C15.25 10.37 17.31 11.8 18.24 13.6C16.21 13.7 13.95 12.63 12.87 10.5ZM11.13 10.5C10.05 12.63 7.79 13.7 5.76 13.6C6.69 11.8 8.75 10.37 11.13 10.5ZM12 12.5V21M9 21H15");
/// Wind turbine, filled.
pub const WIND_TURBINE_SOLID: Icon = Icon::layers("Wind turbine, filled", &[Layer::solid("M12 9C10.7 7 10.9 4.5 12 2.8C13.1 4.5 13.3 7 12 9ZM12.87 10.5C15.25 10.37 17.31 11.8 18.24 13.6C16.21 13.7 13.95 12.63 12.87 10.5ZM11.13 10.5C10.05 12.63 7.79 13.7 5.76 13.6C6.69 11.8 8.75 10.37 11.13 10.5Z"), Layer::line("M12 9C10.7 7 10.9 4.5 12 2.8C13.1 4.5 13.3 7 12 9ZM12.87 10.5C15.25 10.37 17.31 11.8 18.24 13.6C16.21 13.7 13.95 12.63 12.87 10.5ZM11.13 10.5C10.05 12.63 7.79 13.7 5.76 13.6C6.69 11.8 8.75 10.37 11.13 10.5Z"), Layer::line("M12 12.5V21M9 21H15")]);
/// Window.
pub const WINDOW: Icon = Icon::line("Window", "M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5ZM3 9H21");
/// Window, problem.
pub const WINDOW_ALERT: Icon = Icon::layers("Window, problem", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V18.2M18 21.2H18.1")]);
/// Window, fast.
pub const WINDOW_BOLT: Icon = Icon::layers("Window, fast", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18.9 13.9L14.9 18.8H17.5L17.1 22.1L21.1 17.2H18.5Z")]);
/// Window, done.
pub const WINDOW_CHECK: Icon = Icon::layers("Window, done", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18.3L17.1 20.4L21.2 15.9")]);
/// Window, later.
pub const WINDOW_CLOCK: Icon = Icon::layers("Window, later", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.5 18A3.5 3.5 0 1 0 21.5 18A3.5 3.5 0 1 0 14.5 18Z").width(1.6), Layer::line("M18 16.4V18.3H19.2").width(1.4)]);
/// Window, discard.
pub const WINDOW_CLOSE: Icon = Icon::layers("Window, discard", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M15.8 15.8L20.2 20.2M20.2 15.8L15.8 20.2")]);
/// Window, download.
pub const WINDOW_DOWNLOAD: Icon = Icon::layers("Window, download", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.7V20.9M15.2 18.4L18 21.2L20.8 18.4")]);
/// Window, edit.
pub const WINDOW_EDIT: Icon = Icon::layers("Window, edit", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M19.7 14.4Q20.2 13.9 20.7 14.4L21.6 15.3Q22.1 15.8 21.6 16.3L17.2 20.7L14.3 21.7L15.3 18.8Z")]);
/// Window, settings.
pub const WINDOW_GEAR: Icon = Icon::layers("Window, settings", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 18A2 2 0 1 0 20 18A2 2 0 1 0 16 18Z").width(1.5), Layer::line("M18 14.5V15.3M18 20.7V21.5M14.97 16.25L15.66 16.65M20.34 19.35L21.03 19.75M14.97 19.75L15.66 19.35M20.34 16.65L21.03 16.25").width(1.6)]);
/// Window, help.
pub const WINDOW_HELP: Icon = Icon::layers("Window, help", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M16 16.2A2 2 0 1 1 18.8 18Q18 18.4 18 19.2").width(1.7), Layer::line("M18 21.5H18.1").width(1.8)]);
/// Window, link.
pub const WINDOW_LINK: Icon = Icon::layers("Window, link", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M17.3 16.3L18.2 15.4A1.7 1.7 0 0 1 20.6 17.8L19.7 18.7M18.7 19.7L17.8 20.6A1.7 1.7 0 0 1 15.4 18.2L16.3 17.3M17 19L19 17").width(1.5)]);
/// Window, locked.
pub const WINDOW_LOCK: Icon = Icon::layers("Window, locked", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M15.7 17.4H20.3Q21.4 17.4 21.4 18.5V20.9Q21.4 22 20.3 22H15.7Q14.6 22 14.6 20.9V18.5Q14.6 17.4 15.7 17.4Z"), Layer::line("M16.1 17.6V16.2A1.9 1.9 0 0 1 19.9 16.2V17.6").width(1.5)]);
/// Window, remove.
pub const WINDOW_MINUS: Icon = Icon::layers("Window, remove", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.9 18H21.1")]);
/// Window, add.
pub const WINDOW_PLUS: Icon = Icon::layers("Window, add", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 14.9V21.1M14.9 18H21.1")]);
/// Window, refresh.
pub const WINDOW_REFRESH: Icon = Icon::layers("Window, refresh", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M21.2 18A3.2 3.2 0 1 1 20.1 15.6L21 16.4M21.1 14.2V16.5H18.8").width(1.5)]);
/// Window, search.
pub const WINDOW_SEARCH: Icon = Icon::layers("Window, search", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 17.3A2.6 2.6 0 1 0 19.9 17.3A2.6 2.6 0 1 0 14.7 17.3Z").width(1.7), Layer::line("M19.4 19.4L21.4 21.4").width(1.7)]);
/// Window, share.
pub const WINDOW_SHARE: Icon = Icon::layers("Window, share", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M14.7 18H20.9M18.4 15.2L21.2 18L18.4 20.8")]);
/// Window, filled.
pub const WINDOW_SOLID: Icon = Icon::layers("Window, filled", &[Layer::solid("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M5.5 4.5H18.5Q21 4.5 21 7V17Q21 19.5 18.5 19.5H5.5Q3 19.5 3 17V7Q3 4.5 5.5 4.5Z"), Layer::line("M3 9H21").width(1.8).cut()]);
/// Window, smart.
pub const WINDOW_SPARKLE: Icon = Icon::layers("Window, smart", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M18 13.7Q18.5 17.5 22.3 18Q18.5 18.5 18 22.3Q17.5 18.5 13.7 18Q17.5 17.5 18 13.7Z")]);
/// Window, upload.
pub const WINDOW_UPLOAD: Icon = Icon::layers("Window, upload", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::line("M18 21.3V15.1M15.2 17.6L18 14.8L20.8 17.6")]);
/// Window, person.
pub const WINDOW_USER: Icon = Icon::layers("Window, person", &[Layer::line("M4.6 2.5L15.52 2.5Q17.62 2.5 17.62 4.6L17.62 13Q17.62 15.1 15.52 15.1L4.6 15.1Q2.5 15.1 2.5 13L2.5 4.6Q2.5 2.5 4.6 2.5ZM2.5 6.28L17.62 6.28"), Layer::solid("M12.7 18A5.3 5.3 0 1 0 23.3 18A5.3 5.3 0 1 0 12.7 18Z").cut(), Layer::solid("M16.2 15.9A1.8 1.8 0 1 0 19.8 15.9A1.8 1.8 0 1 0 16.2 15.9ZM14.7 21.1Q14.9 18.6 18 18.6T21.3 21.1Q21.3 22 20.4 22H15.6Q14.7 22 14.7 21.1Z")]);
/// Wine.
pub const WINE: Icon = Icon::line("Wine", "M7.6 3L16.4 3Q17 3 16.95 3.6L16.5 8.5C16.5 10.99 14.49 13 12 13C9.51 13 7.5 10.99 7.5 8.5L7.05 3.6Q7 3 7.6 3ZM12 13V20.5M8 20.5H16");
/// Wine, filled.
pub const WINE_SOLID: Icon = Icon::layers("Wine, filled", &[Layer::solid("M7.6 3L16.4 3Q17 3 16.95 3.6L16.5 8.5C16.5 10.99 14.49 13 12 13C9.51 13 7.5 10.99 7.5 8.5L7.05 3.6Q7 3 7.6 3Z"), Layer::line("M7.6 3L16.4 3Q17 3 16.95 3.6L16.5 8.5C16.5 10.99 14.49 13 12 13C9.51 13 7.5 10.99 7.5 8.5L7.05 3.6Q7 3 7.6 3Z"), Layer::line("M12 13V20.5M8 20.5H16")]);
/// Winking.
pub const WINK: Icon = Icon::line("Winking", "M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12ZM8 14Q12 18 16 14M14 9.5H16M9 9.5H9.1");
/// Winking, filled.
pub const WINK_SOLID: Icon = Icon::layers("Winking, filled", &[Layer::solid("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z"), Layer::line("M8 14Q12 18 16 14M14 9.5H16M9 9.5H9.1").width(1.8).cut()]);
/// Won.
pub const WON: Icon = Icon::line("Won", "M3.7 5L7.8 19L12 7.5L16.2 19L20.3 5M3.5 11.7H20.5");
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
    ("ALMOST_EQUAL", ALMOST_EQUAL),
    ("AMBULANCE", AMBULANCE),
    ("AMBULANCE_SOLID", AMBULANCE_SOLID),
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
    ("ARROW_TO_BOTTOM", ARROW_TO_BOTTOM),
    ("ARROW_TO_LEFT", ARROW_TO_LEFT),
    ("ARROW_TO_RIGHT", ARROW_TO_RIGHT),
    ("ARROW_TO_TOP", ARROW_TO_TOP),
    ("ARROW_UP", ARROW_UP),
    ("ARROW_UP_LEFT", ARROW_UP_LEFT),
    ("ARROW_UP_RIGHT", ARROW_UP_RIGHT),
    ("ARROWS_HORIZONTAL", ARROWS_HORIZONTAL),
    ("ARROWS_VERTICAL", ARROWS_VERTICAL),
    ("ASTERISK", ASTERISK),
    ("AT", AT),
    ("ATOM", ATOM),
    ("ATTACH", ATTACH),
    ("AVOCADO", AVOCADO),
    ("AVOCADO_SOLID", AVOCADO_SOLID),
    ("AWARD", AWARD),
    ("AWARD_SOLID", AWARD_SOLID),
    ("AXE", AXE),
    ("AXE_SOLID", AXE_SOLID),
    ("BABY", BABY),
    ("BABY_BOTTLE", BABY_BOTTLE),
    ("BABY_BOTTLE_SOLID", BABY_BOTTLE_SOLID),
    ("BABY_SOLID", BABY_SOLID),
    ("BACKPACK", BACKPACK),
    ("BACKPACK_SOLID", BACKPACK_SOLID),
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
    ("BANANA", BANANA),
    ("BANANA_SOLID", BANANA_SOLID),
    ("BANDAGE", BANDAGE),
    ("BANDAGE_SOLID", BANDAGE_SOLID),
    ("BANK", BANK),
    ("BANK_SOLID", BANK_SOLID),
    ("BANKNOTE", BANKNOTE),
    ("BANKNOTE_SOLID", BANKNOTE_SOLID),
    ("BAR_CHART", BAR_CHART),
    ("BARCODE", BARCODE),
    ("BASEBALL", BASEBALL),
    ("BASEBALL_SOLID", BASEBALL_SOLID),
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
    ("BEAR", BEAR),
    ("BEAR_SOLID", BEAR_SOLID),
    ("BED", BED),
    ("BEE", BEE),
    ("BEE_SOLID", BEE_SOLID),
    ("BEER", BEER),
    ("BEER_SOLID", BEER_SOLID),
    ("BELL", BELL),
    ("BELL_ALERT", BELL_ALERT),
    ("BELL_BOLT", BELL_BOLT),
    ("BELL_CHECK", BELL_CHECK),
    ("BELL_CLOCK", BELL_CLOCK),
    ("BELL_CLOSE", BELL_CLOSE),
    ("BELL_DOWNLOAD", BELL_DOWNLOAD),
    ("BELL_EDIT", BELL_EDIT),
    ("BELL_GEAR", BELL_GEAR),
    ("BELL_HEART", BELL_HEART),
    ("BELL_HELP", BELL_HELP),
    ("BELL_LINK", BELL_LINK),
    ("BELL_LOCK", BELL_LOCK),
    ("BELL_MINUS", BELL_MINUS),
    ("BELL_OFF", BELL_OFF),
    ("BELL_PLUS", BELL_PLUS),
    ("BELL_REFRESH", BELL_REFRESH),
    ("BELL_SEARCH", BELL_SEARCH),
    ("BELL_SHARE", BELL_SHARE),
    ("BELL_SOLID", BELL_SOLID),
    ("BELL_SPARKLE", BELL_SPARKLE),
    ("BELL_STAR", BELL_STAR),
    ("BELL_UPLOAD", BELL_UPLOAD),
    ("BELL_USER", BELL_USER),
    ("BICYCLE", BICYCLE),
    ("BIG_ARROW_DOWN", BIG_ARROW_DOWN),
    ("BIG_ARROW_DOWN_SOLID", BIG_ARROW_DOWN_SOLID),
    ("BIG_ARROW_LEFT", BIG_ARROW_LEFT),
    ("BIG_ARROW_LEFT_SOLID", BIG_ARROW_LEFT_SOLID),
    ("BIG_ARROW_RIGHT", BIG_ARROW_RIGHT),
    ("BIG_ARROW_RIGHT_SOLID", BIG_ARROW_RIGHT_SOLID),
    ("BIG_ARROW_UP", BIG_ARROW_UP),
    ("BIG_ARROW_UP_SOLID", BIG_ARROW_UP_SOLID),
    ("BIRD", BIRD),
    ("BIRD_SOLID", BIRD_SOLID),
    ("BLOOD", BLOOD),
    ("BLOOD_SOLID", BLOOD_SOLID),
    ("BLUETOOTH", BLUETOOTH),
    ("BLUETOOTH_OFF", BLUETOOTH_OFF),
    ("BOARD", BOARD),
    ("BOARD_SOLID", BOARD_SOLID),
    ("BOLD", BOLD),
    ("BOLT", BOLT),
    ("BOLT_LINE", BOLT_LINE),
    ("BOLT_OFF", BOLT_OFF),
    ("BOMB", BOMB),
    ("BOMB_SOLID", BOMB_SOLID),
    ("BONE", BONE),
    ("BONE_SOLID", BONE_SOLID),
    ("BOOK", BOOK),
    ("BOOK_ALERT", BOOK_ALERT),
    ("BOOK_BOLT", BOOK_BOLT),
    ("BOOK_CHECK", BOOK_CHECK),
    ("BOOK_CLOCK", BOOK_CLOCK),
    ("BOOK_CLOSE", BOOK_CLOSE),
    ("BOOK_DOWNLOAD", BOOK_DOWNLOAD),
    ("BOOK_EDIT", BOOK_EDIT),
    ("BOOK_GEAR", BOOK_GEAR),
    ("BOOK_HEART", BOOK_HEART),
    ("BOOK_HELP", BOOK_HELP),
    ("BOOK_LINK", BOOK_LINK),
    ("BOOK_LOCK", BOOK_LOCK),
    ("BOOK_MINUS", BOOK_MINUS),
    ("BOOK_OPEN", BOOK_OPEN),
    ("BOOK_OPEN_SOLID", BOOK_OPEN_SOLID),
    ("BOOK_PLUS", BOOK_PLUS),
    ("BOOK_REFRESH", BOOK_REFRESH),
    ("BOOK_SEARCH", BOOK_SEARCH),
    ("BOOK_SHARE", BOOK_SHARE),
    ("BOOK_SOLID", BOOK_SOLID),
    ("BOOK_SPARKLE", BOOK_SPARKLE),
    ("BOOK_STAR", BOOK_STAR),
    ("BOOK_UPLOAD", BOOK_UPLOAD),
    ("BOOK_USER", BOOK_USER),
    ("BOOKMARK", BOOKMARK),
    ("BOOKMARK_ALERT", BOOKMARK_ALERT),
    ("BOOKMARK_BOLT", BOOKMARK_BOLT),
    ("BOOKMARK_CHECK", BOOKMARK_CHECK),
    ("BOOKMARK_CLOCK", BOOKMARK_CLOCK),
    ("BOOKMARK_CLOSE", BOOKMARK_CLOSE),
    ("BOOKMARK_DOWNLOAD", BOOKMARK_DOWNLOAD),
    ("BOOKMARK_EDIT", BOOKMARK_EDIT),
    ("BOOKMARK_GEAR", BOOKMARK_GEAR),
    ("BOOKMARK_HEART", BOOKMARK_HEART),
    ("BOOKMARK_HELP", BOOKMARK_HELP),
    ("BOOKMARK_LINK", BOOKMARK_LINK),
    ("BOOKMARK_LOCK", BOOKMARK_LOCK),
    ("BOOKMARK_MINUS", BOOKMARK_MINUS),
    ("BOOKMARK_OFF", BOOKMARK_OFF),
    ("BOOKMARK_PLUS", BOOKMARK_PLUS),
    ("BOOKMARK_REFRESH", BOOKMARK_REFRESH),
    ("BOOKMARK_SEARCH", BOOKMARK_SEARCH),
    ("BOOKMARK_SHARE", BOOKMARK_SHARE),
    ("BOOKMARK_SOLID", BOOKMARK_SOLID),
    ("BOOKMARK_SPARKLE", BOOKMARK_SPARKLE),
    ("BOOKMARK_STAR", BOOKMARK_STAR),
    ("BOOKMARK_UPLOAD", BOOKMARK_UPLOAD),
    ("BOOKMARK_USER", BOOKMARK_USER),
    ("BOOKSHELF", BOOKSHELF),
    ("BOOKSHELF_SOLID", BOOKSHELF_SOLID),
    ("BOTTLE", BOTTLE),
    ("BOTTLE_SOLID", BOTTLE_SOLID),
    ("BOWLING", BOWLING),
    ("BOWLING_SOLID", BOWLING_SOLID),
    ("BRACES", BRACES),
    ("BRACKETS", BRACKETS),
    ("BRAIN", BRAIN),
    ("BRAIN_SOLID", BRAIN_SOLID),
    ("BREAD", BREAD),
    ("BREAD_SOLID", BREAD_SOLID),
    ("BRIDGE", BRIDGE),
    ("BRIEFCASE", BRIEFCASE),
    ("BRIEFCASE_ALERT", BRIEFCASE_ALERT),
    ("BRIEFCASE_BOLT", BRIEFCASE_BOLT),
    ("BRIEFCASE_CHECK", BRIEFCASE_CHECK),
    ("BRIEFCASE_CLOCK", BRIEFCASE_CLOCK),
    ("BRIEFCASE_CLOSE", BRIEFCASE_CLOSE),
    ("BRIEFCASE_DOWNLOAD", BRIEFCASE_DOWNLOAD),
    ("BRIEFCASE_EDIT", BRIEFCASE_EDIT),
    ("BRIEFCASE_GEAR", BRIEFCASE_GEAR),
    ("BRIEFCASE_HEART", BRIEFCASE_HEART),
    ("BRIEFCASE_HELP", BRIEFCASE_HELP),
    ("BRIEFCASE_LINK", BRIEFCASE_LINK),
    ("BRIEFCASE_LOCK", BRIEFCASE_LOCK),
    ("BRIEFCASE_MINUS", BRIEFCASE_MINUS),
    ("BRIEFCASE_PLUS", BRIEFCASE_PLUS),
    ("BRIEFCASE_REFRESH", BRIEFCASE_REFRESH),
    ("BRIEFCASE_SEARCH", BRIEFCASE_SEARCH),
    ("BRIEFCASE_SHARE", BRIEFCASE_SHARE),
    ("BRIEFCASE_SOLID", BRIEFCASE_SOLID),
    ("BRIEFCASE_SPARKLE", BRIEFCASE_SPARKLE),
    ("BRIEFCASE_STAR", BRIEFCASE_STAR),
    ("BRIEFCASE_UPLOAD", BRIEFCASE_UPLOAD),
    ("BRIEFCASE_USER", BRIEFCASE_USER),
    ("BROADCAST", BROADCAST),
    ("BROADCAST_SOLID", BROADCAST_SOLID),
    ("BROOM", BROOM),
    ("BROOM_SOLID", BROOM_SOLID),
    ("BRUSH", BRUSH),
    ("BRUSH_SOLID", BRUSH_SOLID),
    ("BUCKET", BUCKET),
    ("BUCKET_SOLID", BUCKET_SOLID),
    ("BUG", BUG),
    ("BUG_SOLID", BUG_SOLID),
    ("BUILDING", BUILDING),
    ("BUILDING_SOLID", BUILDING_SOLID),
    ("BURGER", BURGER),
    ("BURGER_SOLID", BURGER_SOLID),
    ("BUS", BUS),
    ("BUS_SOLID", BUS_SOLID),
    ("BUTTERFLY", BUTTERFLY),
    ("BUTTERFLY_SOLID", BUTTERFLY_SOLID),
    ("CABLE_CAR", CABLE_CAR),
    ("CABLE_CAR_SOLID", CABLE_CAR_SOLID),
    ("CACTUS", CACTUS),
    ("CACTUS_SOLID", CACTUS_SOLID),
    ("CAKE", CAKE),
    ("CAKE_SOLID", CAKE_SOLID),
    ("CALCULATOR", CALCULATOR),
    ("CALCULATOR_SOLID", CALCULATOR_SOLID),
    ("CALENDAR", CALENDAR),
    ("CALENDAR_ALERT", CALENDAR_ALERT),
    ("CALENDAR_BOLT", CALENDAR_BOLT),
    ("CALENDAR_CHECK", CALENDAR_CHECK),
    ("CALENDAR_CLOCK", CALENDAR_CLOCK),
    ("CALENDAR_CLOSE", CALENDAR_CLOSE),
    ("CALENDAR_DAYS", CALENDAR_DAYS),
    ("CALENDAR_DAYS_SOLID", CALENDAR_DAYS_SOLID),
    ("CALENDAR_DOWNLOAD", CALENDAR_DOWNLOAD),
    ("CALENDAR_EDIT", CALENDAR_EDIT),
    ("CALENDAR_GEAR", CALENDAR_GEAR),
    ("CALENDAR_HEART", CALENDAR_HEART),
    ("CALENDAR_HELP", CALENDAR_HELP),
    ("CALENDAR_LINK", CALENDAR_LINK),
    ("CALENDAR_LOCK", CALENDAR_LOCK),
    ("CALENDAR_MINUS", CALENDAR_MINUS),
    ("CALENDAR_OFF", CALENDAR_OFF),
    ("CALENDAR_PLUS", CALENDAR_PLUS),
    ("CALENDAR_REFRESH", CALENDAR_REFRESH),
    ("CALENDAR_SEARCH", CALENDAR_SEARCH),
    ("CALENDAR_SHARE", CALENDAR_SHARE),
    ("CALENDAR_SOLID", CALENDAR_SOLID),
    ("CALENDAR_SPARKLE", CALENDAR_SPARKLE),
    ("CALENDAR_STAR", CALENDAR_STAR),
    ("CALENDAR_UPLOAD", CALENDAR_UPLOAD),
    ("CALENDAR_USER", CALENDAR_USER),
    ("CALENDAR_WEEK", CALENDAR_WEEK),
    ("CALENDAR_WEEK_SOLID", CALENDAR_WEEK_SOLID),
    ("CAMERA", CAMERA),
    ("CAMERA_OFF", CAMERA_OFF),
    ("CAMERA_SOLID", CAMERA_SOLID),
    ("CAMPFIRE", CAMPFIRE),
    ("CAMPFIRE_SOLID", CAMPFIRE_SOLID),
    ("CANDLE", CANDLE),
    ("CANDLE_SOLID", CANDLE_SOLID),
    ("CANDLES", CANDLES),
    ("CANDLES_SOLID", CANDLES_SOLID),
    ("CANDY", CANDY),
    ("CANDY_SOLID", CANDY_SOLID),
    ("CAP", CAP),
    ("CAP_SOLID", CAP_SOLID),
    ("CAPS_LOCK", CAPS_LOCK),
    ("CAPS_LOCK_SOLID", CAPS_LOCK_SOLID),
    ("CAR", CAR),
    ("CAR_OFF", CAR_OFF),
    ("CAR_SOLID", CAR_SOLID),
    ("CARROT", CARROT),
    ("CARROT_SOLID", CARROT_SOLID),
    ("CART", CART),
    ("CART_ALERT", CART_ALERT),
    ("CART_BOLT", CART_BOLT),
    ("CART_CHECK", CART_CHECK),
    ("CART_CLOCK", CART_CLOCK),
    ("CART_CLOSE", CART_CLOSE),
    ("CART_DOWNLOAD", CART_DOWNLOAD),
    ("CART_EDIT", CART_EDIT),
    ("CART_GEAR", CART_GEAR),
    ("CART_HELP", CART_HELP),
    ("CART_LINK", CART_LINK),
    ("CART_LOCK", CART_LOCK),
    ("CART_MINUS", CART_MINUS),
    ("CART_OFF", CART_OFF),
    ("CART_PLUS", CART_PLUS),
    ("CART_REFRESH", CART_REFRESH),
    ("CART_SEARCH", CART_SEARCH),
    ("CART_SHARE", CART_SHARE),
    ("CART_SPARKLE", CART_SPARKLE),
    ("CART_UPLOAD", CART_UPLOAD),
    ("CART_USER", CART_USER),
    ("CASSETTE", CASSETTE),
    ("CASSETTE_SOLID", CASSETTE_SOLID),
    ("CAST", CAST),
    ("CASTLE", CASTLE),
    ("CASTLE_SOLID", CASTLE_SOLID),
    ("CAT", CAT),
    ("CAT_SOLID", CAT_SOLID),
    ("CENT", CENT),
    ("CHAIR", CHAIR),
    ("CHAIR_SOLID", CHAIR_SOLID),
    ("CHARGING_STATION", CHARGING_STATION),
    ("CHARGING_STATION_SOLID", CHARGING_STATION_SOLID),
    ("CHAT", CHAT),
    ("CHAT_ALERT", CHAT_ALERT),
    ("CHAT_BOLT", CHAT_BOLT),
    ("CHAT_CHECK", CHAT_CHECK),
    ("CHAT_CLOCK", CHAT_CLOCK),
    ("CHAT_CLOSE", CHAT_CLOSE),
    ("CHAT_DOTS", CHAT_DOTS),
    ("CHAT_DOTS_SOLID", CHAT_DOTS_SOLID),
    ("CHAT_DOWNLOAD", CHAT_DOWNLOAD),
    ("CHAT_EDIT", CHAT_EDIT),
    ("CHAT_GEAR", CHAT_GEAR),
    ("CHAT_HEART", CHAT_HEART),
    ("CHAT_HELP", CHAT_HELP),
    ("CHAT_LINK", CHAT_LINK),
    ("CHAT_LOCK", CHAT_LOCK),
    ("CHAT_MINUS", CHAT_MINUS),
    ("CHAT_OFF", CHAT_OFF),
    ("CHAT_PLUS", CHAT_PLUS),
    ("CHAT_REFRESH", CHAT_REFRESH),
    ("CHAT_SEARCH", CHAT_SEARCH),
    ("CHAT_SHARE", CHAT_SHARE),
    ("CHAT_SOLID", CHAT_SOLID),
    ("CHAT_SPARKLE", CHAT_SPARKLE),
    ("CHAT_STAR", CHAT_STAR),
    ("CHAT_TEXT", CHAT_TEXT),
    ("CHAT_TEXT_SOLID", CHAT_TEXT_SOLID),
    ("CHAT_UPLOAD", CHAT_UPLOAD),
    ("CHAT_USER", CHAT_USER),
    ("CHATS", CHATS),
    ("CHATS_SOLID", CHATS_SOLID),
    ("CHECK", CHECK),
    ("CHECK_LIST", CHECK_LIST),
    ("CHECKS", CHECKS),
    ("CHEESE", CHEESE),
    ("CHEESE_SOLID", CHEESE_SOLID),
    ("CHEF_HAT", CHEF_HAT),
    ("CHEF_HAT_SOLID", CHEF_HAT_SOLID),
    ("CHERRY", CHERRY),
    ("CHERRY_SOLID", CHERRY_SOLID),
    ("CHESS", CHESS),
    ("CHESS_SOLID", CHESS_SOLID),
    ("CHEVRON_DOWN", CHEVRON_DOWN),
    ("CHEVRON_LEFT", CHEVRON_LEFT),
    ("CHEVRON_RIGHT", CHEVRON_RIGHT),
    ("CHEVRON_UP", CHEVRON_UP),
    ("CHEVRON_UP_DOWN", CHEVRON_UP_DOWN),
    ("CHEVRONS_DOWN", CHEVRONS_DOWN),
    ("CHEVRONS_LEFT", CHEVRONS_LEFT),
    ("CHEVRONS_RIGHT", CHEVRONS_RIGHT),
    ("CHEVRONS_UP", CHEVRONS_UP),
    ("CHILI", CHILI),
    ("CHILI_SOLID", CHILI_SOLID),
    ("CIGARETTE", CIGARETTE),
    ("CIGARETTE_OFF", CIGARETTE_OFF),
    ("CIGARETTE_SOLID", CIGARETTE_SOLID),
    ("CIRCLE", CIRCLE),
    ("CIRCLE_ALMOST_EQUAL", CIRCLE_ALMOST_EQUAL),
    ("CIRCLE_ALMOST_EQUAL_SOLID", CIRCLE_ALMOST_EQUAL_SOLID),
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
    ("CIRCLE_CENT", CIRCLE_CENT),
    ("CIRCLE_CENT_SOLID", CIRCLE_CENT_SOLID),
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
    ("CIRCLE_DASHED", CIRCLE_DASHED),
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
    ("CIRCLE_GREATER_THAN", CIRCLE_GREATER_THAN),
    ("CIRCLE_GREATER_THAN_SOLID", CIRCLE_GREATER_THAN_SOLID),
    ("CIRCLE_HASH", CIRCLE_HASH),
    ("CIRCLE_HASH_SOLID", CIRCLE_HASH_SOLID),
    ("CIRCLE_HEART", CIRCLE_HEART),
    ("CIRCLE_HEART_SOLID", CIRCLE_HEART_SOLID),
    ("CIRCLE_HOME", CIRCLE_HOME),
    ("CIRCLE_HOME_SOLID", CIRCLE_HOME_SOLID),
    ("CIRCLE_LESS_THAN", CIRCLE_LESS_THAN),
    ("CIRCLE_LESS_THAN_SOLID", CIRCLE_LESS_THAN_SOLID),
    ("CIRCLE_LINK", CIRCLE_LINK),
    ("CIRCLE_LINK_SOLID", CIRCLE_LINK_SOLID),
    ("CIRCLE_LIRA", CIRCLE_LIRA),
    ("CIRCLE_LIRA_SOLID", CIRCLE_LIRA_SOLID),
    ("CIRCLE_MENU", CIRCLE_MENU),
    ("CIRCLE_MENU_SOLID", CIRCLE_MENU_SOLID),
    ("CIRCLE_MINUS", CIRCLE_MINUS),
    ("CIRCLE_MINUS_SOLID", CIRCLE_MINUS_SOLID),
    ("CIRCLE_MORE", CIRCLE_MORE),
    ("CIRCLE_MORE_SOLID", CIRCLE_MORE_SOLID),
    ("CIRCLE_MUSIC", CIRCLE_MUSIC),
    ("CIRCLE_MUSIC_SOLID", CIRCLE_MUSIC_SOLID),
    ("CIRCLE_NOT_EQUAL", CIRCLE_NOT_EQUAL),
    ("CIRCLE_NOT_EQUAL_SOLID", CIRCLE_NOT_EQUAL_SOLID),
    ("CIRCLE_PARKING", CIRCLE_PARKING),
    ("CIRCLE_PARKING_SOLID", CIRCLE_PARKING_SOLID),
    ("CIRCLE_PAUSE", CIRCLE_PAUSE),
    ("CIRCLE_PAUSE_SOLID", CIRCLE_PAUSE_SOLID),
    ("CIRCLE_PERCENT", CIRCLE_PERCENT),
    ("CIRCLE_PERCENT_SOLID", CIRCLE_PERCENT_SOLID),
    ("CIRCLE_PLAY", CIRCLE_PLAY),
    ("CIRCLE_PLAY_SOLID", CIRCLE_PLAY_SOLID),
    ("CIRCLE_PLUS", CIRCLE_PLUS),
    ("CIRCLE_PLUS_MINUS", CIRCLE_PLUS_MINUS),
    ("CIRCLE_PLUS_MINUS_SOLID", CIRCLE_PLUS_MINUS_SOLID),
    ("CIRCLE_PLUS_SOLID", CIRCLE_PLUS_SOLID),
    ("CIRCLE_POUND", CIRCLE_POUND),
    ("CIRCLE_POUND_SOLID", CIRCLE_POUND_SOLID),
    ("CIRCLE_RUBLE", CIRCLE_RUBLE),
    ("CIRCLE_RUBLE_SOLID", CIRCLE_RUBLE_SOLID),
    ("CIRCLE_RUPEE", CIRCLE_RUPEE),
    ("CIRCLE_RUPEE_SOLID", CIRCLE_RUPEE_SOLID),
    ("CIRCLE_SOLID", CIRCLE_SOLID),
    ("CIRCLE_STAR", CIRCLE_STAR),
    ("CIRCLE_STAR_SOLID", CIRCLE_STAR_SOLID),
    ("CIRCLE_STOP", CIRCLE_STOP),
    ("CIRCLE_STOP_SOLID", CIRCLE_STOP_SOLID),
    ("CIRCLE_TREND_DOWN", CIRCLE_TREND_DOWN),
    ("CIRCLE_TREND_DOWN_SOLID", CIRCLE_TREND_DOWN_SOLID),
    ("CIRCLE_TREND_UP", CIRCLE_TREND_UP),
    ("CIRCLE_TREND_UP_SOLID", CIRCLE_TREND_UP_SOLID),
    ("CIRCLE_USER", CIRCLE_USER),
    ("CIRCLE_USER_SOLID", CIRCLE_USER_SOLID),
    ("CIRCLE_WON", CIRCLE_WON),
    ("CIRCLE_WON_SOLID", CIRCLE_WON_SOLID),
    ("CIRCLE_YEN", CIRCLE_YEN),
    ("CIRCLE_YEN_SOLID", CIRCLE_YEN_SOLID),
    ("CITRUS", CITRUS),
    ("CITRUS_SOLID", CITRUS_SOLID),
    ("CITY", CITY),
    ("CITY_SOLID", CITY_SOLID),
    ("CLAPPERBOARD", CLAPPERBOARD),
    ("CLAPPERBOARD_SOLID", CLAPPERBOARD_SOLID),
    ("CLIPBOARD", CLIPBOARD),
    ("CLIPBOARD_ALERT", CLIPBOARD_ALERT),
    ("CLIPBOARD_BOLT", CLIPBOARD_BOLT),
    ("CLIPBOARD_CHECK", CLIPBOARD_CHECK),
    ("CLIPBOARD_CLOCK", CLIPBOARD_CLOCK),
    ("CLIPBOARD_CLOSE", CLIPBOARD_CLOSE),
    ("CLIPBOARD_DOWNLOAD", CLIPBOARD_DOWNLOAD),
    ("CLIPBOARD_EDIT", CLIPBOARD_EDIT),
    ("CLIPBOARD_GEAR", CLIPBOARD_GEAR),
    ("CLIPBOARD_HEART", CLIPBOARD_HEART),
    ("CLIPBOARD_HELP", CLIPBOARD_HELP),
    ("CLIPBOARD_LINK", CLIPBOARD_LINK),
    ("CLIPBOARD_LOCK", CLIPBOARD_LOCK),
    ("CLIPBOARD_MINUS", CLIPBOARD_MINUS),
    ("CLIPBOARD_PLUS", CLIPBOARD_PLUS),
    ("CLIPBOARD_REFRESH", CLIPBOARD_REFRESH),
    ("CLIPBOARD_SEARCH", CLIPBOARD_SEARCH),
    ("CLIPBOARD_SHARE", CLIPBOARD_SHARE),
    ("CLIPBOARD_SOLID", CLIPBOARD_SOLID),
    ("CLIPBOARD_SPARKLE", CLIPBOARD_SPARKLE),
    ("CLIPBOARD_STAR", CLIPBOARD_STAR),
    ("CLIPBOARD_UPLOAD", CLIPBOARD_UPLOAD),
    ("CLIPBOARD_USER", CLIPBOARD_USER),
    ("CLOCK", CLOCK),
    ("CLOCK_SOLID", CLOCK_SOLID),
    ("CLOSE", CLOSE),
    ("CLOUD", CLOUD),
    ("CLOUD_ALERT", CLOUD_ALERT),
    ("CLOUD_BOLT", CLOUD_BOLT),
    ("CLOUD_CHECK", CLOUD_CHECK),
    ("CLOUD_CLOCK", CLOUD_CLOCK),
    ("CLOUD_CLOSE", CLOUD_CLOSE),
    ("CLOUD_DOWNLOAD", CLOUD_DOWNLOAD),
    ("CLOUD_EDIT", CLOUD_EDIT),
    ("CLOUD_FOG", CLOUD_FOG),
    ("CLOUD_FOG_SOLID", CLOUD_FOG_SOLID),
    ("CLOUD_GEAR", CLOUD_GEAR),
    ("CLOUD_HEART", CLOUD_HEART),
    ("CLOUD_HELP", CLOUD_HELP),
    ("CLOUD_LIGHTNING", CLOUD_LIGHTNING),
    ("CLOUD_LIGHTNING_SOLID", CLOUD_LIGHTNING_SOLID),
    ("CLOUD_LINK", CLOUD_LINK),
    ("CLOUD_LOCK", CLOUD_LOCK),
    ("CLOUD_MINUS", CLOUD_MINUS),
    ("CLOUD_OFF", CLOUD_OFF),
    ("CLOUD_PLUS", CLOUD_PLUS),
    ("CLOUD_RAIN", CLOUD_RAIN),
    ("CLOUD_RAIN_SOLID", CLOUD_RAIN_SOLID),
    ("CLOUD_REFRESH", CLOUD_REFRESH),
    ("CLOUD_SEARCH", CLOUD_SEARCH),
    ("CLOUD_SHARE", CLOUD_SHARE),
    ("CLOUD_SNOW", CLOUD_SNOW),
    ("CLOUD_SNOW_SOLID", CLOUD_SNOW_SOLID),
    ("CLOUD_SOLID", CLOUD_SOLID),
    ("CLOUD_SPARKLE", CLOUD_SPARKLE),
    ("CLOUD_STAR", CLOUD_STAR),
    ("CLOUD_SUN", CLOUD_SUN),
    ("CLOUD_SUN_SOLID", CLOUD_SUN_SOLID),
    ("CLOUD_UPLOAD", CLOUD_UPLOAD),
    ("CLOUD_USER", CLOUD_USER),
    ("CLOVER", CLOVER),
    ("CLOVER_SOLID", CLOVER_SOLID),
    ("CLUB", CLUB),
    ("CLUB_SOLID", CLUB_SOLID),
    ("COCKTAIL", COCKTAIL),
    ("COCKTAIL_SOLID", COCKTAIL_SOLID),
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
    ("COMET", COMET),
    ("COMET_SOLID", COMET_SOLID),
    ("COMMAND", COMMAND),
    ("COMPASS", COMPASS),
    ("COMPASS_SOLID", COMPASS_SOLID),
    ("CONE", CONE),
    ("CONE_SOLID", CONE_SOLID),
    ("CONFUSED", CONFUSED),
    ("CONFUSED_SOLID", CONFUSED_SOLID),
    ("CONTRAST", CONTRAST),
    ("COOKIE", COOKIE),
    ("COOKIE_SOLID", COOKIE_SOLID),
    ("COPY", COPY),
    ("COPY_SOLID", COPY_SOLID),
    ("COPYRIGHT", COPYRIGHT),
    ("COPYRIGHT_SOLID", COPYRIGHT_SOLID),
    ("CORNER_RADIUS", CORNER_RADIUS),
    ("CREDIT_CARD", CREDIT_CARD),
    ("CREDIT_CARD_ALERT", CREDIT_CARD_ALERT),
    ("CREDIT_CARD_BOLT", CREDIT_CARD_BOLT),
    ("CREDIT_CARD_CHECK", CREDIT_CARD_CHECK),
    ("CREDIT_CARD_CLOCK", CREDIT_CARD_CLOCK),
    ("CREDIT_CARD_CLOSE", CREDIT_CARD_CLOSE),
    ("CREDIT_CARD_DOWNLOAD", CREDIT_CARD_DOWNLOAD),
    ("CREDIT_CARD_EDIT", CREDIT_CARD_EDIT),
    ("CREDIT_CARD_GEAR", CREDIT_CARD_GEAR),
    ("CREDIT_CARD_HELP", CREDIT_CARD_HELP),
    ("CREDIT_CARD_LINK", CREDIT_CARD_LINK),
    ("CREDIT_CARD_LOCK", CREDIT_CARD_LOCK),
    ("CREDIT_CARD_MINUS", CREDIT_CARD_MINUS),
    ("CREDIT_CARD_PLUS", CREDIT_CARD_PLUS),
    ("CREDIT_CARD_REFRESH", CREDIT_CARD_REFRESH),
    ("CREDIT_CARD_SEARCH", CREDIT_CARD_SEARCH),
    ("CREDIT_CARD_SHARE", CREDIT_CARD_SHARE),
    ("CREDIT_CARD_SOLID", CREDIT_CARD_SOLID),
    ("CREDIT_CARD_SPARKLE", CREDIT_CARD_SPARKLE),
    ("CREDIT_CARD_UPLOAD", CREDIT_CARD_UPLOAD),
    ("CREDIT_CARD_USER", CREDIT_CARD_USER),
    ("CROP", CROP),
    ("CROSSHAIR", CROSSHAIR),
    ("CROWN", CROWN),
    ("CROWN_SOLID", CROWN_SOLID),
    ("CRYING", CRYING),
    ("CRYING_SOLID", CRYING_SOLID),
    ("CUBE", CUBE),
    ("CUBE_SOLID", CUBE_SOLID),
    ("CUPCAKE", CUPCAKE),
    ("CUPCAKE_SOLID", CUPCAKE_SOLID),
    ("CURSOR", CURSOR),
    ("CURSOR_SOLID", CURSOR_SOLID),
    ("CURVE", CURVE),
    ("CURVE_SOLID", CURVE_SOLID),
    ("CUT", CUT),
    ("CYLINDER", CYLINDER),
    ("CYLINDER_SOLID", CYLINDER_SOLID),
    ("DASHBOARD", DASHBOARD),
    ("DASHBOARD_SOLID", DASHBOARD_SOLID),
    ("DATABASE", DATABASE),
    ("DATABASE_ALERT", DATABASE_ALERT),
    ("DATABASE_BOLT", DATABASE_BOLT),
    ("DATABASE_CHECK", DATABASE_CHECK),
    ("DATABASE_CLOCK", DATABASE_CLOCK),
    ("DATABASE_CLOSE", DATABASE_CLOSE),
    ("DATABASE_DOWNLOAD", DATABASE_DOWNLOAD),
    ("DATABASE_EDIT", DATABASE_EDIT),
    ("DATABASE_GEAR", DATABASE_GEAR),
    ("DATABASE_HELP", DATABASE_HELP),
    ("DATABASE_LINK", DATABASE_LINK),
    ("DATABASE_LOCK", DATABASE_LOCK),
    ("DATABASE_MINUS", DATABASE_MINUS),
    ("DATABASE_OFF", DATABASE_OFF),
    ("DATABASE_PLUS", DATABASE_PLUS),
    ("DATABASE_REFRESH", DATABASE_REFRESH),
    ("DATABASE_SEARCH", DATABASE_SEARCH),
    ("DATABASE_SHARE", DATABASE_SHARE),
    ("DATABASE_SOLID", DATABASE_SOLID),
    ("DATABASE_SPARKLE", DATABASE_SPARKLE),
    ("DATABASE_UPLOAD", DATABASE_UPLOAD),
    ("DATABASE_USER", DATABASE_USER),
    ("DESK", DESK),
    ("DESK_SOLID", DESK_SOLID),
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
    ("DISPLAY_BOLT", DISPLAY_BOLT),
    ("DISPLAY_CHECK", DISPLAY_CHECK),
    ("DISPLAY_CLOCK", DISPLAY_CLOCK),
    ("DISPLAY_CLOSE", DISPLAY_CLOSE),
    ("DISPLAY_DOWNLOAD", DISPLAY_DOWNLOAD),
    ("DISPLAY_EDIT", DISPLAY_EDIT),
    ("DISPLAY_GEAR", DISPLAY_GEAR),
    ("DISPLAY_HELP", DISPLAY_HELP),
    ("DISPLAY_LINK", DISPLAY_LINK),
    ("DISPLAY_LOCK", DISPLAY_LOCK),
    ("DISPLAY_MINUS", DISPLAY_MINUS),
    ("DISPLAY_OFF", DISPLAY_OFF),
    ("DISPLAY_PLUS", DISPLAY_PLUS),
    ("DISPLAY_REFRESH", DISPLAY_REFRESH),
    ("DISPLAY_SEARCH", DISPLAY_SEARCH),
    ("DISPLAY_SHARE", DISPLAY_SHARE),
    ("DISPLAY_SOLID", DISPLAY_SOLID),
    ("DISPLAY_SPARKLE", DISPLAY_SPARKLE),
    ("DISPLAY_UPLOAD", DISPLAY_UPLOAD),
    ("DISPLAY_USER", DISPLAY_USER),
    ("DISTRIBUTE_HORIZONTAL", DISTRIBUTE_HORIZONTAL),
    ("DISTRIBUTE_HORIZONTAL_SOLID", DISTRIBUTE_HORIZONTAL_SOLID),
    ("DISTRIBUTE_VERTICAL", DISTRIBUTE_VERTICAL),
    ("DISTRIBUTE_VERTICAL_SOLID", DISTRIBUTE_VERTICAL_SOLID),
    ("DIVIDE", DIVIDE),
    ("DIZZY", DIZZY),
    ("DIZZY_SOLID", DIZZY_SOLID),
    ("DNA", DNA),
    ("DOCUMENT", DOCUMENT),
    ("DOCUMENT_ALERT", DOCUMENT_ALERT),
    ("DOCUMENT_BOLT", DOCUMENT_BOLT),
    ("DOCUMENT_CHART", DOCUMENT_CHART),
    ("DOCUMENT_CHART_SOLID", DOCUMENT_CHART_SOLID),
    ("DOCUMENT_CHECK", DOCUMENT_CHECK),
    ("DOCUMENT_CLOCK", DOCUMENT_CLOCK),
    ("DOCUMENT_CLOSE", DOCUMENT_CLOSE),
    ("DOCUMENT_CODE", DOCUMENT_CODE),
    ("DOCUMENT_CODE_SOLID", DOCUMENT_CODE_SOLID),
    ("DOCUMENT_DOWNLOAD", DOCUMENT_DOWNLOAD),
    ("DOCUMENT_EDIT", DOCUMENT_EDIT),
    ("DOCUMENT_GEAR", DOCUMENT_GEAR),
    ("DOCUMENT_HEART", DOCUMENT_HEART),
    ("DOCUMENT_HELP", DOCUMENT_HELP),
    ("DOCUMENT_LINK", DOCUMENT_LINK),
    ("DOCUMENT_LOCK", DOCUMENT_LOCK),
    ("DOCUMENT_LOCK_SOLID", DOCUMENT_LOCK_SOLID),
    ("DOCUMENT_MINUS", DOCUMENT_MINUS),
    ("DOCUMENT_MUSIC", DOCUMENT_MUSIC),
    ("DOCUMENT_MUSIC_SOLID", DOCUMENT_MUSIC_SOLID),
    ("DOCUMENT_OFF", DOCUMENT_OFF),
    ("DOCUMENT_PLUS", DOCUMENT_PLUS),
    ("DOCUMENT_REFRESH", DOCUMENT_REFRESH),
    ("DOCUMENT_SEARCH", DOCUMENT_SEARCH),
    ("DOCUMENT_SHARE", DOCUMENT_SHARE),
    ("DOCUMENT_SOLID", DOCUMENT_SOLID),
    ("DOCUMENT_SPARKLE", DOCUMENT_SPARKLE),
    ("DOCUMENT_STAR", DOCUMENT_STAR),
    ("DOCUMENT_TEXT", DOCUMENT_TEXT),
    ("DOCUMENT_TEXT_SOLID", DOCUMENT_TEXT_SOLID),
    ("DOCUMENT_UPLOAD", DOCUMENT_UPLOAD),
    ("DOCUMENT_USER", DOCUMENT_USER),
    ("DOCUMENT_ZIP", DOCUMENT_ZIP),
    ("DOCUMENT_ZIP_SOLID", DOCUMENT_ZIP_SOLID),
    ("DOCUMENTS", DOCUMENTS),
    ("DOCUMENTS_SOLID", DOCUMENTS_SOLID),
    ("DOLLAR", DOLLAR),
    ("DOMINO", DOMINO),
    ("DOMINO_SOLID", DOMINO_SOLID),
    ("DONUT", DONUT),
    ("DONUT_CHART", DONUT_CHART),
    ("DONUT_SOLID", DONUT_SOLID),
    ("DOOR", DOOR),
    ("DOOR_SOLID", DOOR_SOLID),
    ("DOWNLOAD", DOWNLOAD),
    ("DRAG", DRAG),
    ("DRESS", DRESS),
    ("DRESS_SOLID", DRESS_SOLID),
    ("DRILL", DRILL),
    ("DRILL_SOLID", DRILL_SOLID),
    ("DRIVE", DRIVE),
    ("DRIVE_SOLID", DRIVE_SOLID),
    ("DRONE", DRONE),
    ("DRONE_SOLID", DRONE_SOLID),
    ("DROP", DROP),
    ("DROP_LINE", DROP_LINE),
    ("DROP_OFF", DROP_OFF),
    ("DROPS", DROPS),
    ("DROPS_SOLID", DROPS_SOLID),
    ("DRUM", DRUM),
    ("DRUM_SOLID", DRUM_SOLID),
    ("DUMBBELL", DUMBBELL),
    ("DUMBBELL_SOLID", DUMBBELL_SOLID),
    ("EAR", EAR),
    ("EGG", EGG),
    ("EGG_SOLID", EGG_SOLID),
    ("EJECT", EJECT),
    ("ELEVATOR", ELEVATOR),
    ("ELEVATOR_SOLID", ELEVATOR_SOLID),
    ("ENTER", ENTER),
    ("EQUAL", EQUAL),
    ("ERASER", ERASER),
    ("ERASER_OFF", ERASER_OFF),
    ("ERASER_SOLID", ERASER_SOLID),
    ("ETHERNET", ETHERNET),
    ("ETHERNET_SOLID", ETHERNET_SOLID),
    ("EURO", EURO),
    ("EXPAND", EXPAND),
    ("EXTENSION", EXTENSION),
    ("EXTENSION_SOLID", EXTENSION_SOLID),
    ("EYE", EYE),
    ("EYE_OFF", EYE_OFF),
    ("EYE_SOLID", EYE_SOLID),
    ("FACE_MASK", FACE_MASK),
    ("FACE_MASK_SOLID", FACE_MASK_SOLID),
    ("FACE_SCAN", FACE_SCAN),
    ("FACTORY", FACTORY),
    ("FACTORY_SOLID", FACTORY_SOLID),
    ("FAN", FAN),
    ("FAN_OFF", FAN_OFF),
    ("FAN_SOLID", FAN_SOLID),
    ("FAUCET", FAUCET),
    ("FAUCET_SOLID", FAUCET_SOLID),
    ("FEATHER", FEATHER),
    ("FEATHER_SOLID", FEATHER_SOLID),
    ("FEMALE", FEMALE),
    ("FENCE", FENCE),
    ("FENCE_SOLID", FENCE_SOLID),
    ("FILING_CABINET", FILING_CABINET),
    ("FILING_CABINET_SOLID", FILING_CABINET_SOLID),
    ("FILM", FILM),
    ("FILM_SOLID", FILM_SOLID),
    ("FILTER", FILTER),
    ("FILTER_OFF", FILTER_OFF),
    ("FILTER_SOLID", FILTER_SOLID),
    ("FINGERPRINT", FINGERPRINT),
    ("FINGERPRINT_OFF", FINGERPRINT_OFF),
    ("FIRE_EXTINGUISHER", FIRE_EXTINGUISHER),
    ("FIRE_EXTINGUISHER_SOLID", FIRE_EXTINGUISHER_SOLID),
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
    ("FLASHLIGHT", FLASHLIGHT),
    ("FLASHLIGHT_SOLID", FLASHLIGHT_SOLID),
    ("FLASK", FLASK),
    ("FLASK_SOLID", FLASK_SOLID),
    ("FLIP_HORIZONTAL", FLIP_HORIZONTAL),
    ("FLIP_HORIZONTAL_SOLID", FLIP_HORIZONTAL_SOLID),
    ("FLIP_VERTICAL", FLIP_VERTICAL),
    ("FLIP_VERTICAL_SOLID", FLIP_VERTICAL_SOLID),
    ("FLOWER", FLOWER),
    ("FLOWER_SOLID", FLOWER_SOLID),
    ("FOLDER", FOLDER),
    ("FOLDER_ALERT", FOLDER_ALERT),
    ("FOLDER_BOLT", FOLDER_BOLT),
    ("FOLDER_CHECK", FOLDER_CHECK),
    ("FOLDER_CLOCK", FOLDER_CLOCK),
    ("FOLDER_CLOSE", FOLDER_CLOSE),
    ("FOLDER_DOWNLOAD", FOLDER_DOWNLOAD),
    ("FOLDER_EDIT", FOLDER_EDIT),
    ("FOLDER_GEAR", FOLDER_GEAR),
    ("FOLDER_HEART", FOLDER_HEART),
    ("FOLDER_HELP", FOLDER_HELP),
    ("FOLDER_LINK", FOLDER_LINK),
    ("FOLDER_LOCK", FOLDER_LOCK),
    ("FOLDER_MINUS", FOLDER_MINUS),
    ("FOLDER_OFF", FOLDER_OFF),
    ("FOLDER_OPEN", FOLDER_OPEN),
    ("FOLDER_OPEN_SOLID", FOLDER_OPEN_SOLID),
    ("FOLDER_PLUS", FOLDER_PLUS),
    ("FOLDER_REFRESH", FOLDER_REFRESH),
    ("FOLDER_SEARCH", FOLDER_SEARCH),
    ("FOLDER_SHARE", FOLDER_SHARE),
    ("FOLDER_SOLID", FOLDER_SOLID),
    ("FOLDER_SPARKLE", FOLDER_SPARKLE),
    ("FOLDER_STAR", FOLDER_STAR),
    ("FOLDER_UPLOAD", FOLDER_UPLOAD),
    ("FOLDER_USER", FOLDER_USER),
    ("FOLDERS", FOLDERS),
    ("FOLDERS_SOLID", FOLDERS_SOLID),
    ("FOOTBALL", FOOTBALL),
    ("FOOTBALL_SOLID", FOOTBALL_SOLID),
    ("FORWARD", FORWARD),
    ("FORWARD_MESSAGE", FORWARD_MESSAGE),
    ("FRAME", FRAME),
    ("FRIDGE", FRIDGE),
    ("FRIDGE_SOLID", FRIDGE_SOLID),
    ("FRIES", FRIES),
    ("FRIES_SOLID", FRIES_SOLID),
    ("FROG", FROG),
    ("FROG_SOLID", FROG_SOLID),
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
    ("GAVEL", GAVEL),
    ("GAVEL_SOLID", GAVEL_SOLID),
    ("GEAR", GEAR),
    ("GEAR_OFF", GEAR_OFF),
    ("GEAR_SOLID", GEAR_SOLID),
    ("GEM", GEM),
    ("GEM_SOLID", GEM_SOLID),
    ("GHOST", GHOST),
    ("GHOST_SOLID", GHOST_SOLID),
    ("GIFT", GIFT),
    ("GIFT_ALERT", GIFT_ALERT),
    ("GIFT_BOLT", GIFT_BOLT),
    ("GIFT_CHECK", GIFT_CHECK),
    ("GIFT_CLOCK", GIFT_CLOCK),
    ("GIFT_CLOSE", GIFT_CLOSE),
    ("GIFT_DOWNLOAD", GIFT_DOWNLOAD),
    ("GIFT_EDIT", GIFT_EDIT),
    ("GIFT_GEAR", GIFT_GEAR),
    ("GIFT_HEART", GIFT_HEART),
    ("GIFT_HELP", GIFT_HELP),
    ("GIFT_LINK", GIFT_LINK),
    ("GIFT_LOCK", GIFT_LOCK),
    ("GIFT_MINUS", GIFT_MINUS),
    ("GIFT_PLUS", GIFT_PLUS),
    ("GIFT_REFRESH", GIFT_REFRESH),
    ("GIFT_SEARCH", GIFT_SEARCH),
    ("GIFT_SHARE", GIFT_SHARE),
    ("GIFT_SOLID", GIFT_SOLID),
    ("GIFT_SPARKLE", GIFT_SPARKLE),
    ("GIFT_STAR", GIFT_STAR),
    ("GIFT_UPLOAD", GIFT_UPLOAD),
    ("GIFT_USER", GIFT_USER),
    ("GIT_BRANCH", GIT_BRANCH),
    ("GIT_BRANCH_SOLID", GIT_BRANCH_SOLID),
    ("GIT_COMMIT", GIT_COMMIT),
    ("GIT_COMMIT_SOLID", GIT_COMMIT_SOLID),
    ("GIT_MERGE", GIT_MERGE),
    ("GIT_MERGE_SOLID", GIT_MERGE_SOLID),
    ("GIT_PULL_REQUEST", GIT_PULL_REQUEST),
    ("GIT_PULL_REQUEST_SOLID", GIT_PULL_REQUEST_SOLID),
    ("GLASS", GLASS),
    ("GLASS_SOLID", GLASS_SOLID),
    ("GLASSES", GLASSES),
    ("GLOBE", GLOBE),
    ("GLOBE_ALERT", GLOBE_ALERT),
    ("GLOBE_BOLT", GLOBE_BOLT),
    ("GLOBE_CHECK", GLOBE_CHECK),
    ("GLOBE_CLOCK", GLOBE_CLOCK),
    ("GLOBE_CLOSE", GLOBE_CLOSE),
    ("GLOBE_DOWNLOAD", GLOBE_DOWNLOAD),
    ("GLOBE_EDIT", GLOBE_EDIT),
    ("GLOBE_GEAR", GLOBE_GEAR),
    ("GLOBE_HEART", GLOBE_HEART),
    ("GLOBE_HELP", GLOBE_HELP),
    ("GLOBE_LINK", GLOBE_LINK),
    ("GLOBE_LOCK", GLOBE_LOCK),
    ("GLOBE_MINUS", GLOBE_MINUS),
    ("GLOBE_OFF", GLOBE_OFF),
    ("GLOBE_PLUS", GLOBE_PLUS),
    ("GLOBE_REFRESH", GLOBE_REFRESH),
    ("GLOBE_SEARCH", GLOBE_SEARCH),
    ("GLOBE_SHARE", GLOBE_SHARE),
    ("GLOBE_SOLID", GLOBE_SOLID),
    ("GLOBE_SPARKLE", GLOBE_SPARKLE),
    ("GLOBE_STAR", GLOBE_STAR),
    ("GLOBE_UPLOAD", GLOBE_UPLOAD),
    ("GLOBE_USER", GLOBE_USER),
    ("GOGGLES", GOGGLES),
    ("GOGGLES_SOLID", GOGGLES_SOLID),
    ("GOLF", GOLF),
    ("GOLF_SOLID", GOLF_SOLID),
    ("GRADUATION_CAP", GRADUATION_CAP),
    ("GRADUATION_CAP_SOLID", GRADUATION_CAP_SOLID),
    ("GRAPES", GRAPES),
    ("GRAPES_SOLID", GRAPES_SOLID),
    ("GRAPHICS_CARD", GRAPHICS_CARD),
    ("GRAPHICS_CARD_SOLID", GRAPHICS_CARD_SOLID),
    ("GREATER_THAN", GREATER_THAN),
    ("GRID", GRID),
    ("GRID_LINE", GRID_LINE),
    ("GUITAR", GUITAR),
    ("GUITAR_SOLID", GUITAR_SOLID),
    ("HAMMER", HAMMER),
    ("HAMMER_SOLID", HAMMER_SOLID),
    ("HAND", HAND),
    ("HAND_OFF", HAND_OFF),
    ("HAND_SOLID", HAND_SOLID),
    ("HANGER", HANGER),
    ("HARD_HAT", HARD_HAT),
    ("HARD_HAT_SOLID", HARD_HAT_SOLID),
    ("HASH", HASH),
    ("HEADING", HEADING),
    ("HEADPHONES", HEADPHONES),
    ("HEADPHONES_OFF", HEADPHONES_OFF),
    ("HEADPHONES_SOLID", HEADPHONES_SOLID),
    ("HEADSET", HEADSET),
    ("HEADSET_OFF", HEADSET_OFF),
    ("HEADSET_SOLID", HEADSET_SOLID),
    ("HEART", HEART),
    ("HEART_BROKEN", HEART_BROKEN),
    ("HEART_BROKEN_SOLID", HEART_BROKEN_SOLID),
    ("HEART_LINE", HEART_LINE),
    ("HEART_OFF", HEART_OFF),
    ("HEART_PULSE", HEART_PULSE),
    ("HEART_PULSE_SOLID", HEART_PULSE_SOLID),
    ("HELICOPTER", HELICOPTER),
    ("HELICOPTER_SOLID", HELICOPTER_SOLID),
    ("HELP", HELP),
    ("HELP_SOLID", HELP_SOLID),
    ("HEXAGON", HEXAGON),
    ("HEXAGON_SOLID", HEXAGON_SOLID),
    ("HIGHLIGHTER", HIGHLIGHTER),
    ("HIGHLIGHTER_SOLID", HIGHLIGHTER_SOLID),
    ("HISTORY", HISTORY),
    ("HOME", HOME),
    ("HOME_ALERT", HOME_ALERT),
    ("HOME_BOLT", HOME_BOLT),
    ("HOME_CHECK", HOME_CHECK),
    ("HOME_CLOCK", HOME_CLOCK),
    ("HOME_CLOSE", HOME_CLOSE),
    ("HOME_DOWNLOAD", HOME_DOWNLOAD),
    ("HOME_EDIT", HOME_EDIT),
    ("HOME_GEAR", HOME_GEAR),
    ("HOME_HEART", HOME_HEART),
    ("HOME_HELP", HOME_HELP),
    ("HOME_LINE", HOME_LINE),
    ("HOME_LINK", HOME_LINK),
    ("HOME_LOCK", HOME_LOCK),
    ("HOME_MINUS", HOME_MINUS),
    ("HOME_PLUS", HOME_PLUS),
    ("HOME_REFRESH", HOME_REFRESH),
    ("HOME_SEARCH", HOME_SEARCH),
    ("HOME_SHARE", HOME_SHARE),
    ("HOME_SPARKLE", HOME_SPARKLE),
    ("HOME_STAR", HOME_STAR),
    ("HOME_UPLOAD", HOME_UPLOAD),
    ("HOME_USER", HOME_USER),
    ("HOSPITAL", HOSPITAL),
    ("HOSPITAL_SOLID", HOSPITAL_SOLID),
    ("HOT_AIR_BALLOON", HOT_AIR_BALLOON),
    ("HOT_AIR_BALLOON_SOLID", HOT_AIR_BALLOON_SOLID),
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
    ("IRON", IRON),
    ("IRON_SOLID", IRON_SOLID),
    ("ITALIC", ITALIC),
    ("JOYSTICK", JOYSTICK),
    ("JOYSTICK_SOLID", JOYSTICK_SOLID),
    ("JUICE", JUICE),
    ("JUICE_SOLID", JUICE_SOLID),
    ("KEY", KEY),
    ("KEY_ALERT", KEY_ALERT),
    ("KEY_BOLT", KEY_BOLT),
    ("KEY_CHECK", KEY_CHECK),
    ("KEY_CLOCK", KEY_CLOCK),
    ("KEY_CLOSE", KEY_CLOSE),
    ("KEY_DOWNLOAD", KEY_DOWNLOAD),
    ("KEY_EDIT", KEY_EDIT),
    ("KEY_GEAR", KEY_GEAR),
    ("KEY_HEART", KEY_HEART),
    ("KEY_HELP", KEY_HELP),
    ("KEY_LINK", KEY_LINK),
    ("KEY_LOCK", KEY_LOCK),
    ("KEY_MINUS", KEY_MINUS),
    ("KEY_OFF", KEY_OFF),
    ("KEY_PLUS", KEY_PLUS),
    ("KEY_REFRESH", KEY_REFRESH),
    ("KEY_SEARCH", KEY_SEARCH),
    ("KEY_SHARE", KEY_SHARE),
    ("KEY_SOLID", KEY_SOLID),
    ("KEY_SPARKLE", KEY_SPARKLE),
    ("KEY_STAR", KEY_STAR),
    ("KEY_UPLOAD", KEY_UPLOAD),
    ("KEY_USER", KEY_USER),
    ("KEYBOARD", KEYBOARD),
    ("KEYBOARD_SOLID", KEYBOARD_SOLID),
    ("KITE", KITE),
    ("KITE_SOLID", KITE_SOLID),
    ("KNIFE", KNIFE),
    ("KNIFE_SOLID", KNIFE_SOLID),
    ("LADDER", LADDER),
    ("LAMP", LAMP),
    ("LAMP_OFF", LAMP_OFF),
    ("LAMP_SOLID", LAMP_SOLID),
    ("LANTERN", LANTERN),
    ("LANTERN_SOLID", LANTERN_SOLID),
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
    ("LESS_THAN", LESS_THAN),
    ("LIBRARY", LIBRARY),
    ("LIBRARY_SOLID", LIBRARY_SOLID),
    ("LIFEBUOY", LIFEBUOY),
    ("LIFEBUOY_SOLID", LIFEBUOY_SOLID),
    ("LIGHT_BULB", LIGHT_BULB),
    ("LIGHT_BULB_OFF", LIGHT_BULB_OFF),
    ("LIGHT_BULB_SOLID", LIGHT_BULB_SOLID),
    ("LIGHTHOUSE", LIGHTHOUSE),
    ("LIGHTHOUSE_SOLID", LIGHTHOUSE_SOLID),
    ("LINE_CHART", LINE_CHART),
    ("LINK", LINK),
    ("LINK_OFF", LINK_OFF),
    ("LIPSTICK", LIPSTICK),
    ("LIPSTICK_SOLID", LIPSTICK_SOLID),
    ("LIRA", LIRA),
    ("LIST", LIST),
    ("LIST_ALERT", LIST_ALERT),
    ("LIST_BOLT", LIST_BOLT),
    ("LIST_CHECK", LIST_CHECK),
    ("LIST_CLOCK", LIST_CLOCK),
    ("LIST_CLOSE", LIST_CLOSE),
    ("LIST_DOWNLOAD", LIST_DOWNLOAD),
    ("LIST_EDIT", LIST_EDIT),
    ("LIST_GEAR", LIST_GEAR),
    ("LIST_HEART", LIST_HEART),
    ("LIST_HELP", LIST_HELP),
    ("LIST_LINK", LIST_LINK),
    ("LIST_LOCK", LIST_LOCK),
    ("LIST_MINUS", LIST_MINUS),
    ("LIST_PLUS", LIST_PLUS),
    ("LIST_REFRESH", LIST_REFRESH),
    ("LIST_SEARCH", LIST_SEARCH),
    ("LIST_SHARE", LIST_SHARE),
    ("LIST_SPARKLE", LIST_SPARKLE),
    ("LIST_STAR", LIST_STAR),
    ("LIST_UPLOAD", LIST_UPLOAD),
    ("LIST_USER", LIST_USER),
    ("LOADING", LOADING),
    ("LOCATION", LOCATION),
    ("LOCATION_ALERT", LOCATION_ALERT),
    ("LOCATION_BOLT", LOCATION_BOLT),
    ("LOCATION_CHECK", LOCATION_CHECK),
    ("LOCATION_CLOCK", LOCATION_CLOCK),
    ("LOCATION_CLOSE", LOCATION_CLOSE),
    ("LOCATION_DOWNLOAD", LOCATION_DOWNLOAD),
    ("LOCATION_EDIT", LOCATION_EDIT),
    ("LOCATION_GEAR", LOCATION_GEAR),
    ("LOCATION_HEART", LOCATION_HEART),
    ("LOCATION_HELP", LOCATION_HELP),
    ("LOCATION_LINK", LOCATION_LINK),
    ("LOCATION_LOCK", LOCATION_LOCK),
    ("LOCATION_MINUS", LOCATION_MINUS),
    ("LOCATION_OFF", LOCATION_OFF),
    ("LOCATION_PLUS", LOCATION_PLUS),
    ("LOCATION_REFRESH", LOCATION_REFRESH),
    ("LOCATION_SEARCH", LOCATION_SEARCH),
    ("LOCATION_SHARE", LOCATION_SHARE),
    ("LOCATION_SOLID", LOCATION_SOLID),
    ("LOCATION_SPARKLE", LOCATION_SPARKLE),
    ("LOCATION_STAR", LOCATION_STAR),
    ("LOCATION_UPLOAD", LOCATION_UPLOAD),
    ("LOCATION_USER", LOCATION_USER),
    ("LOCK", LOCK),
    ("LOCK_OFF", LOCK_OFF),
    ("LOCK_SOLID", LOCK_SOLID),
    ("LOLLIPOP", LOLLIPOP),
    ("LOLLIPOP_SOLID", LOLLIPOP_SOLID),
    ("LOTUS", LOTUS),
    ("LOTUS_SOLID", LOTUS_SOLID),
    ("LOUDSPEAKER", LOUDSPEAKER),
    ("LOUDSPEAKER_SOLID", LOUDSPEAKER_SOLID),
    ("LUGGAGE", LUGGAGE),
    ("LUGGAGE_SOLID", LUGGAGE_SOLID),
    ("MAGNET", MAGNET),
    ("MAGNET_SOLID", MAGNET_SOLID),
    ("MAIL", MAIL),
    ("MAIL_ALERT", MAIL_ALERT),
    ("MAIL_BOLT", MAIL_BOLT),
    ("MAIL_CHECK", MAIL_CHECK),
    ("MAIL_CLOCK", MAIL_CLOCK),
    ("MAIL_CLOSE", MAIL_CLOSE),
    ("MAIL_DOWNLOAD", MAIL_DOWNLOAD),
    ("MAIL_EDIT", MAIL_EDIT),
    ("MAIL_GEAR", MAIL_GEAR),
    ("MAIL_HEART", MAIL_HEART),
    ("MAIL_HELP", MAIL_HELP),
    ("MAIL_LINK", MAIL_LINK),
    ("MAIL_LOCK", MAIL_LOCK),
    ("MAIL_MINUS", MAIL_MINUS),
    ("MAIL_OFF", MAIL_OFF),
    ("MAIL_OPEN", MAIL_OPEN),
    ("MAIL_OPEN_SOLID", MAIL_OPEN_SOLID),
    ("MAIL_PLUS", MAIL_PLUS),
    ("MAIL_REFRESH", MAIL_REFRESH),
    ("MAIL_SEARCH", MAIL_SEARCH),
    ("MAIL_SHARE", MAIL_SHARE),
    ("MAIL_SOLID", MAIL_SOLID),
    ("MAIL_SPARKLE", MAIL_SPARKLE),
    ("MAIL_STAR", MAIL_STAR),
    ("MAIL_UPLOAD", MAIL_UPLOAD),
    ("MAIL_USER", MAIL_USER),
    ("MAILBOX", MAILBOX),
    ("MAILBOX_SOLID", MAILBOX_SOLID),
    ("MALE", MALE),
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
    ("MICROSCOPE", MICROSCOPE),
    ("MICROSCOPE_SOLID", MICROSCOPE_SOLID),
    ("MICROWAVE", MICROWAVE),
    ("MICROWAVE_SOLID", MICROWAVE_SOLID),
    ("MILK", MILK),
    ("MILK_SOLID", MILK_SOLID),
    ("MINUS", MINUS),
    ("MIRROR", MIRROR),
    ("MIRROR_SOLID", MIRROR_SOLID),
    ("MIXER", MIXER),
    ("MOBILE", MOBILE),
    ("MOBILE_ALERT", MOBILE_ALERT),
    ("MOBILE_BOLT", MOBILE_BOLT),
    ("MOBILE_CHECK", MOBILE_CHECK),
    ("MOBILE_CLOCK", MOBILE_CLOCK),
    ("MOBILE_CLOSE", MOBILE_CLOSE),
    ("MOBILE_DOWNLOAD", MOBILE_DOWNLOAD),
    ("MOBILE_EDIT", MOBILE_EDIT),
    ("MOBILE_GEAR", MOBILE_GEAR),
    ("MOBILE_HELP", MOBILE_HELP),
    ("MOBILE_LINK", MOBILE_LINK),
    ("MOBILE_LOCK", MOBILE_LOCK),
    ("MOBILE_MINUS", MOBILE_MINUS),
    ("MOBILE_OFF", MOBILE_OFF),
    ("MOBILE_PLUS", MOBILE_PLUS),
    ("MOBILE_REFRESH", MOBILE_REFRESH),
    ("MOBILE_SEARCH", MOBILE_SEARCH),
    ("MOBILE_SHARE", MOBILE_SHARE),
    ("MOBILE_SOLID", MOBILE_SOLID),
    ("MOBILE_SPARKLE", MOBILE_SPARKLE),
    ("MOBILE_UPLOAD", MOBILE_UPLOAD),
    ("MOBILE_USER", MOBILE_USER),
    ("MONEY_BAG", MONEY_BAG),
    ("MONEY_BAG_SOLID", MONEY_BAG_SOLID),
    ("MOON", MOON),
    ("MOON_LINE", MOON_LINE),
    ("MORE", MORE),
    ("MORE_VERTICAL", MORE_VERTICAL),
    ("MOTORCYCLE", MOTORCYCLE),
    ("MOUNTAIN", MOUNTAIN),
    ("MOUNTAIN_SOLID", MOUNTAIN_SOLID),
    ("MOUSE", MOUSE),
    ("MOUSE_SOLID", MOUSE_SOLID),
    ("MOVE", MOVE),
    ("MUSHROOM", MUSHROOM),
    ("MUSHROOM_SOLID", MUSHROOM_SOLID),
    ("MUSIC", MUSIC),
    ("MUSIC_OFF", MUSIC_OFF),
    ("NETWORK", NETWORK),
    ("NETWORK_SOLID", NETWORK_SOLID),
    ("NEUTRAL", NEUTRAL),
    ("NEUTRAL_SOLID", NEUTRAL_SOLID),
    ("NEWSPAPER", NEWSPAPER),
    ("NEWSPAPER_SOLID", NEWSPAPER_SOLID),
    ("NIGHT", NIGHT),
    ("NIGHT_SOLID", NIGHT_SOLID),
    ("NODES", NODES),
    ("NODES_SOLID", NODES_SOLID),
    ("NOODLES", NOODLES),
    ("NOODLES_SOLID", NOODLES_SOLID),
    ("NOT_EQUAL", NOT_EQUAL),
    ("NOTE", NOTE),
    ("NOTE_ALERT", NOTE_ALERT),
    ("NOTE_BOLT", NOTE_BOLT),
    ("NOTE_CHECK", NOTE_CHECK),
    ("NOTE_CLOCK", NOTE_CLOCK),
    ("NOTE_CLOSE", NOTE_CLOSE),
    ("NOTE_DOWNLOAD", NOTE_DOWNLOAD),
    ("NOTE_EDIT", NOTE_EDIT),
    ("NOTE_GEAR", NOTE_GEAR),
    ("NOTE_HEART", NOTE_HEART),
    ("NOTE_HELP", NOTE_HELP),
    ("NOTE_LINK", NOTE_LINK),
    ("NOTE_LOCK", NOTE_LOCK),
    ("NOTE_MINUS", NOTE_MINUS),
    ("NOTE_PLUS", NOTE_PLUS),
    ("NOTE_REFRESH", NOTE_REFRESH),
    ("NOTE_SEARCH", NOTE_SEARCH),
    ("NOTE_SHARE", NOTE_SHARE),
    ("NOTE_SOLID", NOTE_SOLID),
    ("NOTE_SPARKLE", NOTE_SPARKLE),
    ("NOTE_STAR", NOTE_STAR),
    ("NOTE_UPLOAD", NOTE_UPLOAD),
    ("NOTE_USER", NOTE_USER),
    ("NOTEBOOK", NOTEBOOK),
    ("NOTEBOOK_SOLID", NOTEBOOK_SOLID),
    ("NUMBERED_LIST", NUMBERED_LIST),
    ("NUT", NUT),
    ("NUT_SOLID", NUT_SOLID),
    ("OBJECTS_BOTTOM", OBJECTS_BOTTOM),
    ("OBJECTS_BOTTOM_SOLID", OBJECTS_BOTTOM_SOLID),
    ("OBJECTS_CENTER", OBJECTS_CENTER),
    ("OBJECTS_CENTER_SOLID", OBJECTS_CENTER_SOLID),
    ("OBJECTS_LEFT", OBJECTS_LEFT),
    ("OBJECTS_LEFT_SOLID", OBJECTS_LEFT_SOLID),
    ("OBJECTS_MIDDLE", OBJECTS_MIDDLE),
    ("OBJECTS_MIDDLE_SOLID", OBJECTS_MIDDLE_SOLID),
    ("OBJECTS_RIGHT", OBJECTS_RIGHT),
    ("OBJECTS_RIGHT_SOLID", OBJECTS_RIGHT_SOLID),
    ("OBJECTS_TOP", OBJECTS_TOP),
    ("OBJECTS_TOP_SOLID", OBJECTS_TOP_SOLID),
    ("OCTAGON", OCTAGON),
    ("OCTAGON_SOLID", OCTAGON_SOLID),
    ("OMEGA", OMEGA),
    ("OPEN_OUTSIDE", OPEN_OUTSIDE),
    ("ORG_CHART", ORG_CHART),
    ("ORG_CHART_SOLID", ORG_CHART_SOLID),
    ("OWL", OWL),
    ("OWL_SOLID", OWL_SOLID),
    ("PACKAGE", PACKAGE),
    ("PACKAGE_ALERT", PACKAGE_ALERT),
    ("PACKAGE_BOLT", PACKAGE_BOLT),
    ("PACKAGE_CHECK", PACKAGE_CHECK),
    ("PACKAGE_CLOCK", PACKAGE_CLOCK),
    ("PACKAGE_CLOSE", PACKAGE_CLOSE),
    ("PACKAGE_DOWNLOAD", PACKAGE_DOWNLOAD),
    ("PACKAGE_EDIT", PACKAGE_EDIT),
    ("PACKAGE_GEAR", PACKAGE_GEAR),
    ("PACKAGE_HEART", PACKAGE_HEART),
    ("PACKAGE_HELP", PACKAGE_HELP),
    ("PACKAGE_LINK", PACKAGE_LINK),
    ("PACKAGE_LOCK", PACKAGE_LOCK),
    ("PACKAGE_MINUS", PACKAGE_MINUS),
    ("PACKAGE_PLUS", PACKAGE_PLUS),
    ("PACKAGE_REFRESH", PACKAGE_REFRESH),
    ("PACKAGE_SEARCH", PACKAGE_SEARCH),
    ("PACKAGE_SHARE", PACKAGE_SHARE),
    ("PACKAGE_SOLID", PACKAGE_SOLID),
    ("PACKAGE_SPARKLE", PACKAGE_SPARKLE),
    ("PACKAGE_STAR", PACKAGE_STAR),
    ("PACKAGE_UPLOAD", PACKAGE_UPLOAD),
    ("PACKAGE_USER", PACKAGE_USER),
    ("PAINT_BUCKET", PAINT_BUCKET),
    ("PAINT_BUCKET_SOLID", PAINT_BUCKET_SOLID),
    ("PAINT_ROLLER", PAINT_ROLLER),
    ("PAINT_ROLLER_SOLID", PAINT_ROLLER_SOLID),
    ("PALETTE", PALETTE),
    ("PALETTE_SOLID", PALETTE_SOLID),
    ("PALM_TREE", PALM_TREE),
    ("PAN", PAN),
    ("PAN_SOLID", PAN_SOLID),
    ("PANEL_BOTTOM", PANEL_BOTTOM),
    ("PANEL_BOTTOM_SOLID", PANEL_BOTTOM_SOLID),
    ("PANTS", PANTS),
    ("PANTS_SOLID", PANTS_SOLID),
    ("PARAGRAPH", PARAGRAPH),
    ("PARALLELOGRAM", PARALLELOGRAM),
    ("PARALLELOGRAM_SOLID", PARALLELOGRAM_SOLID),
    ("PARKING", PARKING),
    ("PASSPORT", PASSPORT),
    ("PASSPORT_SOLID", PASSPORT_SOLID),
    ("PASSWORD", PASSWORD),
    ("PASSWORD_SOLID", PASSWORD_SOLID),
    ("PASTE", PASTE),
    ("PASTE_SOLID", PASTE_SOLID),
    ("PAUSE", PAUSE),
    ("PAW", PAW),
    ("PEACE", PEACE),
    ("PEACE_SOLID", PEACE_SOLID),
    ("PEAR", PEAR),
    ("PEAR_SOLID", PEAR_SOLID),
    ("PEN", PEN),
    ("PEN_SOLID", PEN_SOLID),
    ("PENCIL", PENCIL),
    ("PENCIL_SOLID", PENCIL_SOLID),
    ("PENGUIN", PENGUIN),
    ("PENGUIN_SOLID", PENGUIN_SOLID),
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
    ("PHOTO_BOLT", PHOTO_BOLT),
    ("PHOTO_CHECK", PHOTO_CHECK),
    ("PHOTO_CLOCK", PHOTO_CLOCK),
    ("PHOTO_CLOSE", PHOTO_CLOSE),
    ("PHOTO_DOWNLOAD", PHOTO_DOWNLOAD),
    ("PHOTO_EDIT", PHOTO_EDIT),
    ("PHOTO_GEAR", PHOTO_GEAR),
    ("PHOTO_HEART", PHOTO_HEART),
    ("PHOTO_HELP", PHOTO_HELP),
    ("PHOTO_LINK", PHOTO_LINK),
    ("PHOTO_LOCK", PHOTO_LOCK),
    ("PHOTO_MINUS", PHOTO_MINUS),
    ("PHOTO_OFF", PHOTO_OFF),
    ("PHOTO_PLUS", PHOTO_PLUS),
    ("PHOTO_REFRESH", PHOTO_REFRESH),
    ("PHOTO_SEARCH", PHOTO_SEARCH),
    ("PHOTO_SHARE", PHOTO_SHARE),
    ("PHOTO_SOLID", PHOTO_SOLID),
    ("PHOTO_SPARKLE", PHOTO_SPARKLE),
    ("PHOTO_STAR", PHOTO_STAR),
    ("PHOTO_UPLOAD", PHOTO_UPLOAD),
    ("PHOTO_USER", PHOTO_USER),
    ("PHOTOS", PHOTOS),
    ("PHOTOS_SOLID", PHOTOS_SOLID),
    ("PI", PI),
    ("PIANO", PIANO),
    ("PIANO_SOLID", PIANO_SOLID),
    ("PICKAXE", PICKAXE),
    ("PICTURE_IN_PICTURE", PICTURE_IN_PICTURE),
    ("PICTURE_IN_PICTURE_SOLID", PICTURE_IN_PICTURE_SOLID),
    ("PIE_CHART", PIE_CHART),
    ("PIE_CHART_SOLID", PIE_CHART_SOLID),
    ("PIG", PIG),
    ("PIG_SOLID", PIG_SOLID),
    ("PIGGY_BANK", PIGGY_BANK),
    ("PIGGY_BANK_SOLID", PIGGY_BANK_SOLID),
    ("PILL", PILL),
    ("PILL_SOLID", PILL_SOLID),
    ("PIN", PIN),
    ("PIN_OFF", PIN_OFF),
    ("PINE_TREE", PINE_TREE),
    ("PINE_TREE_SOLID", PINE_TREE_SOLID),
    ("PINEAPPLE", PINEAPPLE),
    ("PINEAPPLE_SOLID", PINEAPPLE_SOLID),
    ("PIPETTE", PIPETTE),
    ("PIZZA", PIZZA),
    ("PIZZA_SOLID", PIZZA_SOLID),
    ("PLANET", PLANET),
    ("PLANET_SOLID", PLANET_SOLID),
    ("PLANT", PLANT),
    ("PLANT_SOLID", PLANT_SOLID),
    ("PLAY", PLAY),
    ("PLAY_LINE", PLAY_LINE),
    ("PLAYING_CARD", PLAYING_CARD),
    ("PLAYING_CARD_SOLID", PLAYING_CARD_SOLID),
    ("PLAYLIST", PLAYLIST),
    ("PLUG", PLUG),
    ("PLUG_OFF", PLUG_OFF),
    ("PLUG_SOLID", PLUG_SOLID),
    ("PLUS", PLUS),
    ("PLUS_MINUS", PLUS_MINUS),
    ("PODCAST", PODCAST),
    ("PODCAST_SOLID", PODCAST_SOLID),
    ("POINTING_HAND", POINTING_HAND),
    ("POINTING_HAND_SOLID", POINTING_HAND_SOLID),
    ("POPSICLE", POPSICLE),
    ("POPSICLE_SOLID", POPSICLE_SOLID),
    ("POT", POT),
    ("POT_SOLID", POT_SOLID),
    ("POUND", POUND),
    ("POWER", POWER),
    ("POWER_OFF", POWER_OFF),
    ("PRESENTATION", PRESENTATION),
    ("PRESENTATION_SOLID", PRESENTATION_SOLID),
    ("PRINT", PRINT),
    ("PRINT_ALERT", PRINT_ALERT),
    ("PRINT_BOLT", PRINT_BOLT),
    ("PRINT_CHECK", PRINT_CHECK),
    ("PRINT_CLOCK", PRINT_CLOCK),
    ("PRINT_CLOSE", PRINT_CLOSE),
    ("PRINT_DOWNLOAD", PRINT_DOWNLOAD),
    ("PRINT_EDIT", PRINT_EDIT),
    ("PRINT_GEAR", PRINT_GEAR),
    ("PRINT_HEART", PRINT_HEART),
    ("PRINT_HELP", PRINT_HELP),
    ("PRINT_LINK", PRINT_LINK),
    ("PRINT_LOCK", PRINT_LOCK),
    ("PRINT_MINUS", PRINT_MINUS),
    ("PRINT_OFF", PRINT_OFF),
    ("PRINT_PLUS", PRINT_PLUS),
    ("PRINT_REFRESH", PRINT_REFRESH),
    ("PRINT_SEARCH", PRINT_SEARCH),
    ("PRINT_SHARE", PRINT_SHARE),
    ("PRINT_SOLID", PRINT_SOLID),
    ("PRINT_SPARKLE", PRINT_SPARKLE),
    ("PRINT_STAR", PRINT_STAR),
    ("PRINT_UPLOAD", PRINT_UPLOAD),
    ("PRINT_USER", PRINT_USER),
    ("PROCESSOR", PROCESSOR),
    ("PROCESSOR_SOLID", PROCESSOR_SOLID),
    ("PROJECTOR", PROJECTOR),
    ("PROJECTOR_SOLID", PROJECTOR_SOLID),
    ("PULSE", PULSE),
    ("PYRAMID", PYRAMID),
    ("PYRAMID_SOLID", PYRAMID_SOLID),
    ("QR_CODE", QR_CODE),
    ("QUOTE", QUOTE),
    ("RABBIT", RABBIT),
    ("RABBIT_SOLID", RABBIT_SOLID),
    ("RACKET", RACKET),
    ("RACKET_SOLID", RACKET_SOLID),
    ("RADIATION", RADIATION),
    ("RADIATION_SOLID", RADIATION_SOLID),
    ("RADIO", RADIO),
    ("RADIO_OFF", RADIO_OFF),
    ("RADIO_SOLID", RADIO_SOLID),
    ("RAINBOW", RAINBOW),
    ("RECEIPT", RECEIPT),
    ("RECEIPT_SOLID", RECEIPT_SOLID),
    ("RECORD", RECORD),
    ("RECORD_SOLID", RECORD_SOLID),
    ("RECYCLE", RECYCLE),
    ("REDO", REDO),
    ("REFRESH", REFRESH),
    ("REMOTE", REMOTE),
    ("REMOTE_SOLID", REMOTE_SOLID),
    ("REPEAT", REPEAT),
    ("REPLY", REPLY),
    ("REPLY_ALL", REPLY_ALL),
    ("RESTAURANT", RESTAURANT),
    ("RESTAURANT_OFF", RESTAURANT_OFF),
    ("RICE", RICE),
    ("RICE_BALL", RICE_BALL),
    ("RICE_BALL_SOLID", RICE_BALL_SOLID),
    ("RICE_SOLID", RICE_SOLID),
    ("RING", RING),
    ("RING_SOLID", RING_SOLID),
    ("ROAD", ROAD),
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
    ("RUBLE", RUBLE),
    ("RULER", RULER),
    ("RULER_SOLID", RULER_SOLID),
    ("RUN", RUN),
    ("RUPEE", RUPEE),
    ("SAD", SAD),
    ("SAD_SOLID", SAD_SOLID),
    ("SAFE", SAFE),
    ("SAFE_SOLID", SAFE_SOLID),
    ("SAILBOAT", SAILBOAT),
    ("SAILBOAT_SOLID", SAILBOAT_SOLID),
    ("SATELLITE", SATELLITE),
    ("SATELLITE_DISH", SATELLITE_DISH),
    ("SATELLITE_DISH_SOLID", SATELLITE_DISH_SOLID),
    ("SATELLITE_SOLID", SATELLITE_SOLID),
    ("SAVE", SAVE),
    ("SAVE_SOLID", SAVE_SOLID),
    ("SCALE", SCALE),
    ("SCALE_SOLID", SCALE_SOLID),
    ("SCAN", SCAN),
    ("SCATTER_CHART", SCATTER_CHART),
    ("SCOOTER", SCOOTER),
    ("SCREW", SCREW),
    ("SCREW_SOLID", SCREW_SOLID),
    ("SCREWDRIVER", SCREWDRIVER),
    ("SCREWDRIVER_SOLID", SCREWDRIVER_SOLID),
    ("SD_CARD", SD_CARD),
    ("SD_CARD_SOLID", SD_CARD_SOLID),
    ("SEARCH", SEARCH),
    ("SECURITY_CAMERA", SECURITY_CAMERA),
    ("SECURITY_CAMERA_OFF", SECURITY_CAMERA_OFF),
    ("SECURITY_CAMERA_SOLID", SECURITY_CAMERA_SOLID),
    ("SEND", SEND),
    ("SEND_SOLID", SEND_SOLID),
    ("SERVER", SERVER),
    ("SERVER_ALERT", SERVER_ALERT),
    ("SERVER_BOLT", SERVER_BOLT),
    ("SERVER_CHECK", SERVER_CHECK),
    ("SERVER_CLOCK", SERVER_CLOCK),
    ("SERVER_CLOSE", SERVER_CLOSE),
    ("SERVER_DOWNLOAD", SERVER_DOWNLOAD),
    ("SERVER_EDIT", SERVER_EDIT),
    ("SERVER_GEAR", SERVER_GEAR),
    ("SERVER_HELP", SERVER_HELP),
    ("SERVER_LINK", SERVER_LINK),
    ("SERVER_LOCK", SERVER_LOCK),
    ("SERVER_MINUS", SERVER_MINUS),
    ("SERVER_OFF", SERVER_OFF),
    ("SERVER_PLUS", SERVER_PLUS),
    ("SERVER_REFRESH", SERVER_REFRESH),
    ("SERVER_SEARCH", SERVER_SEARCH),
    ("SERVER_SHARE", SERVER_SHARE),
    ("SERVER_SOLID", SERVER_SOLID),
    ("SERVER_SPARKLE", SERVER_SPARKLE),
    ("SERVER_UPLOAD", SERVER_UPLOAD),
    ("SERVER_USER", SERVER_USER),
    ("SHAPES", SHAPES),
    ("SHAPES_SOLID", SHAPES_SOLID),
    ("SHARE", SHARE),
    ("SHIELD", SHIELD),
    ("SHIELD_ALERT", SHIELD_ALERT),
    ("SHIELD_ALERT_SOLID", SHIELD_ALERT_SOLID),
    ("SHIELD_BLANK", SHIELD_BLANK),
    ("SHIELD_BLANK_SOLID", SHIELD_BLANK_SOLID),
    ("SHIELD_BOLT", SHIELD_BOLT),
    ("SHIELD_CHECK", SHIELD_CHECK),
    ("SHIELD_CLOCK", SHIELD_CLOCK),
    ("SHIELD_CLOSE", SHIELD_CLOSE),
    ("SHIELD_DOWNLOAD", SHIELD_DOWNLOAD),
    ("SHIELD_EDIT", SHIELD_EDIT),
    ("SHIELD_GEAR", SHIELD_GEAR),
    ("SHIELD_HELP", SHIELD_HELP),
    ("SHIELD_LINK", SHIELD_LINK),
    ("SHIELD_LOCK", SHIELD_LOCK),
    ("SHIELD_MINUS", SHIELD_MINUS),
    ("SHIELD_OFF", SHIELD_OFF),
    ("SHIELD_PLUS", SHIELD_PLUS),
    ("SHIELD_REFRESH", SHIELD_REFRESH),
    ("SHIELD_SEARCH", SHIELD_SEARCH),
    ("SHIELD_SHARE", SHIELD_SHARE),
    ("SHIELD_SOLID", SHIELD_SOLID),
    ("SHIELD_SPARKLE", SHIELD_SPARKLE),
    ("SHIELD_UPLOAD", SHIELD_UPLOAD),
    ("SHIELD_USER", SHIELD_USER),
    ("SHIP", SHIP),
    ("SHIP_SOLID", SHIP_SOLID),
    ("SHIRT", SHIRT),
    ("SHIRT_SOLID", SHIRT_SOLID),
    ("SHOE", SHOE),
    ("SHOE_SOLID", SHOE_SOLID),
    ("SHOVEL", SHOVEL),
    ("SHOVEL_SOLID", SHOVEL_SOLID),
    ("SHOWER", SHOWER),
    ("SHOWER_OFF", SHOWER_OFF),
    ("SHOWER_SOLID", SHOWER_SOLID),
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
    ("SIM_CARD", SIM_CARD),
    ("SIM_CARD_SOLID", SIM_CARD_SOLID),
    ("SIREN", SIREN),
    ("SIREN_OFF", SIREN_OFF),
    ("SIREN_SOLID", SIREN_SOLID),
    ("SKATEBOARD", SKATEBOARD),
    ("SKIP_NEXT", SKIP_NEXT),
    ("SKIP_PREVIOUS", SKIP_PREVIOUS),
    ("SKULL", SKULL),
    ("SKULL_SOLID", SKULL_SOLID),
    ("SLEEPING", SLEEPING),
    ("SLEEPING_SOLID", SLEEPING_SOLID),
    ("SLIDERS", SLIDERS),
    ("SMARTWATCH", SMARTWATCH),
    ("SMARTWATCH_OFF", SMARTWATCH_OFF),
    ("SMARTWATCH_SOLID", SMARTWATCH_SOLID),
    ("SMILE", SMILE),
    ("SMILE_SOLID", SMILE_SOLID),
    ("SNAIL", SNAIL),
    ("SNAIL_SOLID", SNAIL_SOLID),
    ("SNOWFLAKE", SNOWFLAKE),
    ("SOAP", SOAP),
    ("SOAP_SOLID", SOAP_SOLID),
    ("SOCK", SOCK),
    ("SOCK_SOLID", SOCK_SOLID),
    ("SOFA", SOFA),
    ("SOFA_SOLID", SOFA_SOLID),
    ("SORT", SORT),
    ("SOUND_WAVE", SOUND_WAVE),
    ("SOUP", SOUP),
    ("SOUP_SOLID", SOUP_SOLID),
    ("SPACE", SPACE),
    ("SPADE", SPADE),
    ("SPADE_SOLID", SPADE_SOLID),
    ("SPARKLES", SPARKLES),
    ("SPARKLES_SOLID", SPARKLES_SOLID),
    ("SPEAKER", SPEAKER),
    ("SPEAKER_LOW", SPEAKER_LOW),
    ("SPEAKER_LOW_SOLID", SPEAKER_LOW_SOLID),
    ("SPEAKER_MUTE", SPEAKER_MUTE),
    ("SPEAKER_MUTE_SOLID", SPEAKER_MUTE_SOLID),
    ("SPEAKER_OFF", SPEAKER_OFF),
    ("SPEAKER_SOLID", SPEAKER_SOLID),
    ("SPHERE", SPHERE),
    ("SPHERE_SOLID", SPHERE_SOLID),
    ("SPIDER", SPIDER),
    ("SPIDER_SOLID", SPIDER_SOLID),
    ("SPLIT", SPLIT),
    ("SPOON", SPOON),
    ("SPOON_SOLID", SPOON_SOLID),
    ("SPRAY_BOTTLE", SPRAY_BOTTLE),
    ("SPRAY_BOTTLE_SOLID", SPRAY_BOTTLE_SOLID),
    ("SPROUT", SPROUT),
    ("SPROUT_SOLID", SPROUT_SOLID),
    ("SQUARE", SQUARE),
    ("SQUARE_ALMOST_EQUAL", SQUARE_ALMOST_EQUAL),
    ("SQUARE_ALMOST_EQUAL_SOLID", SQUARE_ALMOST_EQUAL_SOLID),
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
    ("SQUARE_CENT", SQUARE_CENT),
    ("SQUARE_CENT_SOLID", SQUARE_CENT_SOLID),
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
    ("SQUARE_DASHED", SQUARE_DASHED),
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
    ("SQUARE_GREATER_THAN", SQUARE_GREATER_THAN),
    ("SQUARE_GREATER_THAN_SOLID", SQUARE_GREATER_THAN_SOLID),
    ("SQUARE_HASH", SQUARE_HASH),
    ("SQUARE_HASH_SOLID", SQUARE_HASH_SOLID),
    ("SQUARE_HEART", SQUARE_HEART),
    ("SQUARE_HEART_SOLID", SQUARE_HEART_SOLID),
    ("SQUARE_HOME", SQUARE_HOME),
    ("SQUARE_HOME_SOLID", SQUARE_HOME_SOLID),
    ("SQUARE_LESS_THAN", SQUARE_LESS_THAN),
    ("SQUARE_LESS_THAN_SOLID", SQUARE_LESS_THAN_SOLID),
    ("SQUARE_LINK", SQUARE_LINK),
    ("SQUARE_LINK_SOLID", SQUARE_LINK_SOLID),
    ("SQUARE_LIRA", SQUARE_LIRA),
    ("SQUARE_LIRA_SOLID", SQUARE_LIRA_SOLID),
    ("SQUARE_MENU", SQUARE_MENU),
    ("SQUARE_MENU_SOLID", SQUARE_MENU_SOLID),
    ("SQUARE_MINUS", SQUARE_MINUS),
    ("SQUARE_MINUS_SOLID", SQUARE_MINUS_SOLID),
    ("SQUARE_MORE", SQUARE_MORE),
    ("SQUARE_MORE_SOLID", SQUARE_MORE_SOLID),
    ("SQUARE_MUSIC", SQUARE_MUSIC),
    ("SQUARE_MUSIC_SOLID", SQUARE_MUSIC_SOLID),
    ("SQUARE_NOT_EQUAL", SQUARE_NOT_EQUAL),
    ("SQUARE_NOT_EQUAL_SOLID", SQUARE_NOT_EQUAL_SOLID),
    ("SQUARE_PARKING", SQUARE_PARKING),
    ("SQUARE_PARKING_SOLID", SQUARE_PARKING_SOLID),
    ("SQUARE_PAUSE", SQUARE_PAUSE),
    ("SQUARE_PAUSE_SOLID", SQUARE_PAUSE_SOLID),
    ("SQUARE_PERCENT", SQUARE_PERCENT),
    ("SQUARE_PERCENT_SOLID", SQUARE_PERCENT_SOLID),
    ("SQUARE_PLAY", SQUARE_PLAY),
    ("SQUARE_PLAY_SOLID", SQUARE_PLAY_SOLID),
    ("SQUARE_PLUS", SQUARE_PLUS),
    ("SQUARE_PLUS_MINUS", SQUARE_PLUS_MINUS),
    ("SQUARE_PLUS_MINUS_SOLID", SQUARE_PLUS_MINUS_SOLID),
    ("SQUARE_PLUS_SOLID", SQUARE_PLUS_SOLID),
    ("SQUARE_POUND", SQUARE_POUND),
    ("SQUARE_POUND_SOLID", SQUARE_POUND_SOLID),
    ("SQUARE_ROOT", SQUARE_ROOT),
    ("SQUARE_RUBLE", SQUARE_RUBLE),
    ("SQUARE_RUBLE_SOLID", SQUARE_RUBLE_SOLID),
    ("SQUARE_RUPEE", SQUARE_RUPEE),
    ("SQUARE_RUPEE_SOLID", SQUARE_RUPEE_SOLID),
    ("SQUARE_SOLID", SQUARE_SOLID),
    ("SQUARE_STAR", SQUARE_STAR),
    ("SQUARE_STAR_SOLID", SQUARE_STAR_SOLID),
    ("SQUARE_STOP", SQUARE_STOP),
    ("SQUARE_STOP_SOLID", SQUARE_STOP_SOLID),
    ("SQUARE_TREND_DOWN", SQUARE_TREND_DOWN),
    ("SQUARE_TREND_DOWN_SOLID", SQUARE_TREND_DOWN_SOLID),
    ("SQUARE_TREND_UP", SQUARE_TREND_UP),
    ("SQUARE_TREND_UP_SOLID", SQUARE_TREND_UP_SOLID),
    ("SQUARE_USER", SQUARE_USER),
    ("SQUARE_USER_SOLID", SQUARE_USER_SOLID),
    ("SQUARE_WON", SQUARE_WON),
    ("SQUARE_WON_SOLID", SQUARE_WON_SOLID),
    ("SQUARE_YEN", SQUARE_YEN),
    ("SQUARE_YEN_SOLID", SQUARE_YEN_SOLID),
    ("STAIRS", STAIRS),
    ("STAMP", STAMP),
    ("STAMP_SOLID", STAMP_SOLID),
    ("STAR", STAR),
    ("STAR_HALF", STAR_HALF),
    ("STAR_LINE", STAR_LINE),
    ("STAR_OFF", STAR_OFF),
    ("STEERING_WHEEL", STEERING_WHEEL),
    ("STEERING_WHEEL_SOLID", STEERING_WHEEL_SOLID),
    ("STETHOSCOPE", STETHOSCOPE),
    ("STOP", STOP),
    ("STOP_LINE", STOP_LINE),
    ("STORE", STORE),
    ("STORE_SOLID", STORE_SOLID),
    ("STOVE", STOVE),
    ("STOVE_SOLID", STOVE_SOLID),
    ("STRAWBERRY", STRAWBERRY),
    ("STRAWBERRY_SOLID", STRAWBERRY_SOLID),
    ("STRIKETHROUGH", STRIKETHROUGH),
    ("SUBMARINE", SUBMARINE),
    ("SUBMARINE_SOLID", SUBMARINE_SOLID),
    ("SUBSCRIPT", SUBSCRIPT),
    ("SUBTITLES", SUBTITLES),
    ("SUBTITLES_OFF", SUBTITLES_OFF),
    ("SUBTITLES_SOLID", SUBTITLES_SOLID),
    ("SUN", SUN),
    ("SUN_OFF", SUN_OFF),
    ("SUN_SOLID", SUN_SOLID),
    ("SUNGLASSES", SUNGLASSES),
    ("SUNGLASSES_SOLID", SUNGLASSES_SOLID),
    ("SUNRISE", SUNRISE),
    ("SUNSET", SUNSET),
    ("SUPERSCRIPT", SUPERSCRIPT),
    ("SURPRISED", SURPRISED),
    ("SURPRISED_SOLID", SURPRISED_SOLID),
    ("SWAP", SWAP),
    ("SWIMMING", SWIMMING),
    ("SWORD", SWORD),
    ("SWORD_SOLID", SWORD_SOLID),
    ("SYNC", SYNC),
    ("SYRINGE", SYRINGE),
    ("SYRINGE_SOLID", SYRINGE_SOLID),
    ("TABLE", TABLE),
    ("TABLE_ALERT", TABLE_ALERT),
    ("TABLE_BOLT", TABLE_BOLT),
    ("TABLE_CHECK", TABLE_CHECK),
    ("TABLE_CLOCK", TABLE_CLOCK),
    ("TABLE_CLOSE", TABLE_CLOSE),
    ("TABLE_DOWNLOAD", TABLE_DOWNLOAD),
    ("TABLE_EDIT", TABLE_EDIT),
    ("TABLE_GEAR", TABLE_GEAR),
    ("TABLE_HELP", TABLE_HELP),
    ("TABLE_LINK", TABLE_LINK),
    ("TABLE_LOCK", TABLE_LOCK),
    ("TABLE_MINUS", TABLE_MINUS),
    ("TABLE_PLUS", TABLE_PLUS),
    ("TABLE_REFRESH", TABLE_REFRESH),
    ("TABLE_SEARCH", TABLE_SEARCH),
    ("TABLE_SHARE", TABLE_SHARE),
    ("TABLE_SOLID", TABLE_SOLID),
    ("TABLE_SPARKLE", TABLE_SPARKLE),
    ("TABLE_UPLOAD", TABLE_UPLOAD),
    ("TABLE_USER", TABLE_USER),
    ("TABLET", TABLET),
    ("TABLET_SOLID", TABLET_SOLID),
    ("TAG", TAG),
    ("TAG_ALERT", TAG_ALERT),
    ("TAG_BOLT", TAG_BOLT),
    ("TAG_CHECK", TAG_CHECK),
    ("TAG_CLOCK", TAG_CLOCK),
    ("TAG_CLOSE", TAG_CLOSE),
    ("TAG_DOWNLOAD", TAG_DOWNLOAD),
    ("TAG_EDIT", TAG_EDIT),
    ("TAG_GEAR", TAG_GEAR),
    ("TAG_HELP", TAG_HELP),
    ("TAG_LINK", TAG_LINK),
    ("TAG_LOCK", TAG_LOCK),
    ("TAG_MINUS", TAG_MINUS),
    ("TAG_OFF", TAG_OFF),
    ("TAG_PLUS", TAG_PLUS),
    ("TAG_REFRESH", TAG_REFRESH),
    ("TAG_SEARCH", TAG_SEARCH),
    ("TAG_SHARE", TAG_SHARE),
    ("TAG_SOLID", TAG_SOLID),
    ("TAG_SPARKLE", TAG_SPARKLE),
    ("TAG_UPLOAD", TAG_UPLOAD),
    ("TAG_USER", TAG_USER),
    ("TARGET", TARGET),
    ("TAXI", TAXI),
    ("TAXI_SOLID", TAXI_SOLID),
    ("TEAM", TEAM),
    ("TEAPOT", TEAPOT),
    ("TEAPOT_SOLID", TEAPOT_SOLID),
    ("TELEVISION", TELEVISION),
    ("TELEVISION_SOLID", TELEVISION_SOLID),
    ("TEMPLE", TEMPLE),
    ("TEMPLE_SOLID", TEMPLE_SOLID),
    ("TENNIS_BALL", TENNIS_BALL),
    ("TENNIS_BALL_SOLID", TENNIS_BALL_SOLID),
    ("TENT", TENT),
    ("TENT_SOLID", TENT_SOLID),
    ("TERMINAL", TERMINAL),
    ("TERMINAL_SOLID", TERMINAL_SOLID),
    ("TEST_TUBE", TEST_TUBE),
    ("TEST_TUBE_SOLID", TEST_TUBE_SOLID),
    ("TEXT", TEXT),
    ("TEXT_CURSOR", TEXT_CURSOR),
    ("TEXT_SIZE", TEXT_SIZE),
    ("THERMOMETER", THERMOMETER),
    ("THERMOMETER_SOLID", THERMOMETER_SOLID),
    ("THETA", THETA),
    ("THUMBS_DOWN", THUMBS_DOWN),
    ("THUMBS_DOWN_SOLID", THUMBS_DOWN_SOLID),
    ("THUMBS_UP", THUMBS_UP),
    ("THUMBS_UP_SOLID", THUMBS_UP_SOLID),
    ("TICKET", TICKET),
    ("TICKET_SOLID", TICKET_SOLID),
    ("TIE", TIE),
    ("TIE_SOLID", TIE_SOLID),
    ("TIMER", TIMER),
    ("TIMER_SOLID", TIMER_SOLID),
    ("TOASTER", TOASTER),
    ("TOASTER_SOLID", TOASTER_SOLID),
    ("TOGGLE", TOGGLE),
    ("TOGGLE_SOLID", TOGGLE_SOLID),
    ("TOILET", TOILET),
    ("TOILET_SOLID", TOILET_SOLID),
    ("TONGUE", TONGUE),
    ("TONGUE_SOLID", TONGUE_SOLID),
    ("TOOLBOX", TOOLBOX),
    ("TOOLBOX_SOLID", TOOLBOX_SOLID),
    ("TOOTH", TOOTH),
    ("TOOTH_SOLID", TOOTH_SOLID),
    ("TORNADO", TORNADO),
    ("TRAFFIC_CONE", TRAFFIC_CONE),
    ("TRAFFIC_CONE_SOLID", TRAFFIC_CONE_SOLID),
    ("TRAFFIC_LIGHT", TRAFFIC_LIGHT),
    ("TRAFFIC_LIGHT_SOLID", TRAFFIC_LIGHT_SOLID),
    ("TRAIN", TRAIN),
    ("TRAIN_SOLID", TRAIN_SOLID),
    ("TRAM", TRAM),
    ("TRAM_SOLID", TRAM_SOLID),
    ("TRANSLATE", TRANSLATE),
    ("TRAPEZOID", TRAPEZOID),
    ("TRAPEZOID_SOLID", TRAPEZOID_SOLID),
    ("TRASH", TRASH),
    ("TRASH_SOLID", TRASH_SOLID),
    ("TREASURE_CHEST", TREASURE_CHEST),
    ("TREASURE_CHEST_SOLID", TREASURE_CHEST_SOLID),
    ("TREE", TREE),
    ("TREE_SOLID", TREE_SOLID),
    ("TREND_DOWN", TREND_DOWN),
    ("TREND_UP", TREND_UP),
    ("TRIANGLE", TRIANGLE),
    ("TRIANGLE_SOLID", TRIANGLE_SOLID),
    ("TRIPOD", TRIPOD),
    ("TRIPOD_SOLID", TRIPOD_SOLID),
    ("TROPHY", TROPHY),
    ("TROPHY_SOLID", TROPHY_SOLID),
    ("TRUCK", TRUCK),
    ("TRUCK_ALERT", TRUCK_ALERT),
    ("TRUCK_BOLT", TRUCK_BOLT),
    ("TRUCK_CHECK", TRUCK_CHECK),
    ("TRUCK_CLOCK", TRUCK_CLOCK),
    ("TRUCK_CLOSE", TRUCK_CLOSE),
    ("TRUCK_DOWNLOAD", TRUCK_DOWNLOAD),
    ("TRUCK_EDIT", TRUCK_EDIT),
    ("TRUCK_GEAR", TRUCK_GEAR),
    ("TRUCK_HEART", TRUCK_HEART),
    ("TRUCK_HELP", TRUCK_HELP),
    ("TRUCK_LINK", TRUCK_LINK),
    ("TRUCK_LOCK", TRUCK_LOCK),
    ("TRUCK_MINUS", TRUCK_MINUS),
    ("TRUCK_PLUS", TRUCK_PLUS),
    ("TRUCK_REFRESH", TRUCK_REFRESH),
    ("TRUCK_SEARCH", TRUCK_SEARCH),
    ("TRUCK_SHARE", TRUCK_SHARE),
    ("TRUCK_SOLID", TRUCK_SOLID),
    ("TRUCK_SPARKLE", TRUCK_SPARKLE),
    ("TRUCK_STAR", TRUCK_STAR),
    ("TRUCK_UPLOAD", TRUCK_UPLOAD),
    ("TRUCK_USER", TRUCK_USER),
    ("TUK_TUK", TUK_TUK),
    ("TUK_TUK_SOLID", TUK_TUK_SOLID),
    ("TULIP", TULIP),
    ("TULIP_SOLID", TULIP_SOLID),
    ("TURN_DOWN_LEFT", TURN_DOWN_LEFT),
    ("TURN_DOWN_RIGHT", TURN_DOWN_RIGHT),
    ("TURN_LEFT_DOWN", TURN_LEFT_DOWN),
    ("TURN_LEFT_UP", TURN_LEFT_UP),
    ("TURN_RIGHT_DOWN", TURN_RIGHT_DOWN),
    ("TURN_RIGHT_UP", TURN_RIGHT_UP),
    ("TURN_UP_LEFT", TURN_UP_LEFT),
    ("TURN_UP_RIGHT", TURN_UP_RIGHT),
    ("TURTLE", TURTLE),
    ("TURTLE_SOLID", TURTLE_SOLID),
    ("U_TURN", U_TURN),
    ("UMBRELLA", UMBRELLA),
    ("UMBRELLA_OFF", UMBRELLA_OFF),
    ("UMBRELLA_SOLID", UMBRELLA_SOLID),
    ("UNDERLINE", UNDERLINE),
    ("UNDO", UNDO),
    ("UNLOCK", UNLOCK),
    ("UNLOCK_SOLID", UNLOCK_SOLID),
    ("UPLOAD", UPLOAD),
    ("USB", USB),
    ("USB_DRIVE", USB_DRIVE),
    ("USB_DRIVE_SOLID", USB_DRIVE_SOLID),
    ("USER", USER),
    ("USER_ALERT", USER_ALERT),
    ("USER_BOLT", USER_BOLT),
    ("USER_CHECK", USER_CHECK),
    ("USER_CLOCK", USER_CLOCK),
    ("USER_CLOSE", USER_CLOSE),
    ("USER_DOWNLOAD", USER_DOWNLOAD),
    ("USER_EDIT", USER_EDIT),
    ("USER_GEAR", USER_GEAR),
    ("USER_HEART", USER_HEART),
    ("USER_HELP", USER_HELP),
    ("USER_LINE", USER_LINE),
    ("USER_LINK", USER_LINK),
    ("USER_LOCK", USER_LOCK),
    ("USER_MINUS", USER_MINUS),
    ("USER_OFF", USER_OFF),
    ("USER_PLUS", USER_PLUS),
    ("USER_REFRESH", USER_REFRESH),
    ("USER_SEARCH", USER_SEARCH),
    ("USER_SHARE", USER_SHARE),
    ("USER_SPARKLE", USER_SPARKLE),
    ("USER_STAR", USER_STAR),
    ("USER_UPLOAD", USER_UPLOAD),
    ("VAN", VAN),
    ("VAN_SOLID", VAN_SOLID),
    ("VENN_DIAGRAM", VENN_DIAGRAM),
    ("VIDEO", VIDEO),
    ("VIDEO_ALERT", VIDEO_ALERT),
    ("VIDEO_BOLT", VIDEO_BOLT),
    ("VIDEO_CHECK", VIDEO_CHECK),
    ("VIDEO_CLOCK", VIDEO_CLOCK),
    ("VIDEO_CLOSE", VIDEO_CLOSE),
    ("VIDEO_DOWNLOAD", VIDEO_DOWNLOAD),
    ("VIDEO_EDIT", VIDEO_EDIT),
    ("VIDEO_GEAR", VIDEO_GEAR),
    ("VIDEO_HEART", VIDEO_HEART),
    ("VIDEO_HELP", VIDEO_HELP),
    ("VIDEO_LINK", VIDEO_LINK),
    ("VIDEO_LOCK", VIDEO_LOCK),
    ("VIDEO_MINUS", VIDEO_MINUS),
    ("VIDEO_OFF", VIDEO_OFF),
    ("VIDEO_PLUS", VIDEO_PLUS),
    ("VIDEO_REFRESH", VIDEO_REFRESH),
    ("VIDEO_SEARCH", VIDEO_SEARCH),
    ("VIDEO_SHARE", VIDEO_SHARE),
    ("VIDEO_SOLID", VIDEO_SOLID),
    ("VIDEO_SPARKLE", VIDEO_SPARKLE),
    ("VIDEO_STAR", VIDEO_STAR),
    ("VIDEO_UPLOAD", VIDEO_UPLOAD),
    ("VIDEO_USER", VIDEO_USER),
    ("VIRUS", VIRUS),
    ("VIRUS_SOLID", VIRUS_SOLID),
    ("VOICEMAIL", VOICEMAIL),
    ("VOLCANO", VOLCANO),
    ("VOLCANO_SOLID", VOLCANO_SOLID),
    ("VOLLEYBALL", VOLLEYBALL),
    ("VOLLEYBALL_SOLID", VOLLEYBALL_SOLID),
    ("VR_HEADSET", VR_HEADSET),
    ("VR_HEADSET_SOLID", VR_HEADSET_SOLID),
    ("WALK", WALK),
    ("WALKIE_TALKIE", WALKIE_TALKIE),
    ("WALKIE_TALKIE_SOLID", WALKIE_TALKIE_SOLID),
    ("WALLET", WALLET),
    ("WALLET_ALERT", WALLET_ALERT),
    ("WALLET_BOLT", WALLET_BOLT),
    ("WALLET_CHECK", WALLET_CHECK),
    ("WALLET_CLOCK", WALLET_CLOCK),
    ("WALLET_CLOSE", WALLET_CLOSE),
    ("WALLET_DOWNLOAD", WALLET_DOWNLOAD),
    ("WALLET_EDIT", WALLET_EDIT),
    ("WALLET_GEAR", WALLET_GEAR),
    ("WALLET_HEART", WALLET_HEART),
    ("WALLET_HELP", WALLET_HELP),
    ("WALLET_LINK", WALLET_LINK),
    ("WALLET_LOCK", WALLET_LOCK),
    ("WALLET_MINUS", WALLET_MINUS),
    ("WALLET_PLUS", WALLET_PLUS),
    ("WALLET_REFRESH", WALLET_REFRESH),
    ("WALLET_SEARCH", WALLET_SEARCH),
    ("WALLET_SHARE", WALLET_SHARE),
    ("WALLET_SOLID", WALLET_SOLID),
    ("WALLET_SPARKLE", WALLET_SPARKLE),
    ("WALLET_STAR", WALLET_STAR),
    ("WALLET_UPLOAD", WALLET_UPLOAD),
    ("WALLET_USER", WALLET_USER),
    ("WAND", WAND),
    ("WAND_SOLID", WAND_SOLID),
    ("WAREHOUSE", WAREHOUSE),
    ("WAREHOUSE_SOLID", WAREHOUSE_SOLID),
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
    ("WHALE", WHALE),
    ("WHALE_SOLID", WHALE_SOLID),
    ("WHEAT", WHEAT),
    ("WHEELCHAIR", WHEELCHAIR),
    ("WHISTLE", WHISTLE),
    ("WHISTLE_SOLID", WHISTLE_SOLID),
    ("WIFI", WIFI),
    ("WIFI_OFF", WIFI_OFF),
    ("WIND", WIND),
    ("WIND_TURBINE", WIND_TURBINE),
    ("WIND_TURBINE_SOLID", WIND_TURBINE_SOLID),
    ("WINDOW", WINDOW),
    ("WINDOW_ALERT", WINDOW_ALERT),
    ("WINDOW_BOLT", WINDOW_BOLT),
    ("WINDOW_CHECK", WINDOW_CHECK),
    ("WINDOW_CLOCK", WINDOW_CLOCK),
    ("WINDOW_CLOSE", WINDOW_CLOSE),
    ("WINDOW_DOWNLOAD", WINDOW_DOWNLOAD),
    ("WINDOW_EDIT", WINDOW_EDIT),
    ("WINDOW_GEAR", WINDOW_GEAR),
    ("WINDOW_HELP", WINDOW_HELP),
    ("WINDOW_LINK", WINDOW_LINK),
    ("WINDOW_LOCK", WINDOW_LOCK),
    ("WINDOW_MINUS", WINDOW_MINUS),
    ("WINDOW_PLUS", WINDOW_PLUS),
    ("WINDOW_REFRESH", WINDOW_REFRESH),
    ("WINDOW_SEARCH", WINDOW_SEARCH),
    ("WINDOW_SHARE", WINDOW_SHARE),
    ("WINDOW_SOLID", WINDOW_SOLID),
    ("WINDOW_SPARKLE", WINDOW_SPARKLE),
    ("WINDOW_UPLOAD", WINDOW_UPLOAD),
    ("WINDOW_USER", WINDOW_USER),
    ("WINE", WINE),
    ("WINE_SOLID", WINE_SOLID),
    ("WINK", WINK),
    ("WINK_SOLID", WINK_SOLID),
    ("WON", WON),
    ("WRENCH", WRENCH),
    ("WRENCH_SOLID", WRENCH_SOLID),
    ("YEN", YEN),
    ("ZOOM_IN", ZOOM_IN),
    ("ZOOM_OUT", ZOOM_OUT),
];
