//! Appearance browser state lives only while settings are open. Network jobs
//! return bytes, never UI objects or preferences, and closing cancels delivery.
pub mod owned;
use crate::{
    catalog,
    gfx::{Gfx, Texture},
    model,
    pack::{self, Manifest, Pack},
    theme::{Choice, THEMES},
};
pub use owned::{Position, Source};
use std::{
    path::Path,
    sync::mpsc::{self, Receiver, TryRecvError},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Mine,
    Online,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Show(Page),
    Browse(usize),
    NextSource,
    Remove,
    Rollback,
    Download,
}

pub struct Selection {
    pub key: String,
    pub info: Manifest,
    pub loot: Vec<u8>,
    pub preview: Vec<u8>,
}

enum Reply {
    Index(Vec<catalog::Entry>),
    Preview(Vec<u8>),
    Zip(Vec<u8>),
    Local(Vec<u8>),
}

pub struct Library {
    pub page: Page,
    pub selected: Option<Selection>,
    pub notice: String,
    pub confirm: bool,
    pub groups: Vec<owned::Group>,
    pub pos: Position,
    pub revision: u64,
    pub remote: Vec<catalog::Entry>,
    pub cursor: usize,
    pub installed_version: Option<u32>,
    pub previous: bool,
    preview: Option<Vec<u8>>,
    texture: Option<Texture>,
    pending: Option<Receiver<Result<Reply, String>>>,
}

impl Library {
    pub fn new(active: &str) -> Self {
        let mut lib = Self {
            page: Page::Mine,
            selected: None,
            notice: String::new(),
            confirm: false,
            groups: owned::groups(pack::list(&model::appearances())),
            pos: Position::default(),
            revision: 0,
            remote: vec![],
            cursor: 0,
            installed_version: None,
            previous: false,
            preview: None,
            texture: None,
            pending: None,
        };
        lib.select(owned::locate(&lib.groups, active).unwrap_or_default());
        lib
    }

    pub fn current(&self) -> &Source {
        &self.groups[self.pos.family].roles[self.pos.role][self.pos.copy]
    }

    pub fn builtin(&self) -> Option<Choice> {
        match self.current() {
            Source::Builtin(choice) => Some(*choice),
            Source::Package(_) => None,
        }
    }

    pub fn theme_label(&self, family: usize) -> String {
        if let Some(theme) = THEMES.get(family) {
            return theme.name.into();
        }
        if let Some(s) = self.selected.as_ref().filter(|_| family == self.pos.family) {
            return s.info.theme.name.clone();
        }
        let group = &self.groups[family];
        pack::theme_name(&model::appearances(), group.roles[0][0].key())
            .unwrap_or_else(|_| group.id.clone())
    }

    pub fn select_family(&mut self, family: usize, active: &str) {
        if family >= self.groups.len() || family == self.pos.family {
            return;
        }
        let pos = owned::locate(&self.groups, active)
            .filter(|p| p.family == family)
            .unwrap_or(Position {
                family,
                ..Default::default()
            });
        self.select(pos)
    }

    pub fn select_role(&mut self, role: usize, active: &str) {
        let family = self.pos.family;
        if role >= self.groups[family].roles.len() || role == self.pos.role {
            return;
        }
        let pos = owned::locate(&self.groups, active)
            .filter(|p| p.family == family && p.role == role)
            .unwrap_or(Position {
                family,
                role,
                copy: 0,
            });
        self.select(pos)
    }

    fn select(&mut self, pos: Position) {
        self.pos = pos;
        self.notice.clear();
        self.previous = false;
        self.confirm = false;
        self.selected = None;
        if let Source::Package(key) = self.current() {
            let key = key.clone();
            let root = model::appearances();
            self.previous = pack::can_rollback(&root, &key);
            match pack::card(&root, &key) {
                Ok((info, preview, loot)) => {
                    self.selected = Some(Selection {
                        key,
                        info,
                        loot,
                        preview,
                    })
                }
                Err(error) => self.notice = error,
            }
        }
    }

    fn reload_groups(&mut self) {
        self.page = Page::Mine;
        self.preview = None;
        self.texture = None;
        self.remote.clear();
        self.revision += 1;
        self.groups = owned::groups(pack::list(&model::appearances()));
    }

    fn refresh(&mut self, key: &str) {
        self.reload_groups();
        self.select(owned::locate(&self.groups, key).unwrap_or_default());
    }

