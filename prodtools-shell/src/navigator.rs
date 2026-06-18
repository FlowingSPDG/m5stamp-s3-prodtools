#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Splash,
    Menu,
    Timer,
    Vmix,
    Atem,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppId {
    Timer,
    Vmix,
    Atem,
    Settings,
}

impl AppId {
    pub fn from_digit(c: char) -> Option<Self> {
        match c {
            '1' => Some(Self::Timer),
            '2' => Some(Self::Vmix),
            '3' => Some(Self::Atem),
            '4' => Some(Self::Settings),
            _ => None,
        }
    }
}

pub struct Navigator {
    pub screen: Screen,
}

impl Navigator {
    pub fn new() -> Self {
        Self {
            screen: Screen::Splash,
        }
    }

    pub fn go_home(&mut self) {
        self.screen = Screen::Menu;
    }

    pub fn leave_splash(&mut self) {
        if self.screen == Screen::Splash {
            self.screen = Screen::Menu;
        }
    }

    pub fn open_app(&mut self, app: AppId) {
        self.screen = match app {
            AppId::Timer => Screen::Timer,
            AppId::Vmix => Screen::Vmix,
            AppId::Atem => Screen::Atem,
            AppId::Settings => Screen::Settings,
        };
    }
}

impl Default for Navigator {
    fn default() -> Self {
        Self::new()
    }
}
