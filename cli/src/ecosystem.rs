#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ecosystem {
    Typescript,
    React,
    Go,
    Rust,
    Db,
}

// the fixed key order: every list the CLI writes follows it
pub(crate) const ALL: [Ecosystem; 5] = [
    Ecosystem::Typescript,
    Ecosystem::React,
    Ecosystem::Go,
    Ecosystem::Rust,
    Ecosystem::Db,
];

impl Ecosystem {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Ecosystem::Typescript => "typescript",
            Ecosystem::React => "react",
            Ecosystem::Go => "go",
            Ecosystem::Rust => "rust",
            Ecosystem::Db => "db",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Ecosystem> {
        ALL.into_iter().find(|ecosystem| ecosystem.name() == name)
    }
}

// Task 8 adds the first non-test caller
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn names(ecosystems: &[Ecosystem]) -> Vec<String> {
    ecosystems
        .iter()
        .map(|ecosystem| ecosystem.name().to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{names, Ecosystem, ALL};

    #[test]
    fn names_lists_the_keys() {
        assert_eq!(names(&[Ecosystem::Go]), ["go"]);
    }

    #[test]
    fn from_name_inverts_name_for_every_ecosystem() {
        for ecosystem in ALL {
            assert_eq!(Ecosystem::from_name(ecosystem.name()), Some(ecosystem));
        }
    }
}
