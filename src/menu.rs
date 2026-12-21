use crate::{
    power_ups::{ItemInfo, POWER_UP_CATALOG},
    settings::{Language, SettingsMenuState},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Layout {
    #[default]
    Desktop,
    Portrait,
    Wide,
}

impl Layout {
    pub fn columns(self) -> usize {
        if self == Self::Portrait { 2 } else { 3 }
    }
    pub fn rows(self) -> usize {
        if self == Self::Wide { 2 } else { 3 }
    }
    pub fn page_size(self) -> usize {
        self.columns() * self.rows()
    }
    pub fn page_count(self) -> usize {
        POWER_UP_CATALOG.len().div_ceil(self.page_size())
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum MenuOption {
    Play,
    Settings,
    ItemOverview,
    #[cfg(not(target_arch = "wasm32"))]
    Exit,
}

impl MenuOption {
    // it seems you cannot iterate over enum variants in rust, so we need to define this manually
    #[cfg(target_arch = "wasm32")]
    pub const ALL: [Self; 3] = [Self::Play, Self::Settings, Self::ItemOverview];
    #[cfg(not(target_arch = "wasm32"))]
    pub const ALL: [Self; 4] = [Self::Play, Self::Settings, Self::ItemOverview, Self::Exit];

    pub fn label(self, lang: Language) -> &'static str {
        match self {
            MenuOption::Play => lang.pick("Spielen", "Play"),
            MenuOption::Settings => lang.pick("Einstellungen", "Settings"),
            MenuOption::ItemOverview => lang.pick("Item-Übersicht", "Item Overview"),
            #[cfg(not(target_arch = "wasm32"))]
            MenuOption::Exit => lang.pick("Beenden", "Exit"),
        }
    }

    fn offset(self, delta: usize) -> Self {
        let index = Self::ALL.iter().position(|&item| item == self).unwrap();
        Self::ALL[(index + delta) % Self::ALL.len()]
    }
}

#[derive(Clone)]
pub struct MainMenuState {
    pub(crate) selected_option: MenuOption,
}

impl Default for MainMenuState {
    fn default() -> Self {
        Self {
            selected_option: MenuOption::Play,
        }
    }
}

impl MainMenuState {
    pub fn selected_option(&self) -> MenuOption {
        self.selected_option
    }

    pub fn select_next(&mut self) {
        self.selected_option = self.selected_option.offset(1);
    }

    pub fn select_previous(&mut self) {
        self.selected_option = self.selected_option.offset(MenuOption::ALL.len() - 1);
    }
}

#[derive(Clone, Default)]
pub struct GalleryState {
    #[cfg(feature = "preview")]
    pub preview_time: Option<f32>,
    pub layout: Layout,
    pub(crate) selected_index: usize,
}

impl GalleryState {
    pub fn page(&self) -> usize {
        self.selected_index / self.layout.page_size()
    }

    pub fn visible(&self) -> std::ops::Range<usize> {
        let start = self.page() * self.layout.page_size();
        start..(start + self.layout.page_size()).min(POWER_UP_CATALOG.len())
    }

    pub fn change_page(&mut self, delta: isize) {
        let page = self
            .page()
            .saturating_add_signed(delta)
            .min(self.layout.page_count() - 1);
        self.selected_index = (page * self.layout.page_size()
            + self.selected_index % self.layout.page_size())
        .min(POWER_UP_CATALOG.len() - 1);
    }

    pub fn selected_index(&self) -> usize {
        self.selected_index
    }

    pub fn selected_item(&self) -> &'static ItemInfo {
        &POWER_UP_CATALOG[self.selected_index]
    }

    pub fn move_left(&mut self) {
        if !self.selected_index.is_multiple_of(self.layout.columns()) {
            self.selected_index -= 1;
        }
    }

    pub fn move_right(&mut self) {
        let next_item = self.selected_index + 1;

        if next_item < POWER_UP_CATALOG.len() && !next_item.is_multiple_of(self.layout.columns()) {
            self.selected_index = next_item;
        }
    }

    pub fn move_up(&mut self) {
        self.selected_index = self.selected_index.saturating_sub(self.layout.columns());
    }

    pub fn move_down(&mut self) {
        let next_item = self.selected_index + self.layout.columns();

        if self.selected_index / self.layout.columns()
            < (POWER_UP_CATALOG.len() - 1) / self.layout.columns()
        {
            self.selected_index = next_item.min(POWER_UP_CATALOG.len() - 1);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PauseAction {
    Resume,
    Restart,
    Menu,
}

impl PauseAction {
    pub const ALL: [Self; 3] = [Self::Resume, Self::Restart, Self::Menu];

    pub fn offset(self, delta: isize) -> Self {
        let index = Self::ALL.iter().position(|&item| item == self).unwrap();
        Self::ALL[(index as isize + delta).rem_euclid(Self::ALL.len() as isize) as usize]
    }

    pub fn label(self, lang: Language) -> &'static str {
        match self {
            Self::Resume => lang.pick("Weiter", "Resume"),
            Self::Restart => lang.pick("Level neu starten", "Restart Level"),
            Self::Menu => lang.pick("Hauptmenü", "Main Menu"),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum ResultAction {
    #[default]
    Play,
    Menu,
}

impl ResultAction {
    pub fn toggle(&mut self) {
        *self = match self {
            Self::Play => Self::Menu,
            Self::Menu => Self::Play,
        };
    }
}

#[derive(Clone, Default)]
pub struct UiState {
    pub result: ResultAction,
    pub main_menu: MainMenuState,
    pub gallery: GalleryState,
    pub settings_menu: SettingsMenuState,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::power_ups::PowerUp;

    #[test]
    fn gallery_navigation_stays_inside_the_grid() {
        let mut gallery = GalleryState::default();

        gallery.move_left();
        gallery.move_up();
        assert_eq!(gallery.selected_index(), 0);

        gallery.move_right();
        gallery.move_down();
        assert_eq!(gallery.selected_index(), 4);

        gallery.move_right();
        gallery.move_down();
        gallery.move_right();
        assert_eq!(gallery.selected_index(), 8);
    }

    #[test]
    fn gallery_can_reach_the_pool_and_beamer() {
        let mut gallery = GalleryState::default();
        for _ in 0..3 {
            gallery.move_down();
        }
        assert!(matches!(gallery.selected_item().power_up, PowerUp::Pool));
        gallery.move_right();
        assert!(matches!(gallery.selected_item().power_up, PowerUp::Beamer));
    }

    #[test]
    fn gallery_can_reach_the_partybox_and_kenner() {
        let mut gallery = GalleryState::default();

        gallery.move_down();
        gallery.move_down();
        assert_eq!(gallery.selected_index(), 6);

        gallery.move_right();
        gallery.move_right();
        assert!(matches!(
            gallery.selected_item().power_up,
            PowerUp::PartyBox
        ));
        gallery.move_down();
        assert!(matches!(gallery.selected_item().power_up, PowerUp::Kenner));
    }

    #[test]
    fn pages_cover_the_catalog_and_clamp_at_the_edges() {
        let mut gallery = GalleryState::default();
        gallery.change_page(-1);
        assert_eq!(gallery.page(), 0);
        let mut seen = Vec::new();
        for page in 0..Layout::Desktop.page_count() {
            assert_eq!(gallery.page(), page);
            seen.extend(gallery.visible());
            gallery.change_page(1);
        }
        assert_eq!(seen, (0..POWER_UP_CATALOG.len()).collect::<Vec<_>>());
        assert_eq!(gallery.page(), Layout::Desktop.page_count() - 1);
        gallery.selected_index = Layout::Desktop.page_size() - 1;
        gallery.change_page(1);
        assert_eq!(
            gallery.selected_index(),
            (2 * Layout::Desktop.page_size()).min(POWER_UP_CATALOG.len()) - 1
        );
    }

    #[test]
    fn arrow_keys_cross_pages() {
        let mut gallery = GalleryState {
            layout: Layout::Desktop,
            selected_index: Layout::Desktop.page_size() - 1,
            #[cfg(feature = "preview")]
            preview_time: None,
        };
        gallery.move_down();
        assert_eq!(gallery.page(), 1);
        gallery.move_up();
        assert_eq!(gallery.page(), 0);
    }

    #[test]
    fn rotation_keeps_the_selected_item_visible() {
        let mut gallery = GalleryState::default();
        for i in 0..POWER_UP_CATALOG.len() {
            gallery.selected_index = i;
            for layout in [Layout::Portrait, Layout::Wide, Layout::Desktop] {
                gallery.layout = layout;
                assert!(gallery.visible().contains(&i));
                assert_eq!(gallery.selected_index(), i);
            }
        }
        for layout in [Layout::Portrait, Layout::Wide] {
            gallery.layout = layout;
            gallery.selected_index = 0;
            gallery.move_down();
            assert_eq!(gallery.selected_index(), layout.columns());
            gallery.change_page(100);
            assert_eq!(gallery.visible().end, POWER_UP_CATALOG.len());
            assert_eq!(gallery.page(), layout.page_count() - 1);
            gallery.change_page(-1);
            assert_eq!(gallery.page(), layout.page_count() - 2);
        }
    }
}
