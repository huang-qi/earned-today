//! One v1 appearance is an opaque ZIP on disk. Archive paths are never extracted.
use serde::Deserialize;
use std::io::{Cursor, Read};
use zip::ZipArchive;

mod storage;
#[cfg(test)]
pub(crate) use storage::key;
pub use storage::{
    can_rollback, card, install, installed_version, list, load, read_zip, remove, rollback,
    theme_name,
};

pub const MAX_ZIP: usize = 16 * 1024 * 1024;
const UNPACKED: u64 = 64 * 1024 * 1024;
const FILES: [&str; 6] = [
    "manifest.json",
    "day.png",
    "avatar.png",
    "loot.png",
    "night.png",
    "preview.png",
];

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Manifest {
    pub schema_version: u32,
    pub version: u32,
    pub author: String,
    pub theme: Identity,
    pub role: Identity,
    #[serde(default)]
    pub note: String,
    pub sheet: Sheet,
    pub clips: Clips,
    pub drop: DropPoint,
    #[serde(default)]
    pub effects: crate::effects::Effects,
    pub loot: Loot,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    pub id: String,
    pub name: String,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sheet {
    pub scale: u32,
    pub columns: u32,
    pub rows: u32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clips {
    pub idle: Clip,
    pub earn: Clip,
    pub rest: Clip,
    #[serde(alias = "carry")]
    pub bonus: Option<Clip>,
    #[serde(skip)]
    pub legacy_carry: bool,
}
impl Clips {
    fn all(&self) -> impl Iterator<Item = Clip> {
        [self.idle, self.earn, self.rest]
            .into_iter()
            .chain(self.bonus)
    }
}
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    pub start: u32,
    pub count: u32,
    pub fps: u32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropPoint {
    pub frame: u32,
    pub x: u32,
    pub y: u32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loot {
    pub title: String,
    pub levels: [String; 5],
}
#[derive(Debug)]
pub struct Pack {
    pub manifest: Manifest,
    pub day: std::borrow::Cow<'static, [u8]>,
    pub night: Option<std::borrow::Cow<'static, [u8]>>,
    pub avatar: Vec<u8>,
    pub loot: Vec<u8>,
    pub preview: Vec<u8>,
}

pub(crate) fn valid_id(id: &str) -> bool {
    id.len() <= 64
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id.split('.').all(|s| {
            !s.is_empty()
                && s.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        })
}
pub(crate) fn label(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.chars().count() <= max && !s.chars().any(char::is_control)
}

impl Manifest {
    fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 || self.version == 0 {
            return Err("不支持的外观包版本".into());
        }
        if !valid_id(&self.theme.id)
            || !valid_id(&self.role.id)
            || !label(&self.author, 64)
            || self.note.chars().count() > 48
            || self.note.chars().any(char::is_control)
            || !label(&self.theme.name, 12)
            || !label(&self.role.name, 12)
            || !label(&self.loot.title, 12)
            || self
                .loot
                .levels
                .iter()
                .enumerate()
                .any(|(i, s)| !label(s, 12) || self.loot.levels[..i].contains(s))
        {
            return Err("外观包标识、名称或收藏等级无效".into());
        }
        let s = &self.sheet;
        if !matches!(s.scale, 1 | 2 | 4)
            || !(1..=32).contains(&s.columns)
            || !(1..=32).contains(&s.rows)
        {
            return Err("图集比例或行列数无效".into());
        }
        let (w, h) = (148 * s.columns * s.scale, 76 * s.rows * s.scale);
        if w.max(h) > 4096 || w * h > 8_388_608 {
            return Err("图集超出大小限制".into());
        }
        for c in self.clips.all() {
            if c.count == 0
                || c.start.saturating_add(c.count) > s.columns * s.rows
                || !(1..=30).contains(&c.fps)
            {
                return Err("动画帧范围或帧率无效".into());
            }
        }
        if self.drop.frame >= self.clips.earn.count || self.drop.x >= 296 || self.drop.y >= 152 {
            return Err("掉落帧或落点超出范围".into());
        }
        Ok(())
    }
}

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

fn archive(bytes: &[u8]) -> Result<Archive<'_>, String> {
    if bytes.len() > MAX_ZIP {
        return Err("外观包超过 16 MiB".into());
    }
    // zip 2 indexes entries by name. Check the original count before it
    // collapses duplicate entries. A six-file v1 bundle never needs ZIP64.
    let tail = &bytes[bytes.len().saturating_sub(65535 + 22)..];
    let end = tail
        .windows(4)
        .rposition(|s| s == b"PK\x05\x06")
        .map(|i| &tail[i..])
        .filter(|s| s.len() >= 22 && s.len() == 22 + u16::from_le_bytes([s[20], s[21]]) as usize)
        .ok_or("ZIP 目录损坏")?;
    let count = u16::from_le_bytes([end[10], end[11]]) as usize;
    if !(4..=6).contains(&count) || end[8..10] != end[10..12] {
        return Err("ZIP 根目录应有 4 到 6 个文件".into());
    }
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(|_| "无法读取 ZIP")?;
    if zip.len() != count || zip.offset() != 0 || zip.zip64_comment().is_some() {
        return Err("ZIP 含重复文件或不支持的格式".into());
    }
    let mut remaining = UNPACKED;
    for i in 0..count {
        let f = zip.by_index_raw(i).map_err(|_| "ZIP 目录损坏")?;
        if !FILES.contains(&f.name())
            || f.name_raw() != f.name().as_bytes()
            || !f.is_file()
            || f.encrypted()
            || !matches!(f.unix_mode().unwrap_or(0) & 0o170000, 0 | 0o100000)
        {
            return Err("外观包只接受规定的清单和 PNG 文件".into());
        }
        let start = usize::try_from(f.header_start()).map_err(|_| "ZIP 偏移无效")?;
        let local = bytes
            .get(start..)
            .filter(|s| s.len() >= 30)
            .ok_or("ZIP 文件头损坏")?;
        let len = u16::from_le_bytes([local[26], local[27]]) as usize;
        if local.get(30..30 + len) != Some(f.name_raw()) {
            return Err("ZIP 文件名不一致".into());
        }
        if f.name() == "manifest.json" && f.size() > 65536 {
            return Err("清单超过 64 KiB".into());
        }
        remaining = remaining
            .checked_sub(f.size())
            .ok_or("外观包解压后超过 64 MiB")?;
    }
    Ok(zip)
}

fn entry(zip: &mut Archive<'_>, name: &str) -> Result<Vec<u8>, String> {
    let f = zip
        .by_name(name)
        .map_err(|_| format!("缺少或无法读取 {name}"))?;
    let n = f.size();
    let mut data = Vec::with_capacity(n as usize + 1);
    f.take(n + 1)
        .read_to_end(&mut data)
        .map_err(|_| format!("{name} 已损坏"))?;
    if data.len() as u64 != n {
        return Err(format!("{name} 长度不符"));
    }
    Ok(data)
}
fn manifest(zip: &mut Archive<'_>) -> Result<Manifest, String> {
    parse_manifest(&entry(zip, "manifest.json")?)
}

pub fn parse_manifest(bytes: &[u8]) -> Result<Manifest, String> {
    let mut m: Manifest = serde_json::from_slice(bytes).map_err(|_| "外观清单格式有误")?;
    // Serde accepts structs as positional arrays too. v1 permits only named
    // objects at these locations. Keep typed parsing above to reject duplicates.
    let json: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| "外观清单格式有误")?;
    for field in [
        "",
        "/theme",
        "/role",
        "/sheet",
        "/clips",
        "/clips/idle",
        "/clips/earn",
        "/clips/rest",
        "/drop",
        "/loot",
    ] {
        if !json.pointer(field).is_some_and(|v| v.is_object()) {
            return Err("清单必须按字段名称填写".into());
        }
    }
    if json.get("effects").is_some_and(|v| !v.is_object()) {
        return Err("动效配置必须为对象".into());
    }
    if ["/clips/bonus", "/clips/carry"]
        .iter()
        .any(|path| json.pointer(path).is_some_and(|v| !v.is_object()))
    {
        return Err("彩蛋动作必须为对象".into());
    }
    m.clips.legacy_carry = json.pointer("/clips/carry").is_some();
    m.validate()?;
    Ok(m)
}

