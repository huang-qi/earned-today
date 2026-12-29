//! Read and install validated appearance packages. Keep one rollback per source.
use super::{archive, entry, manifest, parse, preview, rgba, valid_id, Manifest, Pack, MAX_ZIP};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

fn io_error(_: std::io::Error) -> String {
    "外观文件读写失败，请检查文件和目录权限".into()
}

pub fn read_zip(path: &Path) -> Result<Vec<u8>, String> {
    let meta = path.symlink_metadata().map_err(io_error)?;
    if !meta.is_file() {
        return Err("请选择普通 ZIP 文件".into());
    }
    if meta.len() > MAX_ZIP as u64 {
        return Err("外观包超过 16 MiB".into());
    }
    let mut data = Vec::with_capacity(meta.len() as usize + 1);
    fs::File::open(path)
        .map_err(io_error)?
        .take(MAX_ZIP as u64 + 1)
        .read_to_end(&mut data)
        .map_err(io_error)?;
    if data.len() > MAX_ZIP {
        return Err("外观包超过 16 MiB".into());
    }
    Ok(data)
}

pub fn key(source: &str, m: &Manifest) -> Result<String, String> {
    if !matches!(source, "local" | "github") || !valid_id(&m.theme.id) || !valid_id(&m.role.id) {
        return Err("外观来源或标识无效".into());
    }
    Ok(format!("{source}:{}:{}", m.theme.id, m.role.id))
}

// Underscores are not allowed in v1 IDs. Avoid colons in Windows file names.
fn installed(root: &Path, id: &str) -> Result<PathBuf, String> {
    let mut parts = id.split(':');
    if !matches!(parts.next(), Some("local" | "github"))
        || !parts.next().is_some_and(valid_id)
        || !parts.next().is_some_and(valid_id)
        || parts.next().is_some()
    {
        return Err("外观标识无效".into());
    }
    Ok(root.join(format!("{}.zip", id.replace(':', "_"))))
}

pub fn list(root: &Path) -> Vec<String> {
    let mut keys = Vec::new();
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                let id = stem.replace('_', ":");
                if installed(root, &id).as_ref() == Ok(&path)
                    && entry.file_type().is_ok_and(|ty| ty.is_file())
                {
                    keys.push(id);
                }
            }
        }
    }
    keys.sort();
    keys
}

fn check_key(id: &str, m: &Manifest) -> Result<(), String> {
    if key(id.split(':').next().unwrap_or_default(), m)? != id {
        return Err("外观内容与文件标识不一致".into());
    }
    Ok(())
}

// Theme menus need the display name, without decoding a full sprite sheet.
fn installed_manifest(root: &Path, id: &str) -> Result<Manifest, String> {
    let data = read_zip(&installed(root, id)?)?;
    let m = manifest(&mut archive(&data)?)?;
    check_key(id, &m)?;
    Ok(m)
}

pub fn theme_name(root: &Path, id: &str) -> Result<String, String> {
    Ok(installed_manifest(root, id)?.theme.name)
}

pub fn installed_version(root: &Path, id: &str) -> Result<u32, String> {
    Ok(installed_manifest(root, id)?.version)
}

// A card needs only the small images. Validate the entire pack at installation
// and activation, not on each visit to Settings.
pub fn card(root: &Path, id: &str) -> Result<(Manifest, Vec<u8>, Vec<u8>), String> {
    let data = read_zip(&installed(root, id)?)?;
    let mut zip = archive(&data)?;
    let m = manifest(&mut zip)?;
    check_key(id, &m)?;
    let image = preview(&mut zip, &m, None)?;
    let loot = entry(&mut zip, "loot.png")?;
    rgba(&loot, 256, 64)?;
    Ok((m, image, loot))
}

pub fn load(root: &Path, id: &str) -> Result<Pack, String> {
    let pack = parse(&read_zip(&installed(root, id)?)?)?;
    check_key(id, &pack.manifest)?;
    Ok(pack)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut file = fs::File::create_new(&tmp)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub fn install(root: &Path, source: &str, bytes: &[u8]) -> Result<(String, Pack), String> {
    let pack = parse(bytes)?;
    let id = key(source, &pack.manifest)?;
    let path = installed(root, &id)?;
    fs::create_dir_all(root).map_err(io_error)?;
    if path.try_exists().map_err(io_error)? {
        let old = read_zip(&path)?;
        if bytes == old {
            return Ok((id, pack));
        }
        let m = manifest(&mut archive(&old)?)?;
        check_key(&id, &m)?;
        if m.version >= pack.manifest.version {
            return Err("已有同版本或更高版本，请提高外观包版本号".into());
        }
        write_atomic(&path.with_extension("bak"), &old).map_err(io_error)?;
    }
    write_atomic(&path, bytes).map_err(io_error)?;
    Ok((id, pack))
}

pub fn can_rollback(root: &Path, id: &str) -> bool {
    installed(root, id).is_ok_and(|path| path.with_extension("bak").is_file())
}

pub fn rollback(root: &Path, id: &str) -> Result<Pack, String> {
    let path = installed(root, id)?;
    let backup = path.with_extension("bak");
    let pack = parse(&read_zip(&backup)?)?;
    check_key(id, &pack.manifest)?;
    fs::rename(backup, path).map_err(io_error)?;
    Ok(pack)
}

pub fn remove(root: &Path, id: &str) -> Result<(), String> {
    let path = installed(root, id)?;
    let backup = path.with_extension("bak");
    if backup.try_exists().map_err(io_error)? {
        fs::remove_file(backup).map_err(io_error)?;
    }
    fs::remove_file(path).map_err(io_error)
}
