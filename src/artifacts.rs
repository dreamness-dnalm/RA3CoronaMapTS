use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::PathBuf,
};

pub type Files = BTreeMap<PathBuf, Vec<u8>>;
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Build,
    Clean,
    Check,
}
const INFO: &str = "build-info.json";
const MANIFEST: &str = "manifest.json";
const META: [&str; 4] = [INFO, MANIFEST, "source-map.json", "LICENSE.stdlib"];

fn error(e: impl std::fmt::Display) -> Value {
    json!({"code":"E001","message":e.to_string()})
}
fn stale(path: &Path, reason: &str) -> Value {
    json!({"code":"E347","checkBuild":true,"path":path,"message":format!("构建产物{reason}，请重新编译 {}",path.display())})
}

// Never follow a junction or symbolic link when inspecting or replacing outputs.
fn exists(path: &Path) -> Result<bool, Value> {
    for part in path.ancestors().collect::<Vec<_>>().into_iter().rev() {
        let m = match fs::symlink_metadata(part) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(error(e)),
        };
        #[cfg(windows)]
        let link = std::os::windows::fs::MetadataExt::file_attributes(&m) & 0x400 != 0;
        #[cfg(not(windows))]
        let link = m.is_symlink();
        if link {
            return Err(error(format!("拒绝通过链接操作产物 {}", part.display())));
        }
    }
    Ok(true)
}

pub fn apply(dir: &Path, mut files: Files, mode: Mode) -> Result<(), Value> {
    let dir = std::path::absolute(dir).map_err(error)?;
    if !exists(&dir)? && files.is_empty() {
        return Ok(());
    }
    let mut known: BTreeSet<PathBuf> = [
        "init.lua",
        "frame.lua",
        "main/init.lua",
        "main/frame.lua",
        "lib/auto_load/lua_lib_auto_load.lua",
    ]
    .into_iter()
    .map(PathBuf::from)
    .collect();
    known.extend(
        include_str!("../stdlib/order.txt")
            .lines()
            .filter_map(|s| s.split_whitespace().nth(1))
            .map(PathBuf::from),
    );
    let mut present = BTreeSet::new();
    for name in known.iter().cloned().chain(META.map(PathBuf::from)) {
        let path = dir.join(&name);
        if exists(&path)? {
            if !path.is_file() {
                return Err(error(format!("产物路径不是文件 {}", path.display())));
            }
            present.insert(name);
        }
    }
    if mode == Mode::Check {
        for (name, data) in &files {
            let path = dir.join(name);
            if fs::read(&path).map_err(|_| stale(&path, "缺失或无法读取"))? != *data {
                return Err(stale(&path, "已过期或被修改"));
            }
        }
        if let Some(name) = present.iter().find(|n| !files.contains_key(*n)) {
            return Err(stale(&dir.join(name), "存在残留脚本"));
        }
        return Ok(());
    }

    // Only compiler-owned names can be removed, even with a forged manifest.
    let mut remove = BTreeSet::new();
    if present.contains(Path::new(INFO)) && present.contains(Path::new(MANIFEST)) {
        let info: Value =
            serde_json::from_slice(&fs::read(dir.join(INFO)).map_err(error)?).map_err(error)?;
        let bytes = fs::read(dir.join(MANIFEST)).map_err(error)?;
        if info["format"] != 1 || info["manifestSha256"] != corona::digest(&bytes) {
            return Err(error("构建清单与记录不匹配，已取消清理"));
        }
        let steps: Vec<Value> = serde_json::from_slice(&bytes).map_err(error)?;
        for step in steps {
            let name = PathBuf::from(
                step["path"]
                    .as_str()
                    .ok_or_else(|| error("无效的脚本路径"))?,
            );
            if !known.contains(&name) {
                return Err(error(format!("不支持的清单路径 {}", name.display())));
            }
            remove.insert(name);
        }
        remove.extend(META.map(PathBuf::from));
        // Pre-clean builds may have overwritten the manifest after a full build.
        if present
            .iter()
            .any(|n| n.starts_with("lib") && !remove.contains(n) && !files.contains_key(n))
        {
            for (_, name, bytes) in library().map_err(error)? {
                let name = Path::new(name);
                let alt = Path::new("lib/auto_load/lua_lib_auto_load.lua");
                for n in [
                    Some(name),
                    (name == Path::new("lib/lua_lib_auto_load.lua")).then_some(alt),
                ]
                .into_iter()
                .flatten()
                {
                    if present.contains(n)
                        && !remove.contains(n)
                        && fs::read(dir.join(n)).map_err(error)? == bytes
                    {
                        remove.insert(n.to_owned());
                    }
                }
            }
        }
    } else if files.is_empty() && !present.is_empty() {
        return Err(error("缺少有效构建记录，已保留现有文件"));
    }
    remove.retain(|n| present.contains(n) && (mode == Mode::Clean || !files.contains_key(n)));
    if mode == Mode::Build {
        files.retain(|n, b| !present.contains(n) || fs::read(dir.join(n)).as_ref().ok() != Some(b));
    }
    if files.is_empty() && remove.is_empty() {
        return Ok(());
    }
    remove.extend(files.keys().filter(|n| present.contains(*n)).cloned());
    replace(&dir, files, remove)
}

fn replace(dir: &Path, files: Files, remove: BTreeSet<PathBuf>) -> Result<(), Value> {
    fs::create_dir_all(dir).map_err(error)?;
    let stage = dir.join(".ra3ts-install");
    fs::create_dir(&stage).map_err(|e| error(format!("{} {e}", stage.display())))?;
    let mut saved = Vec::new();
    let mut installed = Vec::new();
    let result = (|| -> io::Result<()> {
        for (i, (n, data)) in files.iter().enumerate() {
            fs::write(stage.join(format!("new-{i}")), data)?;
            fs::create_dir_all(dir.join(n).parent().unwrap())?;
        }
        for (i, n) in remove.iter().enumerate() {
            let old = stage.join(format!("old-{i}"));
            let path = dir.join(n);
            fs::rename(&path, &old)?;
            saved.push((old, path));
        }
        let mut ordered: Vec<_> = files.keys().enumerate().collect();
        ordered.sort_by_key(|(_, n)| n.as_path() == Path::new(INFO));
        for (i, n) in ordered {
            let path = dir.join(n);
            fs::rename(stage.join(format!("new-{i}")), &path)?;
            installed.push(path);
        }
        Ok(())
    })();
    if result.is_err() {
        let mut failed = false;
        for path in installed.iter().rev() {
            failed |= fs::remove_file(path).is_err();
        }
        for (old, path) in saved.iter().rev() {
            failed |= fs::rename(old, path).is_err();
        }
        if failed {
            return Err(error(format!("回滚未完成，备份保留在 {}", stage.display())));
        }
    }
    fs::remove_dir_all(&stage).map_err(error)?;
    result.map_err(error)?;
    for n in remove.iter().rev() {
        let mut parent = n.parent();
        while let Some(p) = parent.filter(|p| !p.as_os_str().is_empty()) {
            let _ = fs::remove_dir(dir.join(p));
            parent = p.parent();
        }
    }
    Ok(())
}
