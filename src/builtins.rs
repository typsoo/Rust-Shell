#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Builtin {
    Echo,
    Type,
    Exit,
    Pwd,
    Cd,
}

impl Builtin {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "echo" => Some(Self::Echo),
            "type" => Some(Self::Type),
            "exit" => Some(Self::Exit),
            "pwd" => Some(Self::Pwd),
            "cd" => Some(Self::Cd),
            _ => None,
        }
    }
}
