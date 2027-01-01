use crate::{Command, Icon};

pub fn group<S: Into<String>>(name: S) -> Group {
    Group {
        name: name.into(),
        icon: None,
        commands: Vec::new(),
    }
}

#[derive(Clone, Debug)]
pub struct Group {
    pub(crate) name: String,
    pub(crate) icon: Option<Icon>,
    pub(crate) commands: Vec<Command>,
}

impl Group {
    pub fn icon<I: Into<Icon>>(mut self, icon: I) -> Self {
        self.icon = Some(icon.into());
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
}
