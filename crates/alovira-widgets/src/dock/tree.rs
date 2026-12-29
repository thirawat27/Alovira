//! How the panes of a dock lie beside each other, and the text it is saved as.

/// An arrangement of tabs in panes. [`DockArea`](crate::DockArea) shows it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Dock<T> {
    /// One pane.
    Tabs {
        /// What is in it.
        tabs: Vec<T>,
        /// Index of the tab that is shown.
        active: usize,
    },
    /// Two arrangements next to each other.
    Split {
        /// The second one is below the first one, and not beside it.
        stacked: bool,
        /// Share of the first one, from 0 to 1.
        part: f32,
        /// Both of them.
        panes: Box<[Dock<T>; 2]>,
    },
}

impl<T> Default for Dock<T> {
    fn default() -> Self {
        Self::tabs([])
    }
}

/// Where a tab goes in a pane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Spot {
    /// Before the tab with this index.
    Among(usize),
    /// Into a pane of its own, before or after this one.
    Beside { stacked: bool, first: bool },
}

impl<T> Dock<T> {
    /// One pane with tabs, of which the first one is shown.
    pub fn tabs(tabs: impl IntoIterator<Item = T>) -> Self {
        Self::Tabs { tabs: tabs.into_iter().collect(), active: 0 }
    }

    /// Two arrangements side by side. `part` is the share of the left one, from 0 to 1.
    pub fn beside(part: f32, left: Self, right: Self) -> Self {
        Self::Split { stacked: false, part, panes: Box::new([left, right]) }
    }

    /// Two arrangements, one above the other. `part` is the share of the upper one, from 0 to 1.
    pub fn stacked(part: f32, upper: Self, lower: Self) -> Self {
        Self::Split { stacked: true, part, panes: Box::new([upper, lower]) }
    }