fn reader(bytes: &[u8], width: u32, height: u32) -> Result<png::Reader<&[u8]>, String> {
    let mut decoder = png::Decoder::new(bytes);
    let info = decoder.read_header_info().map_err(|_| "PNG 文件头损坏")?;
    if info.size() != (width, height)
        || width.max(height) > 4096
        || width * height > 8_388_608
        || info.color_type != png::ColorType::Rgba
        || info.bit_depth != png::BitDepth::Eight
    {
        return Err(format!("需要 {width}×{height} RGBA8 PNG"));
    }
    let reader = decoder.read_info().map_err(|_| "PNG 信息无效")?;
    if reader.info().animation_control.is_some() || reader.info().frame_control.is_some() {
        return Err("需要静态 PNG 图集".into());
    }
    Ok(reader)
}

pub fn rgba(bytes: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let mut reader = reader(bytes, width, height)?;
    let mut data = vec![0; (width * height * 4) as usize];
    reader.next_frame(&mut data).map_err(|_| "PNG 图像损坏")?;
    reader.finish().map_err(|_| "PNG 数据不完整")?;
    if data.chunks_exact(4).all(|px| px[3] == 0) {
        return Err("图片完全透明".into());
    }
    Ok(data)
}

// A full sheet can occupy 32 MiB. Check each used cell as the rows arrive.
// Keep the pixels only for a missing preview or to reconstruct interlaced rows.
fn scene(m: &Manifest, bytes: &[u8], keep: bool) -> Result<Option<Vec<u8>>, String> {
    let s = &m.sheet;
    let (w, h, cols) = (148 * s.scale, 76 * s.scale, s.columns);
    let (width, height) = (w * cols, h * s.rows);
    let mut reader = reader(bytes, width, height)?;
    let mut seen = vec![false; (cols * s.rows) as usize];
    let mut check = |y: u32, line: &[u8]| {
        let start = (y / h * cols) as usize;
        for (col, part) in line.chunks_exact(w as usize * 4).enumerate() {
            let visible = &mut seen[start + col];
            if !*visible {
                *visible = part.chunks_exact(4).any(|px| px[3] != 0);
            }
        }
    };
    let pixels = if keep || reader.info().interlaced {
        let mut data = vec![0; (width * height * 4) as usize];
        reader.next_frame(&mut data).map_err(|_| "PNG 图像损坏")?;
        for (y, line) in data.chunks_exact(width as usize * 4).enumerate() {
            check(y as u32, line)
        }
        keep.then_some(data)
    } else {
        for y in 0..height {
            let row = reader
                .next_row()
                .map_err(|_| "PNG 图像损坏")?
                .ok_or("PNG 数据不完整")?;
            check(y, row.data());
        }
        None
    };
    reader.finish().map_err(|_| "PNG 数据不完整")?;
    for c in m.clips.all() {
        for i in c.start..c.start + c.count {
            if !seen[i as usize] {
                return Err(format!("图集第 {i} 帧为空"));
            }
        }
    }
    Ok(pixels)
}

