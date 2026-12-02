/// The browser-owned connection to the presenter window.
#[derive(Default)]
pub struct Services {
    /// Presenter popup link; absent on native hosts.
    pub presenter: Option<Box<dyn craft::web_host::link::WindowLink>>,
    /// The system font panel (macOS), shown for Font… in place of the Font dialog with the
    /// selection's family, size, bold and italic.
    pub show_fonts: Option<Box<dyn Fn(&str, f64, bool, bool)>>,
}
