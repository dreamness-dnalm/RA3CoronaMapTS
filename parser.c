/* Use Lua's protected parser without executing the resulting chunk. */
#include "ldo.c"
int ra3ts_execute(lua_State *L, const char *s, size_t n, const char *name) {
    int result;
    L->ra3ts_budget = 2000000;
    result = lua_dobuffer(L, s, n, name);
    return L->ra3ts_budget == 0 ? -1 : result;
}
int corona_parse(lua_State *L, const char *s, size_t n) {
    return parse_buffer(L, s, n, "@map.lua");
}
