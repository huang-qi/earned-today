// A role has one card. Its built-in, store and imported copies keep independent
// persistence keys so changing the visible source never replaces another copy.
use crate::theme::{Choice, SKINS, THEMES};

#[derive(Debug, PartialEq)]
pub enum Source {
    Builtin(Choice),
    Package(String),
}

impl Source {
    pub fn key(&self) -> &str {
        match self {
            Self::Builtin(c) => SKINS[c.scene(false)].id,
            Self::Package(key) => key,
        }
    }

    fn role_id(&self) -> &str {
        match self {
            // The original forest skin predates v1. The sample ZIP is its portable version.
            Self::Builtin(_) if self.key() == "forest" => "rabbit",
            Self::Builtin(_) => self.key(),
            Self::Package(key) => key.rsplit(':').next().unwrap(),
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Builtin(_) => "内置",
            Self::Package(key) if key.starts_with("github:") => "商城",
            Self::Package(_) => "导入",
        }
    }
}

pub struct Group {
    pub id: String,
    pub roles: Vec<Vec<Source>>,
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub family: usize,
    pub role: usize,
    pub copy: usize,
}

pub fn groups(keys: Vec<String>) -> Vec<Group> {
    let mut groups: Vec<_> = THEMES
        .iter()
        .enumerate()
        .map(|(family, theme)| Group {
            id: theme.id.to_owned(),
            roles: (0..theme.roles.len())
                .map(|role| vec![Source::Builtin(Choice { family, role })])
                .collect(),
        })
        .collect();
    // pack::list has already checked the filename and sorted the keys.
    for key in keys {
        let (_, identity) = key.split_once(':').unwrap();
        let (theme, role) = identity.split_once(':').unwrap();
        let family = groups
            .iter()
            .position(|g| g.id == theme)
            .unwrap_or_else(|| {
                groups.push(Group {
                    id: theme.to_owned(),
                    roles: Vec::new(),
                });
                groups.len() - 1
            });
        let roles = &mut groups[family].roles;
        if let Some(copies) = roles.iter_mut().find(|r| r[0].role_id() == role) {
            copies.push(Source::Package(key));
        } else {
            roles.push(vec![Source::Package(key)]);
        }
    }
    groups
}

pub fn locate(groups: &[Group], key: &str) -> Option<Position> {
    if !key.contains(':') {
        let Choice { family, role } = Choice::from_skin(key);
        return Some(Position {
            family,
            role,
            copy: 0,
        });
    }
    for (family, group) in groups.iter().enumerate() {
        for (role, copies) in group.roles.iter().enumerate() {
            if let Some(copy) = copies.iter().position(|s| s.key() == key) {
                return Some(Position { family, role, copy });
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_builtin_and_both_install_channels_share_a_card() {
        let keys = [
            "github:legacy.pond:cat",
            "local:legacy.pond:cat",
            "local:legacy.pond:new",
        ];
        let groups = groups(keys.map(str::to_owned).to_vec());
        let base = locate(&groups, "cat").unwrap();
        let roles = &groups[base.family].roles;
        assert_eq!(groups.len(), THEMES.len());
        assert_eq!(roles.len(), 3);
        assert_eq!(roles[0].len(), 3);
        assert_eq!(roles[0][0].key(), "cat");
        for (idx, key) in keys.iter().take(2).enumerate() {
            assert_eq!(
                locate(&groups, key),
                Some(Position {
                    copy: idx + 1,
                    ..base
                })
            );
        }
        assert_eq!(locate(&groups, keys[2]), Some(Position { role: 2, ..base }));
    }
    #[test]
    fn matching_role_ids_only_merge_within_the_same_theme() {
        let groups = groups(vec![
            "local:demo.forest:rabbit".into(),
            "local:night:rabbit".into(),
        ]);
        assert_eq!(groups.len(), THEMES.len() + 1);
        assert_eq!(
            locate(&groups, "local:night:rabbit").unwrap().family,
            THEMES.len()
        );
        let forest = locate(&groups, "forest").unwrap();
        assert_eq!(
            locate(&groups, "local:demo.forest:rabbit"),
            Some(Position { copy: 1, ..forest })
        );
        assert_eq!(groups[forest.family].roles.len(), 2);
    }
}
