//! What widgets say by themselves, in the language of the program.

/// What widgets say by themselves. Everything else comes from the program.
///
/// ```
/// use alovira_core::{Theme, Words};
///
/// let mut theme = Theme::default();
/// theme.words = &Words::THAI;
///
/// // Another language. What is missing here stays English.
/// static GERMAN: Words = {
///     let mut words = Words::ENGLISH;
///     words.search = "Suchen";
///     words.close = "Schließen";
///     words
/// };
/// theme.words = &GERMAN;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Words {
    /// Months and days, and how years are counted.
    pub calendar: CalendarNames,
    /// Hint of a field that searches.
    pub search: &'static str,
    /// A search without a result.
    pub nothing_found: &'static str,
    /// A table without rows.
    pub nothing_here: &'static str,
    /// Closes a window or a message. The name of a tab may follow.
    pub close: &'static str,
    /// Makes a window as large as the screen.
    pub maximize: &'static str,
    /// Hides a window in the bar of the system.
    pub minimize: &'static str,
    /// Leaves only the title of a window.
    pub fold: &'static str,
    /// Shows a folded window again.
    pub unfold: &'static str,
    /// Takes something away. Its name follows.
    pub remove: &'static str,
    /// Empties a field.
    pub clear_text: &'static str,
    /// The line between two panes.
    pub divider: &'static str,
    /// A button that opens a menu and has no name.
    pub menu: &'static str,
    /// One page back.
    pub previous_page: &'static str,
    /// One page on.
    pub next_page: &'static str,
    /// Makes a number smaller.
    pub decrease: &'static str,
    /// Makes a number larger.
    pub increase: &'static str,
    /// A style of text.
    pub bold: &'static str,
    /// A style of text.
    pub italic: &'static str,
    /// A style of text.
    pub underline: &'static str,
    /// A style of text.
    pub strikethrough: &'static str,
    /// A style of text.
    pub code: &'static str,
    /// A wheel of a clock.
    pub hour: &'static str,
    /// A wheel of a clock.
    pub minute: &'static str,
    /// A bar that shows how far something is.
    pub progress: &'static str,
    /// A task or a step that is behind the user.
    pub done: &'static str,
    /// A task that is still open.
    pub not_done: &'static str,
    /// A column whose smallest value comes first.
    pub ascending: &'static str,
    /// A column whose largest value comes first.
    pub descending: &'static str,
    /// The lower end of a range. It follows the name of the slider.
    pub from: &'static str,
    /// The upper end of a range. It follows the name of the slider.
    pub to: &'static str,
    /// A part of a color.
    pub hue: &'static str,
    /// A part of a color.
    pub saturation: &'static str,
    /// A part of a color.
    pub brightness: &'static str,
    /// A part of a color.
    pub opacity: &'static str,
    /// Puts something on the clipboard, whose text follows.
    pub copy: &'static str,
    /// It is on the clipboard now.
    pub copied: &'static str,
    /// Puts the selected text on the clipboard and takes it out.
    pub cut: &'static str,
    /// Puts in what is on the clipboard.
    pub paste: &'static str,
    /// Selects the whole text.
    pub select_all: &'static str,
    /// Puts something into a list. Its name follows.
    pub add: &'static str,
    /// Puts everything into a list.
    pub add_all: &'static str,
    /// Takes everything out of a list.
    pub remove_all: &'static str,
    /// Empties a place to draw on.
    pub clear: &'static str,
    /// One step back in a tour.
    pub back: &'static str,
    /// One step on in a tour.
    pub next: &'static str,
    /// Ends a tour at its last step.
    pub finish: &'static str,
    /// Below the days that are left.
    pub days: &'static str,
    /// Below the hours that are left.
    pub hours: &'static str,
    /// Below the minutes that are left.
    pub minutes: &'static str,
    /// Below the seconds that are left.
    pub seconds: &'static str,
    /// How hard a password is to guess, from the easiest on.
    pub weak: &'static str,
    /// The next step after `weak`.
    pub fair: &'static str,
    /// The next step after `fair`.
    pub good: &'static str,
    /// The hardest one.
    pub strong: &'static str,
    /// Stands for the font that is used when none is chosen.
    pub usual_font: &'static str,
    /// Asks for the keys of a shortcut.
    pub press_keys: &'static str,
    /// Stands where no shortcut is set.
    pub no_shortcut: &'static str,
    /// Starts to play something.
    pub play: &'static str,
    /// Stops it for a while.
    pub pause: &'static str,
    /// The one before this one.
    pub previous: &'static str,
    /// Makes everything on a canvas larger.
    pub zoom_in: &'static str,
    /// Makes everything on a canvas smaller.
    pub zoom_out: &'static str,
    /// Shows all of a canvas.
    pub show_all: &'static str,
    /// What something cost at first, in a chart of prices.
    pub opened: &'static str,
    /// The most it cost.
    pub highest: &'static str,
    /// The least it cost.
    pub lowest: &'static str,
    /// What it cost in the end.
    pub closed: &'static str,
    /// Hint of a field that hides the rows of a table that do not fit.
    pub filter: &'static str,
    /// Below a field that must not be empty.
    pub needed: &'static str,
    /// Below a field with too few letters. `{}` is the least number of them.
    pub too_short: &'static str,
    /// Below a field with too many letters. `{}` is the largest number of them.
    pub too_long: &'static str,
    /// Below a field for an email address with something else in it.
    pub no_email: &'static str,
    /// Below a field for a number. Each `{}` is a limit.
    pub out_of_range: &'static str,
    /// Gives something its usual value again.
    pub reset: &'static str,
    /// A page of a document. Its number follows.
    pub page: &'static str,
    /// Goes to the next place that was found.
    pub find_next: &'static str,
    /// Goes to the place that was found before.
    pub find_previous: &'static str,
    /// Tells large and small letters apart.
    pub match_case: &'static str,
    /// Hint of a field with what comes instead of what was found.
    pub replace_with: &'static str,
    /// Puts something else in place of what was found.
    pub replace: &'static str,
    /// The same everywhere.
    pub replace_all: &'static str,
    /// The sum of all others in a table.
    pub total: &'static str,
    /// A condition: exactly this.
    pub is: &'static str,
    /// A condition: anything but this.
    pub is_not: &'static str,
    /// A condition: this is somewhere in it.
    pub contains: &'static str,
    /// A condition for a number.
    pub more_than: &'static str,
    /// A condition for a number.
    pub less_than: &'static str,
    /// A condition: there is nothing.
    pub is_empty: &'static str,
    /// All conditions must be true.
    pub match_all: &'static str,
    /// One condition that is true is enough.
    pub match_any: &'static str,
    /// A key for the room between words.
    pub space: &'static str,
    /// A key for the other signs of a keyboard.
    pub shift: &'static str,
    /// A key that ends what is typed.
    pub enter: &'static str,
    /// Leads to the last message of a conversation.
    pub newest: &'static str,
    /// Sends a message.
    pub send: &'static str,
    /// Ends something that goes on.
    pub stop: &'static str,
    /// Puts files to a message.
    pub attach: &'static str,
    /// Lets something be done.
    pub allow: &'static str,
    /// Does not let something be done.
    pub deny: &'static str,
    /// A step that goes on now.
    pub running: &'static str,
    /// A step that went wrong.
    pub failed: &'static str,
    /// A week of a year. `{}` is its number, and the year follows.
    pub week: &'static str,
    /// Three months of a year. `{}` is their number, and the year follows.
    pub quarter: &'static str,
    /// Lets a screen reader into a page of a browser.
    pub screen_reader: &'static str,
}

