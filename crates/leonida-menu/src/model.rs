//! The menu itself: pages of items, the cursor and its back stack, and what
//! a key does to them. No drawing and no platform: a [`Backend`] holds the
//! values the items show and does what they ask, and [`Menu::view`] says
//! what is to be drawn.

/// An item's name, by which the backend knows it.
pub type Id = &'static str;

/// What an item is.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// Opens the page of that index.
    Submenu(usize),
    /// On or off; Enter flips it.
    Toggle,
    /// A number between `min` and `max`, moved by `step` with Left and Right.
    Number {
        min: f64,
        max: f64,
        step: f64,
        decimals: u8,
        suffix: &'static str,
    },
    /// One of these, cycled with Left and Right (round).
    Choice(&'static [&'static str]),
    /// Does something once, on Enter.
    Action,
    /// A group title: not focusable, skipped by Up/Down.
    Header,
}

/// The stars after a row's label: what is new or still open in this release. Any of the four can combine; a row
/// with none has no star. Cleared by setting every item back to [`Badge::NONE`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Badge(u8);

impl Badge {
    pub const NONE: Badge = Badge(0);
    /// Green: new, and what it calls was checked (a native of the game's table, or a unit test).
    pub const NEW: Badge = Badge(1);
    /// Orange: new or changed, and it needs testing in the game.
    pub const TEST: Badge = Badge(2);
    /// Red: broken (it failed or crashed in the game).
    pub const BROKEN: Badge = Badge(4);
    /// Grey: pending, waiting on something (a disabled row awaiting verification, or a feature not built yet).
    pub const PENDING: Badge = Badge(8);

    /// Both sets of stars.
    pub const fn with(self, other: Badge) -> Badge {
        Badge(self.0 | other.0)
    }

    pub const fn has(self, other: Badge) -> bool {
        self.0 & other.0 == other.0 && other.0 != 0
    }

    pub const fn is_none(self) -> bool {
        self.0 == 0
    }
}

/// One line of a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: Id,
    pub label: &'static str,
    /// The line under the menu while the item is selected.
    pub help: &'static str,
    pub kind: Kind,
    /// A group title: drawn, not focusable.
    pub header: bool,
    /// Kept on a searchable page while a filter is typed (Give to, loadout).
    pub pinned: bool,
    /// Hidden while a filter is typed (e.g. the Current vehicle group).
    pub hide_when_searching: bool,
    /// The star drawn after the label.
    pub badge: Badge,
}

impl Item {
    pub const fn new(id: Id, label: &'static str, help: &'static str, kind: Kind) -> Item {
        Item {
            id,
            label,
            help,
            kind,
            header: false,
            pinned: false,
            hide_when_searching: false,
            badge: Badge::NONE,
        }
    }

    pub const fn header(id: Id, label: &'static str) -> Item {
        Item {
            id,
            label,
            help: "",
            kind: Kind::Header,
            header: true,
            pinned: false,
            hide_when_searching: false,
            badge: Badge::NONE,
        }
    }

    pub const fn pinned(mut self) -> Item {
        self.pinned = true;
        self
    }

    /// A green star: new, checked.
    pub const fn new_ok(mut self) -> Item {
        self.badge = self.badge.with(Badge::NEW);
        self
    }

    /// An orange star: new or changed, test it in the game.
    pub const fn new_test(mut self) -> Item {
        self.badge = self.badge.with(Badge::TEST);
        self
    }

    /// A red star: broken in the game.
    pub const fn broken(mut self) -> Item {
        self.badge = self.badge.with(Badge::BROKEN);
        self
    }

    /// A grey star: pending (disabled until it can be verified, or not built yet).
    pub const fn pending(mut self) -> Item {
        self.badge = self.badge.with(Badge::PENDING);
        self
    }

    pub const fn hide_when_searching(mut self) -> Item {
        self.hide_when_searching = true;
        self
    }
}

/// A page: its caption (in the bar under the banner) and its items.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub title: &'static str,
    pub items: Vec<Item>,
    /// Letters type a filter over the labels and ids (a long list: vehicles, weapons, peds).
    pub searchable: bool,
    /// A root tab (the first `tabs` pages in order). Sub pages leave this false.
    pub tab: bool,
}

/// An item's value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Number(f64),
    Index(usize),
    /// An action's (or a submenu's): nothing.
    None,
}

/// Holds the values and does what the items ask.
pub trait Backend {
    /// The value item `id` shows now.
    fn value(&self, id: Id) -> Value;
    /// Item `id` was given `value` (a flipped toggle, a moved number, a
    /// chosen option, `Value::None` for an action). `Ok` with an optional
    /// line to show, or `Err` with why it did not happen.
    fn set(&mut self, id: Id, value: Value) -> Result<Option<String>, String>;
    /// `Err` with the reason when item `id` cannot work in this build or run
    /// (it is shown dimmed, and selecting it shows the reason).
    fn available(&self, id: Id) -> Result<(), String>;
}

/// The start of the note on a row that may not work in this run.
pub const MAY_NOT_WORK: &str = "May not work here: ";

/// Whether a reason is the game still loading (the menu opened before the game's code was set up): no star then.
fn still_loading(why: &str) -> bool {
    why.starts_with("Not yet") || why.starts_with("Not available")
}

/// v0.5.8, the owner's rule: no row is greyed out. A row that cannot work in this run (why is Some) gets an orange
/// star, unless the game is only still loading.
pub fn unsure_badge(badge: Badge, why: Option<&str>) -> Badge {
    match why {
        Some(w) if !still_loading(w) => badge.with(Badge::TEST),
        _ => badge,
    }
}

/// The footer note of a row that may not work: the reason, after [MAY_NOT_WORK] unless the game is still loading.
pub fn unsure_note(why: &str) -> String {
    if still_loading(why) {
        why.to_owned()
    } else {
        format!("{MAY_NOT_WORK}{why}")
    }
}

/// What the player asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Input {
    /// Open or close the menu.
    Toggle,
    Up,
    Down,
    Left,
    Right,
    Select,
    Back,
    /// A character typed into a searchable page's filter.
    Type(char),
    /// Next root tab (Tab, numpad 9, pad RB on release).
    TabNext,
    /// Previous root tab (Shift+Tab, numpad 7, pad LB).
    TabPrev,
    /// Jump to the next first-letter group (pad Y, long lists).
    LetterJump,
}

