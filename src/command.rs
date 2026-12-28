use crate::Icon;

pub fn command<S: Into<String>>(name: S) -> Command {
    Command {
        name: name.into(),
        icon: None,
        description: String::new(),
        aliases: Vec::new(),
    }
}

#[derive(Clone, Debug)]
pub struct Command {
    pub(crate) name: String,
    pub(crate) icon: Option<Icon>,
    pub(crate) description: String,
    pub(crate) aliases: Vec<String>,
}

impl Command {
    pub fn icon<I: Into<Icon>>(mut self, icon: I) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn description<S: Into<String>>(mut self, description: S) -> Self {
        self.description = description.into();
        self
    }

    pub fn alias<S: Into<String>>(mut self, alias: S) -> Self {
        self.aliases.push(alias.into());
        self
    }

    pub fn aliases<I, S>(mut self, aliases: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.aliases.extend(aliases.into_iter().map(Into::into));
        self
    }
}
