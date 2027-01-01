use crate::{Background, Command, Group, Icon, Image, Result, Theme, fonts};

pub fn menu() -> Menu {
    Menu::default()
}

#[derive(Clone, Debug, Default)]
pub struct Menu {
    pub(crate) title: String,
    pub(crate) icon: Option<Icon>,
    pub(crate) subtitle: String,
    pub(crate) commands: Vec<Command>,
    pub(crate) groups: Vec<Group>,
    pub(crate) columns: u16,
    pub(crate) theme: Theme,
    pub(crate) background: Option<Background>,
    pub(crate) footer: String,
}

impl Menu {
    pub fn icon<I: Into<Icon>>(mut self, icon: I) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn title<S: Into<String>>(mut self, title: S) -> Self {
        self.title = title.into();
        self
    }

    pub fn subtitle<S: Into<String>>(mut self, subtitle: S) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn footer<S: Into<String>>(mut self, footer: S) -> Self {
        self.footer = footer.into();
        self
    }

    pub fn background<B: Into<Background>>(mut self, background: B) -> Self {
        self.background = Some(background.into());
        self
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    pub fn columns(mut self, columns: u16) -> Self {
        self.columns = columns;
        self
    }

    pub fn group(mut self, group: Group) -> Self {
        self.groups.push(group);
        self
    }

    pub fn groups<I: IntoIterator<Item = Group>>(mut self, groups: I) -> Self {
        self.groups.extend(groups);
        self
    }

    pub fn command(mut self, command: Command) -> Self {
        self.commands.push(command);
        self
    }

    pub fn commands<I: IntoIterator<Item = Command>>(mut self, commands: I) -> Self {
        self.commands.extend(commands);
        self
    }

    pub fn render(self) -> Result<Image> {
        let options = nimuo::RenderOptions::from((800, nimuo::auto())).fonts(&fonts()?);
        nimuo::render(self, options)
    }
}
