//! Installs a downloaded or picked map: a ZIP with a world inside (a folder holding `level.dat`,
//! or `level.dat` at the top) becomes a folder in `saves/`, ready for single player.
//! The archive is untrusted: names that climb out of the folder are refused, sizes are capped,
//! and the world is unpacked beside `saves/` first and moved in only when all of it worked.
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

/// More than any map; a ZIP bomb stops here.
const MAX_BYTES: u64 = 6 << 30;
const MAX_FILES: usize = 300_000;

#[derive(Debug, PartialEq, Eq)]
pub struct Installed {
    /// The new folder's name in `saves/`.
    pub folder: String,
    pub files: usize,
}

/// A clean relative path for a ZIP entry name, or None when it would leave the folder.
fn clean(name: &str) -> Option<PathBuf> {
    let name = name.replace('\\', "/");
    let mut out = PathBuf::new();
    for part in name.split('/') {
        match Path::new(part).components().next() {
            None => continue,
            Some(Component::Normal(p)) if part == p.to_string_lossy() && !part.contains(':') => {
                out.push(part)
            }
            Some(Component::CurDir) if part == "." => continue,
            _ => return None,
        }
    }
    Some(out)
}

/// The folder (as path components) that holds the world's `level.dat`: the shallowest one.
fn world_root(names: &[String]) -> Option<PathBuf> {
    names
        .iter()
        .filter_map(|n| clean(n))
        .filter(|p| {
            p.file_name().is_some_and(|f| f == "level.dat")
                && !p.components().any(|c| c.as_os_str() == "__MACOSX")
        })
        .min_by_key(|p| p.components().count())
        .map(|p| p.parent().map(Path::to_path_buf).unwrap_or_default())
}

fn safe_name(raw: &str) -> String {
    let s: String = raw
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || " ._-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let s = s.trim().trim_matches('.').trim().to_owned();
    if s.is_empty() {
        "Imported map".into()
    } else {
        s.chars().take(60).collect()
    }
}

fn unique(saves: &Path, wanted: &str) -> String {
    let mut name = wanted.to_owned();
    let mut n = 2;
    while saves.join(&name).exists() {
        name = format!("{wanted} ({n})");
        n += 1;
    }
    name
}