fn preview(zip: &mut Archive<'_>, m: &Manifest, day: Option<&[u8]>) -> Result<Vec<u8>, String> {
    if zip.index_for_name("preview.png").is_some() {
        let bytes = entry(zip, "preview.png")?;
        rgba(&bytes, 296, 152).map_err(|e| format!("preview.png {e}"))?;
        return Ok(bytes);
    }
    // Nearest-neighbour sampling preserves the pixel grid of the first idle pose.
    let data;
    let pixels = if let Some(p) = day {
        p
    } else {
        data = scene(m, &entry(zip, "day.png")?, true)?.expect("requested pixels");
        &data
    };
    let s = &m.sheet;
    let first = m.clips.idle.start;
    let mut frame = Vec::with_capacity(296 * 152 * 4);
    for y in 0..152 {
        for x in 0..296 {
            let u = (first % s.columns * 296 + x) * s.scale / 2;
            let v = (first / s.columns * 152 + y) * s.scale / 2;
            let i = ((v * s.columns * 148 * s.scale + u) * 4) as usize;
            frame.extend_from_slice(&pixels[i..i + 4]);
        }
    }
    let mut png = Vec::new();
    let mut enc = png::Encoder::new(&mut png, 296, 152);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .and_then(|mut writer| writer.write_image_data(&frame))
        .map_err(|_| "预览图生成失败")?;
    Ok(png)
}