    fn choose(&mut self, key: String, p: Pack) {
        self.reload_groups();
        let Some(pos) = owned::locate(&self.groups, &key) else {
            self.select(Position::default());
            self.notice = "外观已失效，请重新导入".into();
            return;
        };
        self.pos = pos;
        self.previous = pack::can_rollback(&model::appearances(), &key);
        self.confirm = false;
        self.selected = Some(Selection {
            key,
            info: p.manifest,
            loot: p.loot,
            preview: p.preview,
        });
    }

    pub fn thumb(&mut self, g: &Gfx) -> Option<&Texture> {
        let bytes = self.preview.as_ref()?;
        Some(self.texture.get_or_insert_with(|| g.texture(bytes, false)))
    }

    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }

    fn request(&mut self, msg: &str, job: impl FnOnce() -> Result<Reply, String> + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.notice = msg.to_owned();
        std::thread::spawn(move || {
            let _ = tx.send(job());
        });
    }

    pub fn poll(&mut self) -> bool {
        let Some(rx) = &self.pending else {
            return false;
        };
        let result = match rx.try_recv() {
            Ok(value) => value,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("下载中断，请重试".into()),
        };
        self.pending = None;
        self.notice.clear();
        match result {
            Ok(Reply::Index(mut entries)) => {
                entries.sort_by(|a, b| (&a.theme.id, &a.role.id).cmp(&(&b.theme.id, &b.role.id)));
                self.remote = entries;
                self.browse(0);
            }
            Ok(Reply::Preview(bytes)) => self.preview = Some(bytes),
            Ok(Reply::Zip(bytes)) => self.import("github", Ok(bytes)),
            Ok(Reply::Local(bytes)) => self.import("local", Ok(bytes)),
            Err(e) => self.notice = e,
        }
        true
    }

    pub fn import_file(&mut self, path: &Path) {
        self.import("local", pack::read_zip(path));
    }

    fn import(&mut self, source: &str, bytes: Result<Vec<u8>, String>) {
        self.pending = None;
        let result = bytes.and_then(|data| pack::install(&model::appearances(), source, &data));
        match result {
            Ok((key, p)) => {
                self.choose(key, p);
                self.notice = "外观已安装，点保存即可使用".into();
            }
            Err(e) => self.notice = e,
        }
    }

    pub fn themes(&self) -> Vec<std::ops::Range<usize>> {
        let mut groups = Vec::new();
        let mut start = 0;
        for i in 1..=self.remote.len() {
            if i == self.remote.len() || self.remote[i].theme.id != self.remote[start].theme.id {
                groups.push(start..i);
                start = i;
            }
        }
        groups
    }

    pub fn roles(&self) -> std::ops::Range<usize> {
        self.themes()
            .into_iter()
            .find(|g| g.contains(&self.cursor))
            .unwrap_or(0..0)
    }

    fn browse(&mut self, index: usize) {
        self.cursor = index;
        self.installed_version = None;
        self.confirm = false;
        self.texture = None;
        self.preview = None;
        self.notice.clear();
        let root = model::appearances();
        if let Some(entry) = self.remote.get(index).cloned() {
            self.installed_version = pack::installed_version(&root, &entry.key()).ok();
            self.request("正在加载预览", move || {
                catalog::preview(&entry).map(Reply::Preview)
            });
        }
    }

    pub fn act(&mut self, action: Action, active: &str) {
        if self.busy() && !matches!(action, Action::Show(_)) {
            return;
        }
        if self.busy() && action == Action::Show(self.page) {
            return;
        }
        let confirmed = std::mem::take(&mut self.confirm);
        self.notice.clear();
        match action {
            Action::Show(page) => {
                self.pending = None;
                self.page = page;
                match page {
                    Page::Mine => {
                        self.preview = None;
                        self.texture = None;
                        self.remote.clear();
                    }
                    Page::Online => {
                        self.remote.clear();
                        self.cursor = 0;
                        self.preview = None;
                        self.texture = None;
                        self.request("正在获取外观目录", || {
                            catalog::fetch().map(Reply::Index)
                        });
                    }
                }
            }
            Action::Browse(i) if self.page == Page::Online && i < self.remote.len() => {
                self.browse(i);
            }
            Action::Download if self.page == Page::Online => {
                if let Some(entry) = self
                    .remote
                    .get(self.cursor)
                    .cloned()
                    .filter(|e| e.compatible())
                {
                    if self.installed_version.is_some_and(|v| v >= entry.version) {
                        let key = entry.key();
                        self.refresh(&key);
                    } else {
                        self.request("正在下载并校验", move || {
                            catalog::download(&entry).map(Reply::Zip)
                        });
                    }
                }
            }
            Action::NextSource if self.page == Page::Mine => {
                let n = self.groups[self.pos.family].roles[self.pos.role].len();
                self.select(Position {
                    copy: (self.pos.copy + 1) % n,
                    ..self.pos
                });
            }
            Action::Remove | Action::Rollback if self.page == Page::Mine => {
                let Source::Package(key) = self.current() else {
                    return;
                };
                let key = key.clone();
                let root = model::appearances();
                if action == Action::Remove {
                    if key == active {
                        self.notice = "请先保存其他角色，再移除当前外观".into();
                    } else if !confirmed {
                        self.confirm = true;
                        self.notice = "再次点击移除本机副本和旧版，保留原 ZIP".into();
                    } else if let Err(e) = pack::remove(&root, &key) {
                        self.notice = e;
                    } else {
                        let copies = &self.groups[self.pos.family].roles[self.pos.role];
                        let fallback = copies
                            .iter()
                            .find(|s| s.key() != key)
                            .map_or(active, Source::key)
                            .to_owned();
                        self.refresh(&fallback);
                        if self.notice.is_empty() {
                            self.notice = "已移除外观".into();
                        }
                    }
                } else {
                    match pack::rollback(&root, &key) {
                        Ok(p) => {
                            self.choose(key, p);
                            self.notice = "已回退，点保存即可使用".into();
                        }
                        Err(e) => self.notice = e,
                    }
                }
            }
            _ => {}
        }
    }
}