/// Where the cursor is on one page of the stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cursor {
    page: usize,
    selected: usize,
    /// The first item shown.
    scroll: usize,
}

/// What a row shows on its right.
#[derive(Clone, Debug, PartialEq)]
pub enum Right {
    Nothing,
    /// `>`: the item opens a page.
    Submenu,
    /// A box, filled when on.
    Toggle(bool),
    /// A number or an option, between `<` and `>` while selected.
    Value(String),
    /// A numeric slider (the value as a fraction of its range, tick count, and the text).
    Slider {
        frac: f32,
        ticks: u32,
        text: String,
    },
    /// A short choice drawn as a segmented control.
    Segment {
        opts: &'static [&'static str],
        index: usize,
    },
}

/// One row as drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub label: String,
    pub right: Right,
    /// Dimmed when not.
    pub enabled: bool,
    pub group_header: bool,
    pub chip: Option<String>,
    /// Byte ranges of the label to highlight as a search match.
    pub match_ranges: Vec<(usize, usize)>,
    pub badge: Badge,
}

/// The kind of footer line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FooterKind {
    Help,
    Success,
    Warn,
    Error,
    Working,
}

/// A searchable page's filter, as drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchView {
    pub query: String,
    pub total: usize,
    pub shown: usize,
    /// "models" or "weapons", for the placeholder and the empty state.
    pub noun: &'static str,
}

/// One icon tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabView {
    pub name: &'static str,
    pub enabled: bool,
    /// Every star on the tab's page or the pages it opens.
    pub badge: Badge,
}

/// How the hint bar is labelled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HintMode {
    List,
    Slider,
    Search,
}

/// Everything there is to draw.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    /// The caption on the left of the section bar (the page title, not upper-cased).
    pub caption: String,
    /// The parent page's title when this is a sub page.
    pub crumb: Option<String>,
    /// `selected / count`, or `shown of total` / `N models` on a searchable page.
    pub counter: String,
    /// The rows shown (at most [`Menu::visible`], or one less when the search field is on).
    pub rows: Vec<Row>,
    /// Which of them is selected.
    pub highlight: usize,
    pub more_above: bool,
    pub more_below: bool,
    /// The line under the rows: the item's help, the backend's answer, or
    /// why the item is not available.
    pub footer: String,
    pub footer_kind: FooterKind,
    /// The footer is a warning or an error (kept for older tests).
    pub footer_warns: bool,
    /// How deep the cursor is (0: a root tab).
    pub depth: usize,
    /// The page shown and its first row: when either changes the
    /// highlight jumps instead of sliding.
    pub page: usize,
    pub scroll: usize,
    /// `Some` on a searchable page.
    pub search: Option<SearchView>,
    pub tabs: Vec<TabView>,
    pub tab: usize,
    pub hint: HintMode,
    /// The header status chip is Ready when set.
    pub ready: bool,
    /// How much of an error/warning countdown remains (1 = full, 0 = gone), when it has one.
    pub footer_progress: Option<f32>,
    /// 0-1 fade of a footer message in its last 500 ms.
    pub footer_fade: f32,
    /// The picture box under the menu, while a vehicle or weapon row is highlighted (Settings > Previews).
    pub preview: Option<PreviewView>,
}

/// What the preview box shows: the highlighted spawn row's name and the picture it looks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewView {
    pub kind: crate::picture::Kind,
    /// The row's label.
    pub caption: String,
    /// The picture's file name without extension ([`crate::picture`]).
    pub key: String,
}

impl PreviewView {
    /// The box for `item`, if it is a vehicle or weapon spawn row.
    pub fn of(item: &Item) -> Option<PreviewView> {
        use crate::picture::{Kind, slug};
        let (kind, key) = if let Some(model) = item.id.strip_prefix(crate::tree::MODEL_PREFIX) {
            (Kind::Vehicle, model.to_ascii_lowercase())
        } else if item.id.starts_with(crate::tree::WEAPON_PREFIX) {
            (Kind::Weapon, slug(item.label))
        } else {
            return None;
        };
        Some(PreviewView {
            kind,
            caption: item.label.to_owned(),
            key,
        })
    }
}

/// The menu: its pages and where the cursor is.
pub struct Menu {
    pages: Vec<Page>,
    stack: Vec<Cursor>,
    /// Remembered cursor on each root tab, so a tab switch returns to the same row.
    tab_at: Vec<Cursor>,
    /// How many leading pages are root tabs.
    tabs: usize,
    open: bool,
    /// Rows shown at once (the list area; a searchable page uses one row for the field).
    visible: usize,
    /// The backend's last answer, with when it arrived (errors last 10 s).
    message: Option<(String, FooterKind, std::time::Instant)>,
    /// The filter typed on a searchable page (cleared when leaving the page).
    filter: String,
}

impl Menu {
    /// A closed menu on the first tab, showing `visible` rows at once.
    /// Consecutive `Page::tab` pages at the start of `pages` are the icon tabs; if none are marked,
    /// page 0 is the only tab (unit tests).
    pub fn new(pages: Vec<Page>, visible: usize) -> Menu {
        assert!(!pages.is_empty(), "a menu has a first page");
        let tabs = pages
            .iter()
            .take_while(|p| p.tab)
            .count()
            .max(1)
            .min(pages.len());
        let tab_at = (0..tabs)
            .map(|page| Cursor {
                page,
                selected: 0,
                scroll: 0,
            })
            .collect();
        let mut m = Menu {
            pages,
            stack: vec![Cursor {
                page: 0,
                selected: 0,
                scroll: 0,
            }],
            tab_at,
            tabs,
            open: false,
            visible: visible.max(1),
            message: None,
            filter: String::new(),
        };
        m.land_on_selectable();
        m
    }

    fn is_tab(&self, page: usize) -> bool {
        page < self.tabs
    }

    fn list_visible(&self) -> usize {
        if self.page().searchable {
            self.visible.saturating_sub(1).max(1)
        } else {
            self.visible
        }
    }