    /// Every tab.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        let mut found = Vec::new();
        self.collect(&mut found);
        found.into_iter()
    }

    /// Writes the arrangement down, so that it can be stored. `name` gives every tab a name that
    /// stays the same in later versions of the program.
    ///
    /// ```
    /// use alovira_widgets::Dock;
    ///
    /// let dock = Dock::beside(0.3, Dock::tabs(["files"]), Dock::tabs(["editor", "log"]));
    /// let text = dock.to_text(|tab| tab.to_string());
    /// let again = Dock::from_text(&text, |name| {
    ///     ["files", "editor", "log"].into_iter().find(|tab| *tab == name)
    /// });
    /// assert_eq!(again, Some(dock));
    /// ```
    pub fn to_text(&self, name: impl Fn(&T) -> String) -> String {
        let mut out = String::new();
        self.write(&name, &mut out);
        out
    }

    fn write(&self, name: &impl Fn(&T) -> String, out: &mut String) {
        match self {
            Self::Tabs { tabs, active } => {
                out.push_str(&format!("tabs {} {active}\n", tabs.len()));
                for tab in tabs {
                    out.push_str(&name(tab).replace('\\', "\\\\").replace('\n', "\\n"));
                    out.push('\n');
                }
            }
            Self::Split { stacked, part, panes } => {
                let kind = if *stacked { "stacked" } else { "beside" };
                out.push_str(&format!("{kind} {part}\n"));
                panes.iter().for_each(|p| p.write(name, out));
            }
        }
    }

    /// Reads what [`Dock::to_text`] wrote. `find` returns the tab with a name. Tabs that it does
    /// not know are left out. Returns nothing when the text is damaged or no tab is left.
    pub fn from_text(text: &str, mut find: impl FnMut(&str) -> Option<T>) -> Option<Self> {
        let mut lines = text.split('\n');
        let mut dock = Self::read(&mut lines, &mut find, 0)?;
        dock.tidy();
        dock.iter().next()?;
        Some(dock)
    }

    fn read<'t>(
        lines: &mut impl Iterator<Item = &'t str>,
        find: &mut impl FnMut(&str) -> Option<T>,
        depth: u32,
    ) -> Option<Self> {
        let mut words = lines.next()?.trim_end().split(' ');
        let kind = words.next()?;
        if kind == "tabs" {
            let count: usize = words.next()?.parse().ok()?;
            let wanted: usize = words.next()?.parse().ok()?;
            let mut active = wanted;
            let mut tabs = Vec::new();
            for i in 0..count {
                let name = lines.next()?.trim_end_matches('\r');
                let mut chars = name.chars();
                let mut plain = String::with_capacity(name.len());
                while let Some(c) = chars.next() {
                    plain.push(match c {
                        '\\' if chars.next()? == 'n' => '\n',
                        c => c,
                    });
                }
                match find(&plain) {
                    Some(tab) => tabs.push(tab),
                    // Those behind it move up.
                    None if i < wanted => active -= 1,
                    None => {}
                }
            }
            active = active.min(tabs.len().saturating_sub(1));
            return Some(Self::Tabs { tabs, active });
        }
        let stacked = match kind {
            "stacked" => true,
            "beside" => false,
            _ => return None,
        };
        let part: f32 = words.next()?.parse().ok()?;
        // Deeper than any path to a pane.
        if !part.is_finite() || depth >= 60 {
            return None;
        }
        let mut pane = || Self::read(lines, find, depth + 1);
        let panes = Box::new([pane()?, pane()?]);
        Some(Self::Split { stacked, part: part.clamp(0.0, 1.0), panes })
    }

    fn collect<'t>(&'t self, found: &mut Vec<&'t T>) {
        match self {
            Self::Tabs { tabs, .. } => found.extend(tabs),
            Self::Split { panes, .. } => panes.iter().for_each(|p| p.collect(found)),
        }
    }

    /// Adds a tab to the first pane and shows it.
    pub fn add(&mut self, tab: T) {
        match self {
            Self::Tabs { tabs, active } => {
                *active = tabs.len();
                tabs.push(tab);
            }
            Self::Split { panes, .. } => panes[0].add(tab),
        }
    }

    /// The pane at the end of a path. A path starts as 1, and every step doubles it and adds 1 for
    /// the second half.
    fn pane(&mut self, path: u64) -> Option<&mut Self> {
        let mut at = self;
        for step in (0..path.checked_ilog2()?).rev() {
            let Self::Split { panes, .. } = at else { return None };
            at = &mut panes[(path >> step & 1) as usize];
        }
        Some(at)
    }

    /// Where the first tab is that is wanted, below the pane at `path`.
    pub(super) fn find(&self, path: u64, wanted: &dyn Fn(&T) -> bool) -> Option<(u64, usize)> {
        match self {
            Self::Tabs { tabs, .. } => Some((path, tabs.iter().position(wanted)?)),
            Self::Split { panes, .. } => {
                let [a, b] = &**panes;
                a.find(2 * path, wanted).or_else(|| b.find(2 * path + 1, wanted))
            }
        }
    }

    pub(super) fn take(&mut self, path: u64, index: usize) -> Option<T> {
        let Self::Tabs { tabs, active } = self.pane(path)? else { return None };
        let tab = (index < tabs.len()).then(|| tabs.remove(index))?;
        if index < *active || *active >= tabs.len() {
            *active = active.saturating_sub(1);
        }
        Some(tab)
    }

    fn put(&mut self, path: u64, spot: Spot, tab: T) {
        let Some(pane) = self.pane(path) else { return self.add(tab) };
        match spot {
            Spot::Among(index) => {
                if let Self::Tabs { tabs, active } = pane {
                    *active = index.min(tabs.len());
                    tabs.insert(*active, tab);
                }
            }
            Spot::Beside { stacked, first } => {
                let old = std::mem::take(pane);
                let new = Self::tabs([tab]);
                let panes = Box::new(if first { [new, old] } else { [old, new] });
                *pane = Self::Split { stacked, part: 0.5, panes };
            }
        }
    }

    /// Moves a tab from one pane to another.
    pub(super) fn move_tab(&mut self, (from, index): (u64, usize), (to, mut spot): (u64, Spot)) {
        let Some(tab) = self.take(from, index) else { return };
        if let Spot::Among(i) = &mut spot
            && from == to
            && *i > index
        {
            *i -= 1;
        }
        self.put(to, spot, tab);
        self.tidy();
    }

    /// Removes panes with nothing in them.
    pub(super) fn tidy(&mut self) {
        let Self::Split { panes, .. } = self else { return };
        panes.iter_mut().for_each(Self::tidy);
        let empty = |p: &Self| matches!(p, Self::Tabs { tabs, .. } if tabs.is_empty());
        if let Some(i) = panes.iter().position(empty) {
            *self = std::mem::take(&mut panes[1 - i]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dock() -> Dock<char> {
        Dock::beside(
            0.5,
            Dock::tabs(['a', 'b']),
            Dock::stacked(0.5, Dock::tabs(['c']), Dock::tabs(['d'])),
        )
    }

    #[test]
    fn a_tab_that_leaves_an_empty_pane_takes_it_along() {
        let mut d = dock();
        d.move_tab((6, 0), (2, Spot::Among(1)));
        let left = Dock::Tabs { tabs: vec!['a', 'c', 'b'], active: 1 };
        assert_eq!(d, Dock::beside(0.5, left, Dock::tabs(['d'])));
    }

    #[test]
    fn a_tab_gets_a_pane_of_its_own() {
        let mut d = dock();
        d.move_tab((2, 0), (7, Spot::Beside { stacked: false, first: true }));
        let lower = Dock::beside(0.5, Dock::tabs(['a']), Dock::tabs(['d']));
        let right = Dock::stacked(0.5, Dock::tabs(['c']), lower);
        assert_eq!(d, Dock::beside(0.5, Dock::tabs(['b']), right));
        assert_eq!(d.iter().collect::<String>(), "bcad");
    }

    #[test]
    fn a_tab_moves_within_its_pane() {
        let mut d = Dock::tabs(['a', 'b', 'c']);
        d.move_tab((1, 0), (1, Spot::Among(2)));
        assert_eq!(d.iter().collect::<String>(), "bac");
        d.move_tab((1, 2), (1, Spot::Among(0)));
        assert_eq!(d, Dock::Tabs { tabs: vec!['c', 'b', 'a'], active: 0 });
    }

    #[test]
    fn nothing_gets_lost_when_all_tabs_leave() {
        let mut d = dock();
        for _ in 0..4 {
            // The first tab, wherever it is.
            let path =
                (0..4).map(|n| 1 << n).find(|p| matches!(d.pane(*p), Some(Dock::Tabs { .. })));
            assert!(d.take(path.expect("a pane"), 0).is_some());
            d.tidy();
        }
        assert_eq!(d, Dock::default());
        d.add('x');
        assert_eq!(d.iter().count(), 1);
    }

    #[test]
    fn paths_that_lead_nowhere_do_nothing() {
        let mut d = dock();
        for path in [0, 4, 24, u64::MAX] {
            assert!(d.pane(path).is_none());
            d.move_tab((path, 0), (2, Spot::Among(0)));
        }
        assert_eq!(d, dock());
    }
}
