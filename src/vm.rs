use std::ffi::{c_char, c_int, c_void};
type State = *mut c_void;
unsafe extern "C" {
    fn lua_open(size: c_int) -> State;
    fn lua_toboolean(l: State, i: c_int) -> c_int;
    fn lua_type(l: State, i: c_int) -> c_int;
    fn lua_settop(l: State, i: c_int);
    fn lua_close(l: State);
    fn lua_mathlibopen(l: State);
    fn lua_strlibopen(l: State);
    fn lua_baselibopen(l: State);
    fn ra3ts_execute(l: State, s: *const c_char, n: usize, name: *const c_char) -> c_int;
    fn corona_parse(l: State, s: *const c_char, n: usize) -> c_int;
}
pub(crate) struct Vm(State);
impl Vm {
    pub fn new() -> Self {
        // Each VM owns its state exclusively. Rust never supplies callbacks to Lua.
        unsafe {
            let l = lua_open(0);
            assert!(!l.is_null());
            lua_baselibopen(l);
            lua_mathlibopen(l);
            lua_strlibopen(l);
            Self(l)
        }
    }
    pub fn parse(&self, s: &str) -> bool {
        !s.is_empty() && unsafe { corona_parse(self.0, s.as_ptr().cast(), s.len()) == 0 }
    }
    pub fn truth(&self, s: &str) -> bool {
        if !self.run(s) {
            return false;
        }
        unsafe {
            const LUA_TBOOLEAN: c_int = 6;
            let ok = lua_type(self.0, -1) == LUA_TBOOLEAN && lua_toboolean(self.0, -1) != 0;
            lua_settop(self.0, 0);
            ok
        }
    }
    pub fn run(&self, s: &str) -> bool {
        s.is_empty()
            || unsafe {
                ra3ts_execute(self.0, s.as_ptr().cast(), s.len(), c"@map.lua".as_ptr()) == 0
            }
    }
}
impl Drop for Vm {
    fn drop(&mut self) {
        unsafe { lua_close(self.0) }
    }
}
