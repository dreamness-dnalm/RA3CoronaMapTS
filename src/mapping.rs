use super::*;

// Lua string literals escape control bytes. Nested statements keep their own
// origin. Remove all markers after enum pruning and helper insertion.
pub(super) fn mark(token: usize, code: &str) -> String {
    let mut out = String::new();
    for line in code.split_inclusive('\n') {
        if !line.starts_with('\x01') {
            out.push_str(&format!("\x01{token}\x02"));
        }
        out.push_str(line);
    }
    out
}

impl Parser<'_> {
    pub(super) fn extract_locations(&mut self) -> R<()> {
        for lua in ["init.lua", "frame.lua"] {
            let code = std::mem::take(if lua == "init.lua" {
                &mut self.out.init
            } else {
                &mut self.out.frame
            });
            let mut clean = String::with_capacity(code.len());
            for (index, line) in code.split_inclusive('\n').enumerate() {
                let mut parts = line.split('\x01');
                clean.push_str(parts.next().unwrap());
                for (n, part) in parts.enumerate() {
                    let (key, rest) = part
                        .split_once('\x02')
                        .ok_or_else(|| self.err("E401", "invalid source marker"))?;
                    let token = key
                        .parse::<usize>()
                        .ok()
                        .filter(|i| *i < self.t.len())
                        .ok_or_else(|| self.err("E401", "invalid source token"))?;
                    if n == 0 {
                        let mut row = self.at(token, "", "");
                        row["lua"] = json!(lua);
                        row["luaLine"] = json!(index + 1);
                        self.out.locations.push(row);
                    }
                    clean.push_str(rest);
                }
            }
            if lua == "init.lua" {
                self.out.init = clean;
            } else {
                self.out.frame = clean;
            }
        }
        Ok(())
    }
}
