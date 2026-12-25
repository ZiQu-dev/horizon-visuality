//! The original's three list options, kept in one text file the player edits. The switches
//! and numbers are ordinary mod settings.

pub const FILE: &str = "lists.txt";

pub const DEFAULT_FILE: &str = "\
# Visuality's lists. One entry per line; lines starting with # are comments.
# Saved changes apply when you rejoin the world or reload resources (F3+T).

[hit_particles]
# entity/particle
# The particle is one of visuality: bone, wither_bone, emerald, feather,
# cold_feather, warm_feather, soul, charge; or a vanilla one, such as heart, crit, cloud,
# smoke, flame, note, witch, end_rod, happy_villager or damage_indicator.
minecraft:skeleton/visuality:bone
minecraft:skeleton_horse/visuality:bone
minecraft:stray/visuality:bone
minecraft:wither_skeleton/visuality:wither_bone
minecraft:chicken/visuality:feather
minecraft:villager/visuality:emerald
minecraft:zombie_villager/visuality:emerald

[shiny_armor]
# An item id, or #tag
minecraft:golden_helmet
minecraft:golden_chestplate
minecraft:golden_leggings
minecraft:golden_boots
minecraft:diamond_helmet
minecraft:diamond_chestplate
minecraft:diamond_leggings
minecraft:diamond_boots

[shiny_blocks]
# A block id, or #tag
#minecraft:gold_ores
#minecraft:diamond_ores
#minecraft:emerald_ores
minecraft:amethyst_cluster
";

/// What 0.1.2's file lacks: the original's 0.8.0 entries and the particle comment.
const PARTICLE_HELP: &str = "\
# The particle is one of visuality: bone, wither_bone, emerald, feather,
# cold_feather, warm_feather, soul, charge; or a vanilla one, such as heart, crit, cloud,
# smoke, flame, note, witch, end_rod, happy_villager or damage_indicator.
";
const SINCE_0_1_2: [&str; 3] = [
    "minecraft:zombie_villager/visuality:emerald\n",
    "minecraft:amethyst_cluster\n",
    PARTICLE_HELP,
];

/// Whether `text` is the file 0.1.2 wrote, never edited: it can be replaced by the new one.
pub fn is_old_default(text: &str) -> bool {
    let old = SINCE_0_1_2
        .iter()
        .fold(DEFAULT_FILE.to_owned(), |file, added| {
            file.replace(added, "")
        });
    text == old
}

/// An item or block entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Id(String),
    /// Without its `#`.
    Tag(String),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Lists {
    /// `(entity type, particle)`.
    pub hit_particles: Vec<(String, String)>,
    pub shiny_armor: Vec<Entry>,
    pub shiny_blocks: Vec<Entry>,
}

fn namespaced(id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("minecraft:{id}")
    }
}

/// A tag entry starts with `#namespace:`, which tells it from a comment.
fn tag_of(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('#')?;
    let (namespace, path) = rest.split_once(':')?;
    let plain = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-./".contains(c))
    };
    (plain(namespace) && plain(path)).then_some(rest)
}

pub fn parse(text: &str) -> Lists {
    let mut lists = Lists::default();
    let mut section = "";
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name;
            continue;
        }
        let entry = match tag_of(line) {
            Some(tag) => Entry::Tag(tag.to_owned()),
            None if line.is_empty() || line.starts_with('#') => continue,
            None => Entry::Id(namespaced(line)),
        };
        match (section, entry) {
            ("hit_particles", Entry::Id(_)) => {
                if let Some((entity, particle)) = line.split_once('/') {
                    lists
                        .hit_particles
                        .push((namespaced(entity), namespaced(particle)));
                }
            }
            ("shiny_armor", entry) => lists.shiny_armor.push(entry),
            ("shiny_blocks", entry) => lists.shiny_blocks.push(entry),
            _ => {}
        }
    }
    lists
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_file_holds_the_original_defaults_and_comments_are_skipped() {
        let lists = parse(DEFAULT_FILE);
        assert_eq!(lists.hit_particles.len(), 7);
        assert_eq!(
            lists.hit_particles[3],
            (
                "minecraft:wither_skeleton".to_owned(),
                "visuality:wither_bone".to_owned()
            )
        );
        assert_eq!(lists.shiny_armor.len(), 8);
        let mut blocks = ["gold_ores", "diamond_ores", "emerald_ores"]
            .map(|t| Entry::Tag(format!("minecraft:{t}")))
            .to_vec();
        blocks.push(Entry::Id("minecraft:amethyst_cluster".to_owned()));
        assert_eq!(lists.shiny_blocks, blocks);
    }

    #[test]
    fn only_an_unedited_0_1_2_file_is_replaced() {
        let old = include_str!("../tests/lists-0.1.2.txt");
        assert!(is_old_default(old));
        assert!(!is_old_default(DEFAULT_FILE));
        assert!(!is_old_default(
            &old.replace("minecraft:golden_boots\n", "")
        ));
    }
}