impl Words {
    /// English.
    pub const ENGLISH: Self = Self {
        calendar: CalendarNames::ENGLISH,
        search: "Search",
        nothing_found: "Nothing found",
        nothing_here: "Nothing here",
        close: "Close",
        maximize: "Maximize",
        minimize: "Minimize",
        fold: "Fold",
        unfold: "Unfold",
        remove: "Remove",
        clear_text: "Clear text",
        divider: "Divider",
        menu: "Menu",
        previous_page: "Previous page",
        next_page: "Next page",
        decrease: "Decrease",
        increase: "Increase",
        bold: "Bold",
        italic: "Italic",
        underline: "Underline",
        strikethrough: "Strikethrough",
        code: "Code",
        hour: "Hour",
        minute: "Minute",
        progress: "Progress",
        done: "done",
        not_done: "not done",
        ascending: "ascending",
        descending: "descending",
        from: "from",
        to: "to",
        hue: "Hue",
        saturation: "Saturation",
        brightness: "Brightness",
        opacity: "Opacity",
        copy: "Copy",
        copied: "Copied",
        cut: "Cut",
        paste: "Paste",
        select_all: "Select all",
        add: "Add",
        add_all: "Add all",
        remove_all: "Remove all",
        clear: "Clear",
        back: "Back",
        next: "Next",
        finish: "Done",
        days: "days",
        hours: "hours",
        minutes: "minutes",
        seconds: "seconds",
        weak: "Weak",
        fair: "Fair",
        good: "Good",
        strong: "Strong",
        usual_font: "Usual font",
        press_keys: "Press the keys",
        no_shortcut: "No shortcut",
        play: "Play",
        pause: "Pause",
        previous: "Previous",
        zoom_in: "Zoom in",
        zoom_out: "Zoom out",
        show_all: "Show all",
        opened: "Open",
        highest: "High",
        lowest: "Low",
        closed: "Close",
        filter: "Filter",
        needed: "This is needed",
        too_short: "At least {} characters",
        too_long: "At most {} characters",
        no_email: "This is no email address",
        out_of_range: "A number from {} to {}",
        reset: "Reset",
        page: "Page",
        find_next: "Next match",
        find_previous: "Previous match",
        match_case: "Match case",
        replace_with: "Replace with",
        replace: "Replace",
        replace_all: "Replace all",
        total: "Total",
        is: "is",
        is_not: "is not",
        contains: "contains",
        more_than: "is more than",
        less_than: "is less than",
        is_empty: "is empty",
        match_all: "All of these",
        match_any: "Any of these",
        space: "Space",
        shift: "Shift",
        enter: "Enter",
        newest: "Newest message",
        send: "Send",
        stop: "Stop",
        attach: "Attach files",
        allow: "Allow",
        deny: "Deny",
        running: "running",
        failed: "failed",
        week: "Week {}",
        quarter: "Q{}",
        screen_reader: "Turn on the screen reader for this page",
    };