pub fn parse(bytes: &[u8]) -> Result<Pack, String> {
    let mut zip = archive(bytes)?;
    let manifest = manifest(&mut zip)?;
    let avatar = entry(&mut zip, "avatar.png")?;
    rgba(&avatar, 112, 112).map_err(|e| format!("avatar.png {e}"))?;
    let loot = entry(&mut zip, "loot.png")?;
    let icons = rgba(&loot, 256, 64).map_err(|e| format!("loot.png {e}"))?;
    for k in 0..4 {
        let alpha = |x: usize, y: usize| icons[((y * 256) + k * 64 + x) * 4 + 3];
        if [alpha(0, 0), alpha(63, 0), alpha(0, 63), alpha(63, 63)] != [0; 4]
            || !(0..64).any(|y| (0..64).any(|x| alpha(x, y) >= 128))
        {
            return Err(format!("第 {} 个战利品为空或四角不透明", k + 1));
        }
    }
    let day = entry(&mut zip, "day.png")?;
    let pixels = scene(&manifest, &day, zip.index_for_name("preview.png").is_none())
        .map_err(|e| format!("day.png {e}"))?;
    let preview = preview(&mut zip, &manifest, pixels.as_deref())?;
    drop(pixels);
    let night = if zip.index_for_name("night.png").is_some() {
        let data = entry(&mut zip, "night.png")?;
        scene(&manifest, &data, false).map_err(|e| format!("night.png {e}"))?;
        Some(data)
    } else {
        None
    };
    Ok(Pack {
        manifest,
        day: day.into(),
        night: night.map(Into::into),
        avatar,
        loot,
        preview,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::{fs, io::Write};
    use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

    const EXAMPLE: &[u8] = include_bytes!("../examples/rabbit-v1.zip");
    const JSON: &str = include_str!("../examples/rabbit/manifest.json");

    #[test]
    fn streaming_checks_all_used_cells_and_truncation() {
        let m = parse_manifest(JSON.as_bytes()).unwrap();
        let bytes = include_bytes!("../examples/rabbit/day.png");
        assert!(scene(&m, bytes, false).unwrap().is_none());
        assert_eq!(
            scene(&m, bytes, true).unwrap().unwrap(),
            rgba(bytes, 1184, 304).unwrap()
        );
        assert!(scene(&m, &bytes[..bytes.len() / 2], false).is_err());
        let mut pixels = rgba(bytes, 1184, 304).unwrap();
        let i = m.clips.rest.start as usize;
        for y in i / 8 * 76..i / 8 * 76 + 76 {
            let start = 4 * (y * 1184 + i % 8 * 148);
            pixels[start..start + 148 * 4].fill(0);
        }
        let mut out = vec![];
        let mut enc = png::Encoder::new(&mut out, 1184, 304);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .unwrap()
            .write_image_data(&pixels)
            .unwrap();
        for keep in [false, true] {
            assert_eq!(
                scene(&m, &out, keep).unwrap_err(),
                format!("图集第 {i} 帧为空")
            );
        }
    }

    pub(crate) fn bundle(manifest: &str, extra: Option<&str>) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        for (name, data) in [
            ("manifest.json", manifest.as_bytes()),
            ("day.png", include_bytes!("../examples/rabbit/day.png")),
            (
                "avatar.png",
                include_bytes!("../examples/rabbit/avatar.png"),
            ),
            ("loot.png", include_bytes!("../examples/rabbit/loot.png")),
        ] {
            zip.start_file(name, options).unwrap();
            zip.write_all(data).unwrap();
        }
        match extra {
            Some("link") => zip.add_symlink("night.png", "day.png", options).unwrap(),
            Some(name) => {
                zip.start_file(name, options).unwrap();
                zip.write_all(include_bytes!("../examples/rabbit/day.png"))
                    .unwrap();
            }
            None => {}
        }
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn supplied_and_generated_previews() {
        let pack = parse(EXAMPLE).unwrap();
        assert_eq!(
            pack.preview,
            include_bytes!("../examples/rabbit/preview.png")
        );
        assert!(pack.night.is_none());
        let without = parse(&bundle(JSON, Some("night.png"))).unwrap();
        assert_eq!(without.night.as_ref(), Some(&without.day));
        assert_eq!(
            rgba(&without.preview, 296, 152).unwrap().len(),
            296 * 152 * 4
        );
        assert!(rgba(&without.day[..80], 1184, 304).is_err());
        assert!(rgba(&without.day, 112, 112).is_err());
    }

    #[test]
    fn bonus_clip_is_optional_and_uses_the_same_frame_checks() {
        assert!(parse_manifest(JSON.as_bytes())
            .unwrap()
            .clips
            .bonus
            .is_none());
        let mut m: serde_json::Value = serde_json::from_str(JSON).unwrap();
        m["clips"]["carry"] = serde_json::json!({"start": 24, "count": 4, "fps": 8});
        let pack = parse(&bundle(&m.to_string(), Some("night.png"))).unwrap();
        assert_eq!(pack.manifest.clips.bonus.unwrap().start, 24);
        assert!(pack.manifest.clips.legacy_carry);
        m["clips"]["bonus"] = m["clips"]["carry"].clone();
        assert!(parse_manifest(m.to_string().as_bytes()).is_err());
        m["clips"].as_object_mut().unwrap().remove("carry");
        assert_eq!(
            parse_manifest(m.to_string().as_bytes())
                .unwrap()
                .clips
                .bonus
                .unwrap()
                .start,
            24
        );
        for bad in [
            serde_json::Value::Null,
            serde_json::json!([24, 4, 8]),
            serde_json::json!({"start": 24, "count": 4, "fps": 31}),
            serde_json::json!({"start": 31, "count": 2, "fps": 8}),
        ] {
            m["clips"]["bonus"] = bad;
            assert!(parse_manifest(m.to_string().as_bytes()).is_err());
        }
        // The example has 32 slots, but the last four are transparent.
        m["clips"]["bonus"] = serde_json::json!({"start": 27, "count": 2, "fps": 8});
        let error = parse(&bundle(&m.to_string(), None)).unwrap_err();
        assert!(error.contains("第 28 帧为空"));
    }

    #[test]
    fn rejects_invalid_manifest_and_empty_frame() {
        for (from, to) in [
            ("demo.forest", "../forest"),
            (r#"{ "scale": 1, "columns": 8, "rows": 4 }"#, "[1,8,4]"),
            ("\"count\": 12", "\"count\": 4294967295"),
            ("\"fps\": 12", "\"fps\": 0"),
            ("\"start\": 20", "\"start\": 24"),
            ("\"frame\": 4", "\"frame\": 12"),
            ("\"x\": 218", "\"x\": 296"),
            ("\"note\"", "\"script\""),
            ("皇冠", "金币"),
        ] {
            assert!(
                parse(&bundle(&JSON.replace(from, to), None)).is_err(),
                "{to}"
            );
        }
    }

    #[test]
    fn rejects_invalid_zip_before_writing() {
        for extra in [
            "../file",
            "link",
            "unexpected",
            "folder/role",
            "preview.png",
        ] {
            assert!(parse(&bundle(JSON, Some(extra))).is_err());
        }
        let mut duplicate = bundle(JSON, Some("foo.png"));
        for i in 0..duplicate.len() - 7 {
            if &duplicate[i..i + 7] == b"foo.png" {
                duplicate[i..i + 7].copy_from_slice(b"day.png");
            }
        }
        assert!(archive(&duplicate).is_err());
        assert!(archive(&bundle(&" ".repeat(65537), None)).is_err());
        assert!(archive(&EXAMPLE[..EXAMPLE.len() - 1]).is_err());
    }

    #[test]
    fn installs_upgrades_rolls_back_and_removes_only_its_own_copy() {
        let dir = std::env::temp_dir().join(format!("earned-pack-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let original = dir.join("author.zip");
        fs::write(&original, EXAMPLE).unwrap();
        let (id, _) = install(&dir, "local", EXAMPLE).unwrap();
        assert_eq!(id, "local:demo.forest:rabbit");
        assert_eq!(list(&dir), [id.clone()]);
        assert_eq!(card(&dir, &id).unwrap().0.version, 1);
        install(&dir, "local", EXAMPLE).unwrap();
        assert!(!can_rollback(&dir, &id));
        assert!(install(&dir, "local", &bundle(JSON, None)).is_err());
        let update = bundle(&JSON.replace("\"version\": 1", "\"version\": 2"), None);
        install(&dir, "local", &update).unwrap();
        assert!(can_rollback(&dir, &id));
        assert!(install(&dir, "local", EXAMPLE).is_err());
        assert!(install(&dir, "local", b"bad zip").is_err());
        assert_eq!(load(&dir, &id).unwrap().manifest.version, 2);
        assert_eq!(rollback(&dir, &id).unwrap().manifest.version, 1);
        assert!(!can_rollback(&dir, &id));
        let (other, _) = install(&dir, "github", EXAMPLE).unwrap();
        assert!(remove(&dir, "local:../author:rabbit").is_err());
        remove(&dir, &id).unwrap();
        assert_eq!(list(&dir), [other.clone()]);
        remove(&dir, &other).unwrap();
        assert_eq!(read_zip(&original).unwrap(), EXAMPLE);
        fs::remove_file(original).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