    /// Drops a footer message whose lifetime has ended.
    pub fn expire(&mut self, now: std::time::Instant) {
        if let Some((_, kind, at)) = &self.message {
            let life = match kind {
                FooterKind::Error | FooterKind::Warn => std::time::Duration::from_secs(10),
                FooterKind::Success => std::time::Duration::from_secs(4),
                FooterKind::Help | FooterKind::Working => return,
            };
            // A warning tied to a disabled row (no press) is refreshed in view(); timed ones expire.
            if *kind == FooterKind::Warn && at.elapsed() < life {
                return;
            }
            if now.duration_since(*at) >= life {
                self.message = None;
            }
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Replaces the pages (the Lua mods' pages come and go at a reload).
    /// Cursors on pages from `volatile` on are left (the stack pops back to
    /// the first page that is not one of those); the others stay where
    /// they were, kept inside their page.
    pub fn replace_pages(&mut self, pages: Vec<Page>, volatile: usize) {
        assert!(!pages.is_empty(), "a menu has a first page");
        self.pages = pages;
        while self.stack.len() > 1
            && self
                .stack
                .last()
                .is_some_and(|c| c.page >= volatile || c.page >= self.pages.len())
        {
            self.stack.pop();
        }
        for c in &mut self.stack {
            let count = self.pages.get(c.page).map_or(0, |p| p.items.len());
            c.selected = c.selected.min(count.saturating_sub(1));
            c.scroll = c.scroll.min(c.selected);
        }
        self.scroll_to_selection();
        self.message = None;
    }

    /// Shows `line` in the footer (an error stays 10 s and is not cleared by moving the cursor).
    pub fn show(&mut self, line: String, warns: bool) {
        let kind = if warns {
            FooterKind::Error
        } else {
            FooterKind::Success
        };
        self.message = Some((line, kind, std::time::Instant::now()));
    }

    pub fn show_kind(&mut self, line: String, kind: FooterKind) {
        self.message = Some((line, kind, std::time::Instant::now()));
    }

    pub fn visible(&self) -> usize {
        self.visible
    }

    /// The page shown.
    pub fn page(&self) -> &Page {
        &self.pages[self.cursor().page]
    }

    /// Whether the open menu is on a searchable page (typed keys are for the filter, and withheld from the title).
    pub fn searching(&self) -> bool {
        self.open && self.page().searchable
    }

    /// Whether `item`'s label or id contains `query` (any case, spaces as `_`).
    pub fn matches(item: &Item, query: &str) -> bool {
        let q = query.trim().to_ascii_lowercase().replace(' ', "_");
        if q.is_empty() {
            return true;
        }
        let hay = |s: &str| s.to_ascii_lowercase().replace(' ', "_");
        hay(item.label).contains(&q) || hay(item.id).contains(&q)
    }

    fn listed(&self) -> Vec<&Item> {
        let items = &self.page().items;
        if !self.page().searchable || self.filter.is_empty() {
            return items.iter().collect();
        }
        items
            .iter()
            .filter(|i| {
                if i.header || i.hide_when_searching {
                    return false;
                }
                i.pinned || Menu::matches(i, &self.filter)
            })
            .collect()
    }

    #[allow(dead_code)]
    fn first_selectable(&self) -> usize {
        self.listed().iter().position(|i| !i.header).unwrap_or(0)
    }

    fn land_on_selectable(&mut self) {
        let listed = self.listed();
        if listed.is_empty() {
            let c = self.cursor_mut();
            c.selected = 0;
            c.scroll = 0;
            return;
        }
        if listed
            .get(self.cursor().selected)
            .is_some_and(|i| !i.header)
        {
            self.scroll_to_selection();
            return;
        }
        let i = listed.iter().position(|it| !it.header).unwrap_or(0);
        self.cursor_mut().selected = i;
        self.scroll_to_selection();
    }

    fn move_sel(&mut self, delta: isize) -> bool {
        let listed = self.listed();
        let n = listed.len();
        if n == 0 || listed.iter().all(|i| i.header) {
            return false;
        }
        let mut i = self.cursor().selected;
        for _ in 0..n {
            i = (i as isize + delta).rem_euclid(n as isize) as usize;
            if !listed[i].header {
                self.cursor_mut().selected = i;
                self.scroll_to_selection();
                return true;
            }
        }
        false
    }

    fn save_tab(&mut self) {
        let c = self
            .stack
            .first()
            .copied()
            .unwrap_or_else(|| *self.cursor());
        if c.page < self.tab_at.len() {
            self.tab_at[c.page] = c;
        }
    }

    /// Switches to a root tab, keeping that tab's last cursor, and clears the filter.
    pub fn switch_tab(&mut self, tab: usize) -> bool {
        if tab >= self.tabs || tab >= self.pages.len() {
            return false;
        }
        self.save_tab();
        self.filter.clear();
        let at = self.tab_at.get(tab).copied().unwrap_or(Cursor {
            page: tab,
            selected: 0,
            scroll: 0,
        });
        self.stack = vec![Cursor {
            page: tab,
            selected: at.selected,
            scroll: at.scroll,
        }];
        self.land_on_selectable();
        true
    }

    fn cycle_tab(&mut self, forward: bool) -> bool {
        let now = self
            .stack
            .first()
            .map(|c| c.page)
            .unwrap_or(0)
            .min(self.tabs.saturating_sub(1));
        let n = self.tabs;
        if n <= 1 {
            return false;
        }
        let to = if forward {
            (now + 1) % n
        } else {
            (now + n - 1) % n
        };
        self.switch_tab(to)
    }

    fn letter_jump(&mut self) -> bool {
        let listed = self.listed();
        let n = listed.len();
        if n == 0 {
            return false;
        }
        let cur = listed
            .get(self.cursor().selected)
            .and_then(|i| i.label.chars().find(|c| c.is_ascii_alphabetic()))
            .map(|c| c.to_ascii_uppercase())
            .unwrap_or('A');
        let start = self.cursor().selected;
        let mut best: Option<(char, usize)> = None;
        for k in 1..=n {
            let i = (start + k) % n;
            if listed[i].header {
                continue;
            }
            let ch = listed[i]
                .label
                .chars()
                .find(|c| c.is_ascii_alphabetic())
                .map(|c| c.to_ascii_uppercase())
                .unwrap_or('A');
            if ch > cur && best.is_none_or(|(b, _)| ch < b) {
                best = Some((ch, i));
            }
        }
        let i = if let Some((_, i)) = best {
            i
        } else {
            // Wrap to the earliest letter group.
            listed
                .iter()
                .enumerate()
                .filter(|(_, it)| !it.header)
                .min_by_key(|(_, it)| {
                    it.label
                        .chars()
                        .find(|c| c.is_ascii_alphabetic())
                        .map(|c| c.to_ascii_uppercase())
                        .unwrap_or('A')
                })
                .map(|(i, _)| i)
                .unwrap_or(start)
        };
        if i == start {
            return false;
        }
        self.cursor_mut().selected = i;
        self.scroll_to_selection();
        true
    }

    fn reset_list_cursor(&mut self) {
        let c = self.cursor_mut();
        c.selected = 0;
        c.scroll = 0;
        self.land_on_selectable();
        self.clear_soft_message();
    }

    /// Clears success and help messages; errors stay until they expire.
    fn clear_soft_message(&mut self) {
        if let Some((_, FooterKind::Error, _)) = &self.message {
            return;
        }
        // A warning from pressing a disabled row has a 10 s countdown; leave it only if still running
        // and of kind Error. Warn from a press is timed: keep until expire() unless it's just "while selected".
        if let Some((_, FooterKind::Warn, at)) = &self.message
            && at.elapsed() < std::time::Duration::from_secs(10)
        {
            // Pressed-to-restart warnings stay; idle "while selected" warnings are rewritten in view().
            return;
        }
        self.message = None;
    }

    /// The selected item, if the (filtered) page has any.
    /// Every star on `page` and on the sub pages its rows open (one level down).
    fn page_badge(&self, page: &Page) -> Badge {
        let own = page.items.iter().fold(Badge::NONE, |b, i| b.with(i.badge));
        let below = page
            .items
            .iter()
            .filter_map(|i| {
                if let Kind::Submenu(to) = i.kind {
                    self.pages.get(to)
                } else {
                    None
                }
            })
            .flat_map(|p| p.items.iter().map(|i| i.badge))
            .fold(Badge::NONE, Badge::with);
        own.with(below)
    }

    pub fn selected(&self) -> Option<&Item> {
        self.listed().get(self.cursor().selected).copied()
    }

    /// The pages open, the first page first.
    pub fn depth(&self) -> usize {
        self.stack.len() - 1
    }

    fn cursor(&self) -> &Cursor {
        self.stack.last().expect("the stack keeps its first page")
    }

    fn cursor_mut(&mut self) -> &mut Cursor {
        self.stack
            .last_mut()
            .expect("the stack keeps its first page")
    }

    /// Applies `input`; whether anything changed (a redraw is due).
    pub fn handle(&mut self, input: Input, backend: &mut dyn Backend) -> bool {
        if input == Input::Toggle {
            self.open = !self.open;
            self.message = None;
            return true;
        }
        if !self.open {
            return false;
        }
        let count = self.listed().len();
        let _ = count;
        match input {
            Input::Toggle => unreachable!(),
            Input::Type(c) => {
                if !self.page().searchable {
                    return false;
                }
                if self.filter.len() >= 32
                    || !(c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-'))
                {
                    return false;
                }
                self.filter.push(c);
                self.reset_list_cursor();
                true
            }
            Input::Up | Input::Down => {
                if count == 0 {
                    return false;
                }
                let moved = self.move_sel(if input == Input::Up { -1 } else { 1 });
                if moved {
                    self.clear_soft_message();
                }
                moved
            }
            Input::TabNext => {
                let ok = self.cycle_tab(true);
                if ok {
                    self.clear_soft_message();
                }
                ok
            }
            Input::TabPrev => {
                let ok = self.cycle_tab(false);
                if ok {
                    self.clear_soft_message();
                }
                ok
            }
            Input::LetterJump => {
                let ok = self.letter_jump();
                if ok {
                    self.clear_soft_message();
                }
                ok
            }
            Input::Left | Input::Right => {
                let Some(item) = self.selected().cloned() else {
                    return false;
                };
                let forward = input == Input::Right;
                // On a row without a value, Left and Right turn a page of a long list.
                if !matches!(item.kind, Kind::Number { .. } | Kind::Choice(_)) {
                    return self.turn_page(forward);
                }
                let value = match (&item.kind, backend.value(item.id)) {
                    (Kind::Number { min, max, step, .. }, Value::Number(v)) => {
                        let v = if forward { v + step } else { v - step };
                        // Steps land on the grid, not on the sum's rounding error.
                        let v = (v / step).round() * step;
                        Value::Number(v.clamp(*min, *max))
                    }
                    (Kind::Choice(options), Value::Index(i)) if !options.is_empty() => {
                        let n = options.len();
                        Value::Index(if forward {
                            (i + 1) % n
                        } else {
                            (i + n - 1) % n
                        })
                    }
                    _ => return false,
                };
                if backend.value(item.id) == value {
                    return false;
                }
                self.apply(&item, value, backend);
                true
            }
            Input::Select => {
                let Some(item) = self.selected().cloned() else {
                    return false;
                };
                match item.kind {
                    Kind::Submenu(page) => {
                        if self.is_tab(page) {
                            self.switch_tab(page);
                            self.clear_soft_message();
                        } else if page < self.pages.len() {
                            self.filter.clear();
                            self.stack.push(Cursor {
                                page,
                                selected: 0,
                                scroll: 0,
                            });
                            self.land_on_selectable();
                            self.clear_soft_message();
                        }
                    }
                    Kind::Toggle => {
                        let on = matches!(backend.value(item.id), Value::Bool(true));
                        self.apply(&item, Value::Bool(!on), backend);
                    }
                    Kind::Action => self.apply(&item, Value::None, backend),
                    Kind::Choice(options) if is_segment(options) => {
                        let i = match backend.value(item.id) {
                            Value::Index(i) => i,
                            Value::Bool(on) => usize::from(on),
                            _ => 0,
                        };
                        let n = options.len().max(1);
                        self.apply(&item, Value::Index((i + 1) % n), backend);
                    }
                    // Moved with Left and Right; Enter says how.
                    Kind::Number { .. } | Kind::Choice(_) => {
                        self.message = Some((
                            "Use Left and Right to change it.".into(),
                            FooterKind::Help,
                            std::time::Instant::now(),
                        ));
                    }
                    Kind::Header => {}
                }
                true
            }
            Input::Back => {
                if self.page().searchable && !self.filter.is_empty() {
                    self.filter.pop();
                    self.reset_list_cursor();
                    return true;
                }
                self.filter.clear();
                if self.stack.len() > 1 {
                    self.stack.pop();
                    self.clear_soft_message();
                } else {
                    self.open = false;
                    self.message = None;
                }
                true
            }
        }
    }

    fn apply(&mut self, item: &Item, value: Value, backend: &mut dyn Backend) {
        let now = std::time::Instant::now();
        if let Err(why) = backend.available(item.id) {
            // v0.5.8: the row is not greyed out, but what it needs is not there: nothing is called, the footer
            // and the log say why.
            crate::knobs::log(&format!("menu: {}: pressed, not run: {why}", item.id));
            self.message = Some((unsure_note(&why), FooterKind::Warn, now));
            return;
        }
        self.message = match backend.set(item.id, value) {
            Ok(Some(line)) => Some((line, FooterKind::Success, now)),
            Ok(None) => None,
            Err(why) => Some((why, FooterKind::Error, now)),
        };
    }

    /// Moves the selection a screenful down (or up) a page longer than the screen; whether it moved.
    fn turn_page(&mut self, forward: bool) -> bool {
        let (count, visible) = (self.listed().len(), self.list_visible());
        if count <= visible {
            return false;
        }
        let c = self.cursor_mut();
        let to = if forward {
            (c.selected + visible).min(count - 1)
        } else {
            c.selected.saturating_sub(visible)
        };
        if to == c.selected {
            return false;
        }
        c.selected = to;
        self.scroll_to_selection();
        self.message = None;
        true
    }

    /// Keeps the selected item among the rows shown.
    fn scroll_to_selection(&mut self) {
        let visible = self.list_visible();
        let c = self.cursor_mut();
        if c.selected < c.scroll {
            c.scroll = c.selected;
        } else if c.selected >= c.scroll + visible {
            c.scroll = c.selected + 1 - visible;
        }
    }

    /// What to draw.
    pub fn view(&self, backend: &dyn Backend) -> View {
        let c = *self.cursor();
        let page = self.page();
        let listed = self.listed();
        let count = listed.len();
        let visible = self.list_visible();
        let end = (c.scroll + visible).min(count);
        let query = self.filter.as_str();
        let rows = listed[c.scroll.min(end)..end]
            .iter()
            .map(|item| {
                // v0.5.8: no row is greyed out. One that cannot work in this run keeps its place, enabled, with an
                // orange star and a may-not-work note (see [unsure_badge]).
                let why = (!item.header)
                    .then(|| backend.available(item.id).err())
                    .flatten();
                let chip = chip_for(item, backend);
                Row {
                    label: item.label.to_owned(),
                    right: right(item, backend.value(item.id)),
                    enabled: true,
                    group_header: item.header,
                    chip,
                    match_ranges: if query.is_empty() {
                        Vec::new()
                    } else {
                        match_ranges(item.label, query)
                    },
                    badge: unsure_badge(item.badge, why.as_deref()),
                }
            })
            .collect();
        let now = std::time::Instant::now();
        let (mut footer, mut footer_kind, mut footer_progress, mut footer_fade) =
            (String::new(), FooterKind::Help, None, 1.0);
        match (&self.message, self.selected()) {
            (Some((line, kind, at)), _) => {
                footer = line.clone();
                footer_kind = *kind;
                let life = match kind {
                    FooterKind::Error | FooterKind::Warn => 10_000.0,
                    FooterKind::Success => 4_000.0,
                    _ => 0.0,
                };
                if life > 0.0 {
                    let ms = at.elapsed().as_secs_f32() * 1000.0;
                    footer_progress = Some((1.0 - ms / life).clamp(0.0, 1.0));
                    if ms > life - 500.0 {
                        footer_fade = ((life - ms) / 500.0).clamp(0.0, 1.0);
                    }
                }
                let _ = now;
            }
            (None, Some(item)) => match backend.available(item.id) {
                Ok(()) => {
                    footer = item.help.to_owned();
                    footer_kind = FooterKind::Help;
                }
                Err(why) => {
                    footer = unsure_note(&why);
                    footer_kind = FooterKind::Warn;
                }
            },
            (None, None) => {}
        }
        let search = if page.searchable {
            let noun = search_noun(page.title);
            let total = page
                .items
                .iter()
                .filter(|i| !i.header && !i.pinned && !i.hide_when_searching)
                .count();
            let shown = listed.iter().filter(|i| !i.pinned && !i.header).count();
            Some(SearchView {
                query: self.filter.clone(),
                total,
                shown,
                noun,
            })
        } else {
            None
        };
        let counter = if let Some(s) = &search {
            if s.query.is_empty() {
                format!("{} {}", s.total, s.noun)
            } else {
                format!("{} of {}", s.shown, s.total)
            }
        } else if count == 0 {
            "0 / 0".into()
        } else {
            format!("{} / {}", c.selected + 1, count)
        };
        let crumb = if self.depth() > 0 {
            self.stack
                .first()
                .and_then(|root| self.pages.get(root.page))
                .map(|p| p.title.to_owned())
        } else {
            None
        };
        let hint = match self.selected().map(|i| &i.kind) {
            Some(Kind::Number { .. } | Kind::Choice(_)) => HintMode::Slider,
            _ if page.searchable => HintMode::Search,
            _ => HintMode::List,
        };
        let tabs = (0..self.tabs)
            .filter_map(|i| {
                self.pages.get(i).map(|p| TabView {
                    name: p.title,
                    enabled: true,
                    badge: self.page_badge(p),
                })
            })
            .collect();
        let tab = self
            .stack
            .first()
            .map(|c| c.page)
            .unwrap_or(0)
            .min(self.tabs.saturating_sub(1));
        View {
            caption: page.title.to_owned(),
            crumb,
            counter,
            rows,
            highlight: c.selected.saturating_sub(c.scroll.min(c.selected)),
            more_above: c.scroll > 0,
            more_below: end < count,
            footer,
            footer_kind,
            footer_warns: matches!(footer_kind, FooterKind::Warn | FooterKind::Error),
            depth: self.depth(),
            page: c.page,
            scroll: c.scroll,
            search,
            tabs,
            tab,
            hint,
            ready: crate::knobs::game_ready(),
            footer_progress,
            footer_fade,
            preview: crate::knobs::PREVIEWS
                .load(std::sync::atomic::Ordering::Relaxed)
                .then(|| self.selected().and_then(PreviewView::of))
                .flatten(),
        }
    }
}

fn search_noun(title: &str) -> &'static str {
    if title.eq_ignore_ascii_case("weapons") {
        "weapons"
    } else {
        "models"
    }
}

fn is_segment(options: &[&str]) -> bool {
    options.len() <= 3 && options.iter().all(|s| s.len() <= 10)
}

fn chip_for(item: &Item, backend: &dyn Backend) -> Option<String> {
    if item.id == "ped.yourself" && crate::knobs::yourself_chip() {
        return Some("Current".into());
    }
    if let Some(hash) = item.id.strip_prefix("ped.")
        && hash.len() == 16
        && let Ok(h) = u64::from_str_radix(hash, 16)
        && crate::knobs::current_ped() == Some(h)
    {
        return Some("Current".into());
    }
    // v0.5.11: short chip texts, so the chip fits at the right of the row beside the label and its stars.
    // The full status (with ViceHook) and "set in Driver Mod's own menu" are in the footer on Enter.
    if item.id == "drivermod.status" {
        let st = crate::driver_mod::status();
        return Some(
            if st.loaded {
                "Detected"
            } else if st.installed() {
                "Not loaded"
            } else {
                "Not installed"
            }
            .into(),
        );
    }
    if item.id.starts_with("drivermod.") && !matches!(item.id, "drivermod.open" | "drivermod.get") {
        return Some(if crate::driver_mod::status().installed() {
            "Set in its menu".into()
        } else {
            "Not installed".into()
        });
    }
    let _ = backend;
    None
}

fn match_ranges(label: &str, query: &str) -> Vec<(usize, usize)> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let lower = label.to_ascii_lowercase();
    let q = q.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(at) = lower[i..].find(&q) {
        let start = i + at;
        let end = start + q.len();
        out.push((start, end));
        i = end.max(start + 1);
        if i > lower.len() {
            break;
        }
    }
    out
}

/// The right side of an item's row.
fn right(item: &Item, value: Value) -> Right {
    match (&item.kind, value) {
        (Kind::Submenu(_), _) => Right::Submenu,
        (Kind::Toggle, Value::Bool(on)) => Right::Toggle(on),
        (Kind::Toggle, _) => Right::Toggle(false),
        (
            Kind::Number {
                min,
                max,
                decimals,
                suffix,
                ..
            },
            Value::Number(v),
        ) => {
            let span = (*max - *min).abs().max(1e-9);
            let frac = ((v - *min) / span).clamp(0.0, 1.0) as f32;
            let ticks = if span <= 10.0 && span.fract() == 0.0 {
                span as u32
            } else {
                0
            };
            Right::Slider {
                frac,
                ticks,
                text: format!("{v:.prec$}{suffix}", prec = usize::from(*decimals)),
            }
        }
        (Kind::Choice(options), Value::Index(i)) if is_segment(options) => Right::Segment {
            opts: options,
            index: i.min(options.len().saturating_sub(1)),
        },
        (Kind::Choice(options), Value::Index(i)) => {
            Right::Value(options.get(i).copied().unwrap_or("?").to_owned())
        }
        (Kind::Number { .. }, _) => Right::Slider {
            frac: 0.0,
            ticks: 0,
            text: "--".into(),
        },
        (Kind::Choice(options), _) if is_segment(options) => Right::Segment {
            opts: options,
            index: 0,
        },
        (Kind::Choice(options), _) => {
            Right::Value(options.first().copied().unwrap_or("--").to_owned())
        }
        _ => Right::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stars_combine_and_a_page_shows_every_star_below_it() {
        let b = Badge::NEW.with(Badge::PENDING);
        assert!(b.has(Badge::NEW) && b.has(Badge::PENDING));
        assert!(!b.has(Badge::TEST) && !b.has(Badge::BROKEN));
        assert!(Badge::NONE.is_none() && !b.is_none());
        assert!(!Badge::NONE.has(Badge::NONE));
        let item = Item::new("x", "X", "", Kind::Action)
            .new_ok()
            .new_test()
            .broken()
            .pending();
        for star in [Badge::NEW, Badge::TEST, Badge::BROKEN, Badge::PENDING] {
            assert!(item.badge.has(star));
        }
    }
    use std::collections::HashMap;

    /// Values in a map; ids starting with `x` are not available.
    #[derive(Default)]
    struct Fake {
        values: HashMap<Id, Value>,
        done: Vec<(Id, Value)>,
    }

    impl Backend for Fake {
        fn value(&self, id: Id) -> Value {
            self.values.get(id).copied().unwrap_or(match id {
                "n" => Value::Number(1.0),
                "c" => Value::Index(0),
                "t" => Value::Bool(false),
                _ => Value::None,
            })
        }
        fn set(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
            self.done.push((id, value));
            self.values.insert(id, value);
            Ok(if id == "a" { Some("done".into()) } else { None })
        }
        fn available(&self, id: Id) -> Result<(), String> {
            if id.starts_with('x') {
                Err("not yet".into())
            } else {
                Ok(())
            }
        }
    }

    const NUMBER: Kind = Kind::Number {
        min: 0.0,
        max: 2.0,
        step: 0.5,
        decimals: 1,
        suffix: "x",
    };

    fn menu() -> Menu {
        let main = Page {
            title: "Main",
            items: vec![
                Item::new("sub", "Sub", "opens", Kind::Submenu(1)),
                Item::new("t", "Toggle", "flips", Kind::Toggle),
                Item::new("n", "Number", "moves", NUMBER),
                Item::new(
                    "c",
                    "Choice",
                    "cycles",
                    Kind::Choice(&["one", "two", "three"]),
                ),
                Item::new("a", "Action", "acts", Kind::Action),
                Item::new("xa", "Missing", "absent", Kind::Action),
            ],
            searchable: false,
            tab: false,
        };
        let sub = Page {
            title: "Sub",
            items: (0..12)
                .map(|_| Item::new("s", "Row", "", Kind::Action))
                .collect(),
            searchable: false,
            tab: false,
        };
        let mut m = Menu::new(vec![main, sub], 5);
        m.handle(Input::Toggle, &mut Fake::default());
        m
    }

    #[test]
    fn toggle_opens_and_closes_and_keys_do_nothing_while_closed() {
        let mut b = Fake::default();
        let mut m = Menu::new(
            vec![Page {
                title: "P",
                items: vec![Item::new("t", "T", "", Kind::Toggle)],
                searchable: false,
                tab: false,
            }],
            3,
        );
        assert!(!m.is_open());
        assert!(!m.handle(Input::Select, &mut b));
        assert!(b.done.is_empty());
        assert!(m.handle(Input::Toggle, &mut b));
        assert!(m.is_open());
        assert!(m.handle(Input::Toggle, &mut b));
        assert!(!m.is_open());
    }

    #[test]
    fn up_and_down_wrap_around() {
        let (mut m, mut b) = (menu(), Fake::default());
        m.handle(Input::Up, &mut b);
        assert_eq!(m.selected().unwrap().id, "xa");
        m.handle(Input::Down, &mut b);
        assert_eq!(m.selected().unwrap().id, "sub");
        m.handle(Input::Down, &mut b);
        assert_eq!(m.selected().unwrap().id, "t");
        assert_eq!(m.view(&b).counter, "2 / 6");
    }

    #[test]
    fn submenus_push_and_back_pops_then_closes() {
        let (mut m, mut b) = (menu(), Fake::default());
        m.handle(Input::Down, &mut b);
        m.handle(Input::Up, &mut b);
        m.handle(Input::Select, &mut b);
        assert_eq!(m.page().title, "Sub");
        assert_eq!(m.depth(), 1);
        m.handle(Input::Down, &mut b);
        m.handle(Input::Back, &mut b);
        // The first page's cursor is where it was.
        assert_eq!((m.page().title, m.selected().unwrap().id), ("Main", "sub"));
        assert!(m.is_open());
        m.handle(Input::Back, &mut b);
        assert!(!m.is_open());
        // Opened again, where it was left.
        m.handle(Input::Toggle, &mut b);
        assert_eq!(m.page().title, "Main");
    }

    #[test]
    fn scrolling_keeps_the_selection_in_view() {
        let (mut m, mut b) = (menu(), Fake::default());
        m.handle(Input::Select, &mut b);
        let v = m.view(&b);
        assert_eq!(
            (v.rows.len(), v.highlight, v.more_above, v.more_below),
            (5, 0, false, true)
        );
        for _ in 0..6 {
            m.handle(Input::Down, &mut b);
        }
        let v = m.view(&b);
        assert_eq!(
            (v.scroll, v.highlight, v.more_above, v.more_below),
            (2, 4, true, true)
        );
        assert_eq!(v.counter, "7 / 12");
        // Up from the top wraps to the last row, scrolled to the end.
        for _ in 0..6 {
            m.handle(Input::Up, &mut b);
        }
        m.handle(Input::Up, &mut b);
        let v = m.view(&b);
        assert_eq!(
            (v.scroll, v.highlight, v.more_below, v.counter.as_str()),
            (7, 4, false, "12 / 12")
        );
    }

    #[test]
    fn toggles_flip_and_show_their_state() {
        let (mut m, mut b) = (menu(), Fake::default());
        m.handle(Input::Down, &mut b);
        assert_eq!(m.view(&b).rows[1].right, Right::Toggle(false));
        m.handle(Input::Select, &mut b);
        assert_eq!(b.done, [("t", Value::Bool(true))]);
        assert_eq!(m.view(&b).rows[1].right, Right::Toggle(true));
        m.handle(Input::Select, &mut b);
        assert_eq!(b.value("t"), Value::Bool(false));
    }

    #[test]
    fn numbers_step_and_stop_at_their_ends() {
        let (mut m, mut b) = (menu(), Fake::default());
        m.handle(Input::Down, &mut b);
        m.handle(Input::Down, &mut b);
        assert!(
            matches!(m.view(&b).rows[2].right, Right::Slider { ref text, .. } if text == "1.0x")
        );
        m.handle(Input::Right, &mut b);
        m.handle(Input::Right, &mut b);
        assert_eq!(b.value("n"), Value::Number(2.0));
        // At the top nothing changes and nothing is sent.
        let sent = b.done.len();
        assert!(!m.handle(Input::Right, &mut b));
        assert_eq!(b.done.len(), sent);
        for _ in 0..10 {
            m.handle(Input::Left, &mut b);
        }
        assert_eq!(b.value("n"), Value::Number(0.0));
        // Enter on a number only says how to change it.
        m.handle(Input::Select, &mut b);
        assert!(m.view(&b).footer.contains("Left and Right"));
    }

    #[test]
    fn choices_cycle_round() {
        let (mut m, mut b) = (menu(), Fake::default());
        for _ in 0..3 {
            m.handle(Input::Down, &mut b);
        }
        m.handle(Input::Left, &mut b);
        assert_eq!(b.value("c"), Value::Index(2));
        match &m.view(&b).rows[3].right {
            Right::Value(s) => assert_eq!(s, "three"),
            Right::Segment { opts, index } => assert_eq!(opts[*index], "three"),
            other => panic!("{other:?}"),
        }
        m.handle(Input::Right, &mut b);
        m.handle(Input::Right, &mut b);
        assert_eq!(b.value("c"), Value::Index(1));
    }

    #[test]
    fn actions_answer_in_the_footer_until_the_cursor_moves() {
        let (mut m, mut b) = (menu(), Fake::default());
        for _ in 0..4 {
            m.handle(Input::Down, &mut b);
        }
        assert_eq!(m.view(&b).footer, "acts");
        m.handle(Input::Select, &mut b);
        assert_eq!(b.done, [("a", Value::None)]);
        assert_eq!(m.view(&b).footer, "done");
        m.handle(Input::Down, &mut b);
        let v = m.view(&b);
        // Not available: v0.5.8, not dimmed; an orange star, and the footer says it may not work and why.
        assert!(v.rows[v.highlight].enabled);
        assert!(v.rows[v.highlight].badge.has(Badge::TEST));
        assert_eq!(
            (v.footer.as_str(), v.footer_warns),
            ("May not work here: not yet", true)
        );
        m.handle(Input::Select, &mut b);
        assert_eq!(b.done.len(), 1, "an unavailable item is not run");
    }

    #[test]
    fn replaced_pages_pop_the_volatile_ones_and_keep_cursors_inside() {
        let (mut m, mut b) = (menu(), Fake::default());
        m.handle(Input::Select, &mut b);
        assert_eq!((m.depth(), m.page().title), (1, "Sub"));
        for _ in 0..9 {
            m.handle(Input::Down, &mut b);
        }
        // Page 1 is volatile and now shorter: back to the first page.
        let main = Page {
            title: "Main",
            items: vec![Item::new("sub", "Sub", "", Kind::Submenu(1))],
            searchable: false,
            tab: false,
        };
        let sub = Page {
            title: "Sub",
            items: vec![Item::new("s", "Row", "", Kind::Action)],
            searchable: false,
            tab: false,
        };
        m.replace_pages(vec![main.clone(), sub.clone()], 1);
        assert_eq!((m.depth(), m.page().title), (0, "Main"));
        assert_eq!(m.selected().unwrap().id, "sub");
        // A page that is not volatile stays, and the cursor is clamped.
        m.handle(Input::Select, &mut b);
        m.replace_pages(vec![main, sub], 5);
        assert_eq!((m.depth(), m.page().title), (1, "Sub"));
        // A page that is gone is popped whatever.
        let only = Page {
            title: "Only",
            items: vec![],
            searchable: false,
            tab: false,
        };
        m.replace_pages(vec![only], 5);
        assert_eq!((m.depth(), m.page().title), (0, "Only"));
        assert!(m.selected().is_none());
        assert!(!m.handle(Input::Down, &mut b));
        assert_eq!(m.view(&b).counter, "0 / 0");
    }

    #[test]
    fn a_submenu_shows_a_chevron() {
        let (m, b) = (menu(), Fake::default());
        let v = m.view(&b);
        assert_eq!(v.rows[0].right, Right::Submenu);
        assert_eq!(v.caption, "Main");
        assert_eq!(v.rows[4].right, Right::Nothing);
    }

    #[test]
    fn left_and_right_turn_a_page_of_a_long_list() {
        let (mut m, mut b) = (menu(), Fake::default());
        // On an action Right turns the page (to the last row here), and does not act.
        for _ in 0..4 {
            m.handle(Input::Down, &mut b);
        }
        assert_eq!(m.selected().unwrap().id, "a");
        assert!(m.handle(Input::Right, &mut b));
        assert_eq!(m.selected().unwrap().id, "xa");
        assert!(b.done.is_empty(), "nothing is done by a page turn");
        // A page that fits the screen does not turn.
        let mut short = Menu::new(
            vec![Page {
                title: "P",
                items: vec![Item::new("a", "A", "", Kind::Action)],
                searchable: false,
                tab: false,
            }],
            5,
        );
        short.handle(Input::Toggle, &mut b);
        assert!(!short.handle(Input::Right, &mut b) && !short.handle(Input::Left, &mut b));
        // The sub page has 12 rows and shows 5.
        let mut m = menu();
        m.handle(Input::Select, &mut b);
        assert!(m.handle(Input::Right, &mut b));
        assert_eq!(m.cursor().selected, 5);
        assert!(m.handle(Input::Right, &mut b));
        assert!(m.handle(Input::Right, &mut b));
        assert_eq!(m.cursor().selected, 11, "the last row, not past it");
        assert!(!m.handle(Input::Right, &mut b));
        assert!(m.handle(Input::Left, &mut b));
        assert_eq!(m.cursor().selected, 6);
        let v = m.view(&b);
        assert!(v.rows.len() <= 5 && v.highlight < v.rows.len());
        m.handle(Input::Left, &mut b);
        m.handle(Input::Left, &mut b);
        assert_eq!(m.cursor().selected, 0);
        assert!(b.done.is_empty());
    }

    #[test]
    fn a_searchable_page_filters_as_you_type_and_backspace_edits() {
        let page = Page {
            title: "P",
            items: vec![
                Item::new("ped.aaaa", "Jason", "j", Kind::Action),
                Item::new("ped.bbbb", "Lucia", "l", Kind::Action),
                Item::new("ped.cccc", "Mandy", "m", Kind::Action),
            ],
            searchable: true,
            tab: false,
        };
        let mut b = Fake::default();
        let mut m = Menu::new(vec![page], 11);
        m.handle(Input::Toggle, &mut b);
        assert_eq!(m.view(&b).rows.len(), 3);
        assert_eq!(
            m.view(&b).search.as_ref().map(|s| s.query.as_str()),
            Some("")
        );
        assert!(
            m.view(&b).search.is_some() && m.view(&b).search.as_ref().unwrap().query.is_empty()
        );
        assert!(m.handle(Input::Type('j'), &mut b));
        assert_eq!(
            m.view(&b)
                .rows
                .iter()
                .map(|r| r.label.as_str())
                .collect::<Vec<_>>(),
            ["Jason"]
        );
        assert_eq!(
            m.view(&b).search.as_ref().map(|s| s.query.as_str()),
            Some("j")
        );
        assert!(m.handle(Input::Type('x'), &mut b));
        assert!(m.view(&b).rows.is_empty());
        assert!(m.handle(Input::Back, &mut b));
        assert_eq!(m.view(&b).rows.len(), 1);
        assert!(m.handle(Input::Back, &mut b));
        assert_eq!(m.view(&b).rows.len(), 3, "empty filter shows all");
        m.handle(Input::Type('l'), &mut b);
        m.handle(Input::Back, &mut b); // clears filter
        m.handle(Input::Back, &mut b); // closes
        assert!(!m.is_open());
        assert!(
            !m.handle(Input::Type('j'), &mut b),
            "typing is ignored while closed"
        );
    }
}