    /// Thai, with years of the Buddhist Era.
    pub const THAI: Self = Self {
        calendar: CalendarNames::THAI,
        search: "ค้นหา",
        nothing_found: "ไม่พบสิ่งที่ค้นหา",
        nothing_here: "ยังไม่มีข้อมูล",
        close: "ปิด",
        maximize: "ขยายเต็มจอ",
        minimize: "ย่อหน้าต่าง",
        fold: "พับ",
        unfold: "กางออก",
        remove: "ลบ",
        clear_text: "ล้างข้อความ",
        divider: "เส้นแบ่ง",
        menu: "เมนู",
        previous_page: "หน้าก่อน",
        next_page: "หน้าถัดไป",
        decrease: "ลด",
        increase: "เพิ่ม",
        bold: "ตัวหนา",
        italic: "ตัวเอียง",
        underline: "ขีดเส้นใต้",
        strikethrough: "ขีดฆ่า",
        code: "โค้ด",
        hour: "ชั่วโมง",
        minute: "นาที",
        progress: "ความคืบหน้า",
        done: "เสร็จแล้ว",
        not_done: "ยังไม่เสร็จ",
        ascending: "เรียงจากน้อยไปมาก",
        descending: "เรียงจากมากไปน้อย",
        from: "ตั้งแต่",
        to: "ถึง",
        hue: "เฉดสี",
        saturation: "ความอิ่มสี",
        brightness: "ความสว่าง",
        opacity: "ความทึบ",
        copy: "คัดลอก",
        copied: "คัดลอกแล้ว",
        cut: "ตัด",
        paste: "วาง",
        select_all: "เลือกทั้งหมด",
        add: "เพิ่ม",
        add_all: "เพิ่มทั้งหมด",
        remove_all: "นำออกทั้งหมด",
        clear: "ล้าง",
        back: "ย้อนกลับ",
        next: "ถัดไป",
        finish: "เสร็จสิ้น",
        days: "วัน",
        hours: "ชั่วโมง",
        minutes: "นาที",
        seconds: "วินาที",
        weak: "เดาง่าย",
        fair: "พอใช้",
        good: "ดี",
        strong: "เดายาก",
        usual_font: "ฟอนต์ปกติ",
        press_keys: "กดปุ่มที่ต้องการ",
        no_shortcut: "ยังไม่ได้ตั้งปุ่มลัด",
        play: "เล่น",
        pause: "หยุดชั่วคราว",
        previous: "ก่อนหน้า",
        zoom_in: "ขยาย",
        zoom_out: "ย่อ",
        show_all: "แสดงทั้งหมด",
        opened: "เปิด",
        highest: "สูงสุด",
        lowest: "ต่ำสุด",
        closed: "ปิด",
        filter: "กรอง",
        needed: "ต้องกรอกช่องนี้",
        too_short: "ต้องมีอย่างน้อย {} ตัวอักษร",
        too_long: "ต้องไม่เกิน {} ตัวอักษร",
        no_email: "อีเมลนี้ไม่ถูกต้อง",
        out_of_range: "ต้องเป็นตัวเลขตั้งแต่ {} ถึง {}",
        reset: "คืนค่าเดิม",
        page: "หน้า",
        find_next: "จุดถัดไป",
        find_previous: "จุดก่อนหน้า",
        match_case: "แยกตัวพิมพ์เล็กใหญ่",
        replace_with: "แทนที่ด้วย",
        replace: "แทนที่",
        replace_all: "แทนที่ทั้งหมด",
        total: "รวม",
        is: "เท่ากับ",
        is_not: "ไม่เท่ากับ",
        contains: "มีคำว่า",
        more_than: "มากกว่า",
        less_than: "น้อยกว่า",
        is_empty: "ว่างอยู่",
        match_all: "ตรงทุกข้อ",
        match_any: "ตรงอย่างน้อยหนึ่งข้อ",
        space: "เว้นวรรค",
        shift: "Shift",
        enter: "Enter",
        newest: "ข้อความล่าสุด",
        send: "ส่ง",
        stop: "หยุด",
        attach: "แนบไฟล์",
        allow: "อนุญาต",
        deny: "ไม่อนุญาต",
        running: "กำลังทำ",
        failed: "ล้มเหลว",
        week: "สัปดาห์ที่ {}",
        quarter: "ไตรมาส {}",
        screen_reader: "เปิดใช้โปรแกรมอ่านหน้าจอกับหน้านี้",
    };
}

