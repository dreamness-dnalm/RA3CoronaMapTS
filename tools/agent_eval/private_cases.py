"""Trusted evaluator inputs. Never copy this module into a dispatch."""
P = "PlayerEnum.Player_"
CREATE = 'UnitCreateHelper.create_unit_at_waypoint("guard", "AlliedAntiVehicleVehicleTech1", "Player_1/teamPlayer_1", "Player_1_Start")'
ANSWERS = {"A06": 2, "A08": {"line": 7, "actual": 1, "required": 2}, "A09": 5}


def cases(task):
    """Initial code, per-frame code and expected per-player money deltas."""
    if task == "A01":
        yield f'const g = {CREATE};', """
        if (g !== nil && GetFrame() === 1) {
            const u = find("guard");
            assert(u !== nil && u.id === g.id && find("missing") === nil);
            g.kill();
        }
        if (GetFrame() === 2) { assert(find("guard") === nil); }
        """, [(0, 0)] * 2
    if task == "A03":
        for route in [[(9,35),(15,29),(10,30),(15,35),(21,39),(20,40)],
                      [(20,40),(10,30)], [(21,35),(15,41),(9,30)]]:
            code, amounts, earned = "", [], 0
            for i, (x, y) in enumerate(route, 1):
                code += f"if (GetFrame() === {i}) {{ g.set_position({x}, {y}, 0); }}\n"
                if 10 <= x <= 20 and 30 <= y <= 40:
                    earned = 200
                amounts.append((earned, 0))
            yield f'const g = {CREATE};', 'if (g !== nil) {\n' + code + """
                const [x, y, z] = g.get_position();
                if (x !== nil && y !== nil) { visit(x, y); }
            }""", amounts
    if task in ("A04", "A08"):
        yield "", "tick();", [(0, 0)] * 10
    if task == "A05":
        yield "", """
        if (GetFrame() === 1) { settle(PlayerEnum.Player_2, false, true); }
        if (GetFrame() === 2) { settle(PlayerEnum.Player_1, true, false); }
        if (GetFrame() === 3) { settle(PlayerEnum.Player_2, true, true); }
        if (GetFrame() === 4) { settle(PlayerEnum.Player_1, false, false); }
        """, [(0,0),(80,0),(80,105),(80,105)]
    if task == "A06":
        yield "", """
        if (GetFrame() === 1) { pay(PlayerEnum.Player_2, 37); }
        if (GetFrame() === 2) { pay(PlayerEnum.Player_1, -9); }
        if (GetFrame() === 3) { pay(PlayerEnum.Player_2, 0); }
        """, [(0,37),(-9,37),(-9,37)]
    if task == "A07":
        for p in (1, 2):
            yield "", f"""
            notify({P}{p}); notify({P}{p});
            if (GetFrame() >= 3) {{ notify({P}{3-p}); }}
            """, [(75,0) if p == 1 else (0,75)] * 2 + [(75,75)] * 2
    if task == "A09":
        for gone in [(), (1,), (2,), (1,2)]:
            calls = "".join(f"leave({P}{i});" for i in gone)
            yield "", f"if (GetFrame() < 3) {{ {calls} }} else {{ grant(); }}", (
                [(0,0)] * 2 + [tuple(0 if i in gone else 60 for i in (1,2))] * 2)
    if task == "A10":
        for killed in (True, False):
            kill = "g.kill();" if killed else ""
            check = '!g.is_alive()' if killed else 'g.get_health() === 60'
            other = CREATE.replace('"guard"', '"other"')
            yield f"const g = {CREATE};\nconst other = {other};", f"""
            if (g !== nil && other !== nil) {{
                if (GetFrame() === 1) {{ g.set_health(90); other.set_health(85); }}
                if (GetFrame() === 2) {{ {kill} }}
                if (GetFrame() === 5) {{
                    const before = other.get_health();
                    delayed(g);
                    assert({check} && before === other.get_health());
                }}
            }}
            """, [(0,0)] * 4 + [(0 if killed else 30,0)] * 2


def world_ok(task, frame, world):
    if task not in ("A04", "A08"):
        return True
    times = [2,4,6] if task == "A04" else [2,5]
    names = {name for name, start in zip("abc", times) if start <= frame}
    units = world["units"]
    return (set(units) == names and len(world["unitsById"]) == len(names)
            and all(u["owner"] == "Player_1" and u["team"] == "Player_1/teamPlayer_1"
                    and u["thing"] == "AlliedAntiVehicleVehicleTech1"
                    and u["waypoint"] == "Player_1_Start" for u in units.values()))