// SDL can call back from another thread. The dialog owns the sender until
// then, even if the original settings panel was closed in the meantime.
struct FileDialog {
    sender: mpsc::Sender<Result<Reply, String>>,
    filter: sdl3_sys::everything::SDL_DialogFileFilter,
}
unsafe extern "C" fn file_callback(
    data: *mut std::ffi::c_void,
    files: *const *const std::ffi::c_char,
    _: i32,
) {
    let dialog = Box::from_raw(data.cast::<FileDialog>());
    let result = if files.is_null() {
        Err("无法打开文件选择器，可拖入 ZIP".into())
    } else if (*files).is_null() {
        Err(String::new())
    } else {
        let name = std::ffi::CStr::from_ptr(*files).to_string_lossy();
        pack::read_zip(Path::new(name.as_ref())).map(Reply::Local)
    };
    let _ = dialog.sender.send(result);
}
impl Library {
    pub fn pick_file(&mut self, window: *mut sdl3_sys::everything::SDL_Window) {
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.notice = "请选择角色外观 ZIP 文件".into();
        let dialog = Box::into_raw(Box::new(FileDialog {
            sender: tx,
            filter: sdl3_sys::everything::SDL_DialogFileFilter {
                name: c"ZIP".as_ptr(),
                pattern: c"zip".as_ptr(),
            },
        }));
        unsafe {
            sdl3_sys::everything::SDL_ShowOpenFileDialog(
                Some(file_callback),
                dialog.cast(),
                window,
                &raw const (*dialog).filter,
                1,
                std::ptr::null(),
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switching_sources_keeps_selection_when_visiting_the_store() {
        let key = "local:demo.forest:rabbit";
        let mut lib = Library::new("forest");
        lib.groups = owned::groups(vec![key.to_owned()]);
        lib.pos.copy = 1;
        lib.page = Page::Online;
        lib.act(Action::Show(Page::Mine), "forest");
        assert_eq!(lib.current().key(), key);
        lib.act(Action::NextSource, "forest");
        assert_eq!(lib.current().key(), "forest");
        assert!(lib.selected.is_none());
        lib.act(Action::Remove, "cat");
        assert!(!lib.confirm);
        assert!(lib.notice.is_empty());
    }

    #[test]
    fn a_source_change_cancels_removal() {
        let mut lib = Library::new("cat");
        let key = "local:legacy.pond:cat";
        lib.groups = owned::groups(vec![key.to_owned()]);
        lib.pos.copy = 1;
        lib.act(Action::Remove, key);
        assert!(!lib.confirm);
        lib.act(Action::Remove, "forest");
        assert!(lib.confirm);
        lib.act(Action::NextSource, "forest");
        assert!(!lib.confirm);
        assert_eq!(lib.current().key(), "cat");
    }
}
