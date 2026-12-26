use super::*;

// Separate parser emissions until enum pruning has removed unused tables.
pub(super) const TOP_LEVEL: char = '\x03';
const FRAME_GUARD: &str = r#"if ra3ts_init_state ~= 2 then
if not ra3ts_init_reported then
ra3ts_init_reported = 1
print('[RA3TS] {"kind":"init","name":"RA3TS_INIT_INCOMPLETE","state":' .. (ra3ts_init_state or 0) .. ',"lua":"init.lua","luaLine":' .. (ra3ts_init_site or 0) .. '}')
end
return
end
"#;

impl Program {
    pub(super) fn layout_init(&mut self, functions: String) {
        let statements = std::mem::replace(&mut self.init, functions);
        for chunk in statements.split(TOP_LEVEL).filter(|s| !s.is_empty()) {
            if !self.frame.is_empty() {
                self.init.push(TOP_LEVEL);
            }
            self.init.push_str(chunk);
        }
    }
}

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
    pub(super) fn extract_locations(&mut self, user_init: bool) -> R<()> {
        if user_init && !self.out.frame.is_empty() {
            self.out
                .init
                .insert_str(0, "ra3ts_init_state = 1\nra3ts_init_site = 0\n");
            self.out.init.push_str("ra3ts_init_state = 2\n");
            self.out.frame.insert_str(0, FRAME_GUARD);
        }
        for lua in ["init.lua", "frame.lua"] {
            let code = std::mem::take(if lua == "init.lua" {
                &mut self.out.init
            } else {
                &mut self.out.frame
            });
            let mut clean = String::with_capacity(code.len());
            let mut index = 0;
            for line in code.split_inclusive('\n') {
                if line.starts_with(TOP_LEVEL) {
                    clean.push_str(&format!("ra3ts_init_site = {}\n", index + 2));
                    index += 1;
                }
                index += 1;
                let line = line.trim_start_matches(TOP_LEVEL);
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
                        row["luaLine"] = json!(index);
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