/// Unpacks `zip` into a new folder of `saves`. `fallback_name` names the world when the archive
/// has `level.dat` at its top (the file's own name, without `.zip`).
pub fn install(zip: &Path, saves: &Path, fallback_name: &str) -> Result<Installed, String> {
    let file = fs::File::open(zip).map_err(|e| format!("{}: {e}", zip.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|_| "That file isn't a readable ZIP. Pick the map's .zip file.".to_string())?;
    if archive.len() > MAX_FILES {
        return Err("That ZIP holds too many files to be a map.".into());
    }
    let names: Vec<String> = archive.file_names().map(str::to_owned).collect();
    let root = world_root(&names).ok_or_else(|| {
        "No world found in that ZIP: it has no level.dat. Maps are folders with a level.dat \
         inside; mods and resource packs are installed elsewhere."
            .to_string()
    })?;
    let title = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| fallback_name.to_owned());
    fs::create_dir_all(saves).map_err(|e| format!("{}: {e}", saves.display()))?;
    let folder = unique(saves, &safe_name(&title));
    let staging = saves.join(format!(".import-{folder}.part"));
    let _ = fs::remove_dir_all(&staging);
    let result = (|| {
        let (mut files, mut total) = (0usize, 0u64);
        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| format!("Bad ZIP entry: {e}"))?;
            let Some(path) = clean(entry.name()) else {
                return Err(format!(
                    "Refused an unsafe name in the ZIP: {}",
                    entry.name()
                ));
            };
            let Ok(inside) = path.strip_prefix(&root) else {
                continue;
            };
            if inside.as_os_str().is_empty()
                || path.components().any(|c| c.as_os_str() == "__MACOSX")
            {
                continue;
            }
            let target = staging.join(inside);
            if entry.is_dir() {
                fs::create_dir_all(&target).map_err(|e| e.to_string())?;
                continue;
            }
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out =
                fs::File::create(&target).map_err(|e| format!("{}: {e}", target.display()))?;
            let room = MAX_BYTES - total;
            let copied = std::io::copy(&mut entry.by_ref().take(room + 1), &mut out)
                .map_err(|e| format!("Unpacking failed: {e}"))?;
            if copied > room {
                return Err("That ZIP unpacks to more than a map should; stopped.".into());
            }
            total += copied;
            files += 1;
            out.flush().map_err(|e| e.to_string())?;
        }
        if !staging.join("level.dat").is_file() {
            return Err("The world's level.dat didn't unpack.".into());
        }
        fs::rename(&staging, saves.join(&folder)).map_err(|e| e.to_string())?;
        Ok(files)
    })();
    match result {
        Ok(files) => Ok(Installed { folder, files }),
        Err(e) => {
            let _ = fs::remove_dir_all(&staging);
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zip_of(path: &Path, entries: &[(&str, &[u8])]) {
        let mut w = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        for (name, data) in entries {
            w.start_file(*name, opts).unwrap();
            w.write_all(data).unwrap();
        }
        w.finish().unwrap();
    }

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("worldzip-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_world_inside_a_folder_is_installed_under_that_folder_name() {
        let d = scratch("folder");
        zip_of(
            &d.join("m.zip"),
            &[
                ("Castle/level.dat", b"x"),
                ("Castle/region/r.0.0.mca", b"y"),
                ("__MACOSX/Castle/level.dat", b"junk"),
                ("readme.txt", b"outside"),
            ],
        );
        let got = install(&d.join("m.zip"), &d.join("saves"), "m").unwrap();
        assert_eq!(
            got,
            Installed {
                folder: "Castle".into(),
                files: 2
            }
        );
        assert!(d.join("saves/Castle/region/r.0.0.mca").is_file());
        assert!(!d.join("saves/Castle/readme.txt").exists());
        let again = install(&d.join("m.zip"), &d.join("saves"), "m").unwrap();
        assert_eq!(again.folder, "Castle (2)");
        assert!(
            fs::read_dir(d.join("saves")).unwrap().all(|e| !e
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with('.'))
        );
    }

    #[test]
    fn level_dat_at_the_top_uses_the_file_name() {
        let d = scratch("top");
        zip_of(
            &d.join("m.zip"),
            &[("level.dat", b"x"), ("data/a.dat", b"y")],
        );
        let got = install(&d.join("m.zip"), &d.join("saves"), "My Map").unwrap();
        assert_eq!(got.folder, "My Map");
        assert!(d.join("saves/My Map/data/a.dat").is_file());
    }

    #[test]
    fn a_zip_without_a_world_or_with_climbing_names_is_refused() {
        let d = scratch("bad");
        zip_of(&d.join("a.zip"), &[("pack.mcmeta", b"x")]);
        assert!(
            install(&d.join("a.zip"), &d.join("saves"), "a")
                .unwrap_err()
                .contains("level.dat")
        );
        zip_of(
            &d.join("b.zip"),
            &[("W/level.dat", b"x"), ("W/../../evil.txt", b"y")],
        );
        assert!(install(&d.join("b.zip"), &d.join("saves"), "b").is_err());
        assert!(!d.join("evil.txt").exists());
        assert!(!d.join("saves/evil.txt").exists());
        assert!(
            !d.join("saves/W").exists(),
            "a failed import leaves nothing behind"
        );
        fs::write(d.join("c.zip"), b"not a zip").unwrap();
        assert!(install(&d.join("c.zip"), &d.join("saves"), "c").is_err());
    }

    #[test]
    fn names_are_cleaned() {
        assert_eq!(clean("a/b/c.txt"), Some(PathBuf::from("a/b/c.txt")));
        assert_eq!(clean("a\\b"), Some(PathBuf::from("a/b")));
        assert_eq!(clean("../x"), None);
        assert_eq!(clean("/abs"), Some(PathBuf::from("abs")));
        assert_eq!(clean("C:/x"), None);
        assert_eq!(safe_name("a/b:c"), "a_b_c");
        assert_eq!(safe_name("..."), "Imported map");
    }
}