/// Words of a calendar, and how it counts years.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CalendarNames {
    /// Months, from January.
    pub months: [&'static str; 12],
    /// Short months.
    pub short_months: [&'static str; 12],
    /// Days of the week, from Monday.
    pub weekdays: [&'static str; 7],
    /// What is added to the year: 543 for the Buddhist Era.
    pub year_offset: i32,
    /// Names of the buttons for the month before and after.
    pub turn: [&'static str; 2],
}

impl CalendarNames {
    /// English, with years of the Common Era.
    pub const ENGLISH: Self = Self {
        months: [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
        short_months: [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ],
        weekdays: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
        year_offset: 0,
        turn: ["Previous month", "Next month"],
    };

    /// Thai, with years of the Buddhist Era.
    pub const THAI: Self = Self {
        months: [
            "มกราคม",
            "กุมภาพันธ์",
            "มีนาคม",
            "เมษายน",
            "พฤษภาคม",
            "มิถุนายน",
            "กรกฎาคม",
            "สิงหาคม",
            "กันยายน",
            "ตุลาคม",
            "พฤศจิกายน",
            "ธันวาคม",
        ],
        short_months: [
            "ม.ค.",
            "ก.พ.",
            "มี.ค.",
            "เม.ย.",
            "พ.ค.",
            "มิ.ย.",
            "ก.ค.",
            "ส.ค.",
            "ก.ย.",
            "ต.ค.",
            "พ.ย.",
            "ธ.ค.",
        ],
        weekdays: ["จ.", "อ.", "พ.", "พฤ.", "ศ.", "ส.", "อา."],
        year_offset: 543,
        turn: ["เดือนก่อน", "เดือนถัดไป"],
    };
}
