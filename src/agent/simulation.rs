use super::*;
use std::path::Path;
use std::process::Command;
mod coverage;
mod world;
pub struct External {
    world: Option<Value>,
    resources: provider::Options,
    exe: Option<PathBuf>,
    scenario: Option<PathBuf>,
    frames: usize,
    pin: Option<String>,
}
pub enum Engine {
    Builtin(usize),
    External(External),
    Suite(External, Vec<PathBuf>),
}

fn error(msg: impl ToString) -> Value {
    json!({"code":"AG004","severity":"error","message":msg.to_string(),"suggestion":"检查可信 RA3VM、Lua 4 和场景路径，确认末行 summary.passed 与退出码"})
}
impl External {
    pub fn explicit(exe: PathBuf, scenario: PathBuf) -> Self {
        Self {
            world: None,
            exe: Some(exe),
            resources: Default::default(),
            scenario: Some(scenario),
            frames: 0,
            pin: None,
        }
    }
    pub fn bundled(scenario: Option<PathBuf>, frames: usize) -> Self {
        Self {
            world: None,
            exe: None,
            resources: Default::default(),
            scenario,
            frames,
            pin: None,
        }
    }
    pub fn with_exe(mut self, exe: Option<PathBuf>) -> Self {
        self.exe = exe;
        self
    }
    pub fn set_scenario(&mut self, path: PathBuf) {
        self.scenario = Some(path);
    }
    pub fn with_resources(mut self, options: provider::Options) -> Self {
        self.resources = options;
        self
    }
    pub fn with_config(mut self, cfg: &Value) -> Self {
        self.pin = cfg["toolVersions"]["ra3vm"].as_str().map(str::to_owned);
        self
    }
    fn resolve(&self) -> Result<(PathBuf, Option<PathBuf>), Value> {
        let compiler = fs::canonicalize(env::current_exe().map_err(error)?).map_err(error)?;
        let sibling =
            |name: &str| compiler.with_file_name(format!("{name}{}", env::consts::EXE_SUFFIX));
        let path = self.exe.clone().unwrap_or_else(|| sibling("ra3vm"));
        let exe = fs::canonicalize(&path).map_err(|e| error(format!("{}: {e}", path.display())))?;
        if exe == compiler || (self.exe.is_none() && exe.parent() != compiler.parent()) {
            return Err(error("RA3VM 路径冲突或越出发行目录"));
        }
        let manifest = compiler.with_file_name("tools.lock.json");
        if self.exe.is_none() && manifest.try_exists().map_err(error)? {
            let lock: Value =
                serde_json::from_slice(&fs::read(manifest).map_err(error)?).map_err(error)?;
            check_lock_versions(&lock, self.pin.as_deref())?;
            let lua = sibling("lua4");
            let mut tools = vec![("ra3ts.exe", &compiler), ("ra3vm.exe", &exe)];
            let external_lua = match lock["lua"].as_str() {
                Some("external") => {
                    tools.push(("lua4.exe", &lua));
                    true
                }
                Some("embedded") => false,
                _ => return Err(error("未知 Lua 运行方式")),
            };
            for (name, file) in tools {
                check_locked_file(&lock, name, file, compiler.parent())?;
            }
            let viewer = sibling("ra3viewer");
            if viewer.try_exists().map_err(error)? {
                check_locked_file(&lock, "ra3viewer.exe", &viewer, compiler.parent())?;
            }
            return Ok((exe, external_lua.then_some(lua)));
        }
        if let Some(pin) = &self.pin {
            let out = Command::new(&exe)
                .arg("--version")
                .output()
                .map_err(error)?;
            let v = String::from_utf8_lossy(&out.stdout);
            if !out.status.success() || v.trim().strip_prefix("ra3vm ").unwrap_or(v.trim()) != pin {
                return Err(error(format!("无法确认项目锁定的 ra3vm {pin}")));
            }
        }
        Ok((exe, None))
    }
    pub fn with_map(mut self, path: Option<PathBuf>) -> Result<Self, Value> {
        if let Some(path) = path {
            let bytes = fs::read(&path).map_err(|e| error(format!("{}: {e}", path.display())))?;
            let mut map: Value =
                serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes))
                    .map_err(error)?;
            if map["schemaVersion"] != 1 {
                return Err(error("--map-ir 要求 MapIR v1"));
            }
            map["scripts"] = json!([]);
            self.world = Some(map);
        }
        Ok(self)
    }
    pub fn run(
        &self,
        files: artifacts::Files,
        rows: &mut Vec<Value>,
        refs: &[Value],
    ) -> Result<Value, Value> {
        let scenario = self
            .scenario
            .as_ref()
            .map(fs::canonicalize)
            .transpose()
            .map_err(error)?;
        let mut spec: Value = match &scenario {
            Some(p) => serde_json::from_slice(&fs::read(p).map_err(error)?).map_err(error)?,
            None => json!({"frames":self.frames}),
        };
        let dependencies = world::prepare(&mut spec, self.world.as_ref(), refs)?;
        let mapped = spec.get("mapWorld").is_some();
        let (exe, lua) = self.resolve()?;
        let coverage = match coverage::query(&exe, &files, self.resources.active()) {
            Ok(v) => v,
            Err(reason) if self.exe.is_some() && !self.resources.active() => {
                coverage::unavailable(reason, &files)
            }
            Err(reason) => return Err(error(reason)),
        };
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(error)?
            .as_nanos();
        let dir = env::temp_dir().join(format!("ra3ts-simulation-{}-{stamp}", std::process::id()));
        fs::create_dir(&dir).map_err(error)?;
        let output = (|| {
            artifacts::apply(&dir, files, artifacts::Mode::Build)?;
            let generated = dir.join("scenario.json");
            if scenario.is_none() || mapped {
                fs::write(&generated, spec.to_string()).map_err(error)?;
            }
            let mut cmd = Command::new(&exe);
            if let Some(lua) = lua {
                cmd.env("RA3VM_LUA4", lua);
            } else if self.exe.is_none() {
                // Never let a legacy bundled VM search the map directory or PATH.
                let sibling = exe.with_file_name(format!("lua4{}", env::consts::EXE_SUFFIX));
                if sibling.try_exists().map_err(error)?
                    && fs::canonicalize(&sibling).map_err(error)?.parent() != exe.parent()
                {
                    return Err(error("Lua 解释器越出发行目录"));
                }
                cmd.env("RA3VM_LUA4", sibling);
            }
            cmd.arg("simulate")
                .arg(dir.join("manifest.json"))
                .arg(if mapped {
                    &generated
                } else {
                    scenario.as_ref().unwrap_or(&generated)
                });
            self.resources.forward(&mut cmd);
            cmd.output().map_err(error)
        })();
        fs::remove_dir_all(&dir)
            .map_err(|e| error(format!("临时目录清理失败 {} {e}", dir.display())))?;
        let output = output?;
        let mut report = decode(output.status.code(), &output.stdout, rows)?;
        report["scenario"] = scenario.map_or_else(|| spec.clone(), |p| json!(p));
        report["coverage"] = coverage;
        report["executable"] = json!(exe);
        let count = spec["assertions"].as_array().map_or(0, Vec::len);
        let events = report["events"].as_array().unwrap();
        let verified = assertions_verified(&spec, events);
        report["mapDependencies"] = dependencies;
        world::evaluate(&spec, &mut report, verified, rows);
        if report["status"] == "passed"
            && (report["coverage"]["status"] == "unverified"
                || report["coverage"]["dynamic"]
                    .as_array()
                    .is_some_and(|a| !a.is_empty())
                || (count > 0 && !verified))
        {
            report["status"] = json!("unsupported");
            report["verification"] = json!("unverified");
            rows.push(error("存在动态、未知调用或缺少断言执行证据"));
        }
        report["assertions"] = json!({"requested":count,"status":if count==0 {"none"} else if report["status"]=="passed" && verified {"passed"} else {"unverified"}});
        if !output.stderr.is_empty() {
            report["stderr"] = json!(String::from_utf8_lossy(&output.stderr));
        }
        Ok(report)
    }
}
fn check_lock_versions(lock: &Value, pin: Option<&str>) -> Result<(), Value> {
    let ts = lock["versions"]["ra3ts"].as_str();
    let vm = lock["versions"]["ra3vm"].as_str();
    let viewer = lock["versions"]["ra3viewer"].as_str();
    if lock["schemaVersion"] != 1
        || ts != Some(env!("CARGO_PKG_VERSION"))
        || vm.is_none()
        || viewer.is_none()
        || ts != vm
        || ts != viewer
        || pin.is_some_and(|p| vm != Some(p))
    {
        return Err(error("工具清单与项目锁定版本或编译器不匹配"));
    }
    Ok(())
}
fn check_locked_file(
    lock: &Value,
    name: &str,
    file: &Path,
    dir: Option<&Path>,
) -> Result<(), Value> {
    if fs::canonicalize(file).map_err(error)?.parent() != dir
        || lock["sha256"][name] != corona::digest(&fs::read(file).map_err(error)?)
    {
        return Err(error(format!("发行文件校验失败 {name}")));
    }
    Ok(())
}
fn assertions_verified(spec: &Value, events: &[Value]) -> bool {
    let Some(checks) = spec["assertions"].as_array() else {
        return false;
    };
    if !events
        .last()
        .is_some_and(|e| e["assertions"] == checks.len() && e["frame"] == spec["frames"])
    {
        return false;
    }
    // Preserve duplicates and allow the VM to reorder assertions by frame.
    let mut expected = checks
        .iter()
        .map(|a| json!([a["frame"], a["path"], a["equals"], a["requirementId"]]).to_string())
        .collect::<Vec<_>>();
    let mut actual = events
        .iter()
        .filter(|e| e["kind"] == "assert" && e.get("data").is_some())
        .map(|e| json!([e["frame"], e["name"], e["data"], e["requirementId"]]).to_string())
        .collect::<Vec<_>>();
    expected.sort_unstable();
    actual.sort_unstable();
    expected == actual
}
fn decode(code: Option<i32>, stdout: &[u8], rows: &mut Vec<Value>) -> Result<Value, Value> {
    let mut events = Vec::new();
    for line in std::str::from_utf8(stdout).map_err(error)?.lines() {
        let payload = line
            .strip_prefix("[RA3TS]")
            .ok_or_else(|| error("RA3VM 输出缺少 [RA3TS] 前缀"))?;
        let event: Value = serde_json::from_str(payload).map_err(error)?;
        if !event["kind"].is_string() {
            return Err(error("RA3VM 日志缺少 kind"));
        }
        if event["kind"] == "diagnostic" {
            rows.push(enrich(event.clone()))
        }
        events.push(event);
    }
    let passed = events
        .last()
        .is_some_and(|e| e["kind"] == "summary" && e["passed"] == true);
    let (status, reason) = match code {
        Some(0)
            if events.iter().any(|e| {
                e["code"] == "VM_UNSUPPORTED"
                    || e["kind"] == "unsupported"
                    || e["unsupported"] == true
                    || e["status"] == "unsupported"
                    || e["status"] == "dynamic"
                    || e["kind"] == "assert" && e["skipped"] == true
            }) =>
        {
            ("unsupported", "存在未模拟调用")
        }
        Some(0)
            if passed
                && !events
                    .iter()
                    .any(|e| e["severity"] == "error" || e["passed"] == false) =>
        {
            ("passed", "")
        }
        Some(1) => ("failed", "断言或 Lua 执行失败"),
        Some(2) => ("failed", "输入或运行环境错误"),
        Some(3) => ("unsupported", "存在未模拟调用，不能视为通过"),
        _ => ("failed", "退出状态异常或末行没有成功摘要"),
    };
    if status != "passed" {
        rows.push(error(format!("RA3VM {reason}")))
    }
    Ok(
        json!({"engine":"ra3vm","status":status,"exitCode":code,"events":events,"trust":"仅使用可信输入，外部进程没有沙箱"}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lock_requires_aligned_viewer_version() {
        let version = env!("CARGO_PKG_VERSION");
        let ok = json!({"schemaVersion":1,"versions":{"ra3ts":version,"ra3vm":version,"ra3viewer":version}});
        assert!(check_lock_versions(&ok, None).is_ok());
        assert!(check_lock_versions(&ok, Some(version)).is_ok());
        let missing = json!({"schemaVersion":1,"versions":{"ra3ts":version,"ra3vm":version}});
        assert!(check_lock_versions(&missing, None).is_err());
        let mismatch = json!({"schemaVersion":1,"versions":{"ra3ts":version,"ra3vm":version,"ra3viewer":"0.1.0"}});
        assert!(check_lock_versions(&mismatch, None).is_err());
        assert!(check_lock_versions(&ok, Some("0.0.0")).is_err());
    }
    #[test]
    fn reject_missing_or_misidentified_assertions() {
        let spec = json!({"frames":2,"assertions":[{"frame":1,"path":"/x","equals":5}]});
        let mut events = vec![
            json!({"kind":"assert","frame":1,"name":"/x","data":5}),
            json!({"kind":"summary","passed":true,"frame":2,"assertions":1}),
        ];
        assert!(assertions_verified(&spec, &events));
        events[0]["name"] = json!("/y");
        assert!(!assertions_verified(&spec, &events));
        assert!(!assertions_verified(&spec, &events[1..]));
        let log = br#"[RA3TS] {"kind":"assert","status":"dynamic"}
[RA3TS] {"kind":"summary","passed":true}"#;
        assert_eq!(
            decode(Some(0), log, &mut vec![]).unwrap()["status"],
            "unsupported"
        );
    }
    #[test]
    fn exit_and_summary_must_agree() {
        let log = br#"[RA3TS] {"kind":"summary","passed":true}"#;
        for (code, status) in [
            (0, "passed"),
            (1, "failed"),
            (2, "failed"),
            (3, "unsupported"),
        ] {
            let mut rows = vec![];
            assert_eq!(
                decode(Some(code), log, &mut rows).unwrap()["status"],
                status
            );
            assert_eq!(rows.is_empty(), code == 0);
        }
        assert_eq!(
            decode(Some(0), b"", &mut vec![]).unwrap()["status"],
            "failed"
        );
        assert!(decode(Some(0), b"garbage", &mut vec![]).is_err());
    }
}
