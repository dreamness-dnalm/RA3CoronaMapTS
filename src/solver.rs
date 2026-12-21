//! Keep Z3 out of the deployed map. Only generated SMT-LIB is sent to the child.
use super::*;
use std::{
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

fn executable() -> PathBuf {
    if let Some(path) = std::env::var_os("RA3TS_Z3") {
        return path.into();
    }
    if let Ok(exe) = std::env::current_exe() {
        let sibling = exe.with_file_name(if cfg!(windows) { "z3.exe" } else { "z3" });
        if sibling.is_file() {
            return sibling;
        }
    }
    if cfg!(windows)
        && let Some(root) = std::env::var_os("APPDATA")
    {
        let candidate = PathBuf::from(root).join("Python/bin/z3.exe");
        if candidate.is_file() {
            return candidate;
        }
    }
    "z3".into()
}

fn run(input: &str) -> Result<String, String> {
    let mut child = Command::new(executable())
        .args(["-in", "-smt2", "-T:10"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("无法启动 Z3，请安装 z3-solver 或设置 RA3TS_Z3。{e}"))?;
    let write = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    write.map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() || text.contains("(error") {
        return Err(format!(
            "Z3 执行失败 {text} {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(text.trim().into())
}

#[derive(Default)]
pub(super) struct Solver {
    pub symbols: Vec<(String, String)>,
    pub count: usize,
}
impl Solver {
    pub fn fresh(&mut self, name: &str, sort: &str) -> String {
        let id = format!("v{}", self.symbols.len());
        self.symbols.push((name.to_string(), sort.into()));
        id
    }
    pub fn query(
        &mut self,
        p: &Parser,
        at: usize,
        path: &[String],
        goal: &str,
        code: &str,
        reason: &str,
    ) -> R<()> {
        self.count += 1;
        if self.count > 512 {
            return Err(p.at(at, "E310", "验证条件超过 512 条，请拆分函数"));
        }
        let mut input = String::from("(set-option :timeout 5000)\n");
        for (i, (_, sort)) in self.symbols.iter().enumerate() {
            input.push_str(&format!("(declare-const v{i} {sort})\n"));
        }
        for cond in path {
            input.push_str(&format!("(assert {cond})\n"));
        }
        input.push_str(&format!("(assert (not {goal}))\n(check-sat)\n"));
        if input.len() > 1_000_000 {
            return Err(p.at(at, "E310", "验证条件过大，请拆分表达式"));
        }
        let unknown = |msg: &str| p.at(at, "E310", &format!("未能证明 {reason}。{msg}"));
        let answer = run(&input).map_err(|msg| unknown(&msg))?;
        let feasible = code == "E311";
        match answer.as_str() {
            "unsat" if !feasible => Ok(()),
            "sat" if feasible => Ok(()),
            "unsat" => Err(p.at(at, code, reason)),
            "sat" => {
                let mut err = p.at(at, code, reason);
                let mut variables = serde_json::Map::new();
                for (i, (key, _)) in self.symbols.iter().enumerate() {
                    variables.insert(format!("v{i}"), json!(key));
                }
                if !variables.is_empty() {
                    input.push_str(&format!(
                        "(get-value ({}))\n",
                        variables.keys().cloned().collect::<Vec<_>>().join(" ")
                    ));
                    let model = run(&input).map_err(|msg| unknown(&msg))?;
                    err["counterexample"] = json!({"variables":variables,"values":model.strip_prefix("sat").unwrap_or(&model).trim()});
                }
                Err(err)
            }
            _ => Err(unknown(&answer)),
        }
    }
}
