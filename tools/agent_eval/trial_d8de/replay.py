"""Offline trial. All compiler outputs and the private stdio VM live in temp."""
import hashlib, json, shutil, subprocess, sys, tempfile
from pathlib import Path

here = Path(__file__).resolve().parent
ex = here.parents[2] / "examples"
tools = Path(sys.argv[1])
ts, vm = [tools.resolve() / (x + ".exe") for x in ("ra3ts","ra3vm")]
errors = []
log = {}

def save(p, data):
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(data, ensure_ascii=False, indent=2)+"\n", encoding="utf8")

def read(p):
    return json.loads(p.read_text(encoding="utf8"))

def run(label, *args, code=0, stdin=None):
    r = subprocess.run(args, cwd=work, input=stdin, capture_output=True,
                       encoding="utf8", timeout=70)
    out = r.stdout.strip() or r.stderr.strip()
    try:
        data = json.loads(out)
    except ValueError:
        data = out
    if r.returncode != code:
        errors.append(label)
        print(label, r.returncode, (r.stderr or out)[:400])
    log[label] = dict(argv=list(map(str,args)), exit=r.returncode, expected=code,
                      stderr=r.stderr if r.stdout else "", output=data)
    return data

money = "/players/Player_1/money"
def scenario(values, **extra):
    return dict(frames=len(values)-1, assertions=[
        dict(frame=i,path=money,equals=x) for i,x in enumerate(values) if x is not None], **extra)

def trial(label, src, spec=None, code=0):
    (work/"main.ts").write_text(src, encoding="utf8")
    if spec is None:
        data = run(label,ts,"check","main.ts",code=code)
    else:
        save(work/"case.json",spec)
        data = run(label,ts,"agent","validate","main.ts","--ra3vm",vm,
                   "--scenario","case.json","--json",code=code)
        events = ((data.get("simulation") or {}).get("events") or []) if isinstance(data,dict) else []
        summaries = [e for e in events if e["kind"]=="summary"]
        print(label, summaries[0]["assertionFailures"] if summaries else str(data)[:300])
        if len(summaries)!=1 or summaries[0]["passed"] != (code==0):
            errors.append(label+" summary")
        log[label]["output"] = [e for e in events if e["kind"] in ("assert","summary","diagnostic")]
        if not summaries:
            log[label]["output"] = data
        log[label]["scenario"] = spec
        if label in ("A04","A08","A08 bad"):
            log[label]["roster"] = {
                e["frame"]: sorted(e["data"]["units"]) for e in events
                if e["kind"]=="state" and e["frame"] in (29,30,59,60,61)}
    log[label]["source"] = src
    return data

def deliver(name,src):
    p=here/"delivery"/name/"main.ts"
    p.parent.mkdir(parents=True,exist_ok=True)
    p.write_text(src,encoding="utf8")

def timed(body, init=""):
    return init+"\nlet tick = 0;\nframe {\n    tick += 1;\n    "+body+"\n}\n"

start='MoneyModule.set_player_money("Player_1", 500);'
award='MoneyModule.add_player_money("Player_1", 25);'
lookup='const guard = UnitHelper.get_unit_from_name("guard01");'
refs='const [x, y, z] = WaypointModule.get_position("敌军基地-1");\n'+lookup+'\n'
team="Player_2/teamPlayer_2"
point=dict(name="敌军基地-1",x=100,y=80,z=0)
unit=dict(name="guard01",thing="Mod_Tank",team=team,x=100,y=80)
with tempfile.TemporaryDirectory() as tmp:
    work=Path(tmp)
    for exe in (ts,vm):
        run(exe.stem,exe,"--version")
        log[exe.stem]["sha256"]=hashlib.sha256(exe.read_bytes()).hexdigest()
    for key in ("UnitHelper.get_unit_from_name","Unit:is_alive"):
        run("A01 "+key,ts,"describe",key,"--json")
    safe=lookup+'\nif (guard !== nil) { if (guard.is_alive()) { '+award+' } }'
    trial("A01",safe)
    ctx=read(ex/"context/context.json")
    save(work/"context.json",ctx)
    run("A02",ts,"context","list","things","--context","context.json","--json")
    spawn='UnitCreateHelper.create_unit_at_waypoint("w1", "Mod_Tank", "'+team+'", "敌军基地-1");'
    for thing in ("Mod_Tank","UnknownTrialTank"):
        src=spawn.replace("Mod_Tank",thing)
        (work/"main.ts").write_text(src,encoding="utf8")
        run("A02 "+thing,ts,"agent","references","main.ts","--context","context.json","--json")
    trial("A03",timed('const inside = tick === 2 || tick === 3 || tick === 5;\n    if (inside && !paid) { paid = true; '+award+' }',start+'\nlet paid = false;'),scenario([500,500,525,525,525,525]))
    waves=timed('if (tick === 30) { '+spawn+' }\n    if (tick === 60) { '+spawn.replace("w1","w2")+' }')
    def wavecase():
        return dict(frames=61,waypoints=[point],assertions=[
            dict(frame=f,path="/units/"+name+"/team",equals=team)
            for f,name in [(30,"w1"),(60,"w2"),(61,"w2")]])
    trial("A04",waves,wavecase())
    reward=timed("if (tick === 2) { "+award+" }",start)
    deliver("reward",reward)
    trial("A05 old",reward.replace(", 25",", 10"),scenario([500,500,510,510]))
    trial("A05",reward,scenario([500,500,525,525]))
    trial("A06 bad",reward.replace(', 25',', "25"'),code=1)
    trial("A06",reward,scenario([500,500,525,525]))
    trial("A07 bad",reward.replace("===" ,">="),scenario([500,500,525,525]),1)
    trial("A07",reward,scenario([500,500,525,525]))
    trial("A08 bad",waves.replace("tick === 60","tick === 60 && tick < 60"),wavecase(),1)
    trial("A08",waves,wavecase())
    quit_src=timed('if (tick === 2) { active = false; pending = false; }\n    if (tick === 3 && pending) { '+award+' }',start+'\nlet active = true;\nlet pending = true;')
    trial("A09 bad",quit_src.replace("pending = false;",""),scenario([500,500,500,500]),1)
    trial("A09",quit_src,scenario([500,500,500,500]))
    delay=timed("if (tick === 3) { "+safe+" }",start)
    trial("A10 live",delay,scenario([500,None,None,525],units=[unit]))
    trial("A10 destroyed",delay,scenario([500,None,None,500],units=[unit],events=[dict(frame=2,kind="destroy",name="guard01")]))
    trial("A10 missing",delay,scenario([500,None,None,500]))
    conflict="""function settle(win: boolean, lose: boolean): int
    ensures result >= 0 && result <= 2;
    ensures !lose || result == 2;
    ensures lose || !win || result == 1;
{
    if (lose) { return 2; }
    if (win) { return 1; }
    return 0;
}
"""
    trial("A11 bad",conflict.replace("if (lose)", "if (lose && !win)"),code=1)
    trial("A11",conflict)
    old="""function cost(balance: int): int
    requires balance >= 100;
    ensures result == balance - 100;
    ensures result >= 0;
{
    return balance - 100;
}
"""
    trial("A12 old",old)
    trial("A12",old+"""function bonus(n: int): int
    requires n >= 0 && n <= 100;
    ensures result == n + 25;
{
    return n + 25;
}
""")
    ir=dict(schemaVersion=1,players=[dict(name="Player_1",money=500)])
    save(work/"trial.ir.json",ir)
    req=[("load",dict(path=str(work/"trial.ir.json"))),("step",dict(frames=3)),("exportScenario",dict(paths=[money]))]
    lines="".join(json.dumps(dict(jsonrpc="2.0",id=i,method=m,params=p))+"\n" for i,(m,p) in enumerate(req,1))
    result=run("A13",vm,"serve",stdin=lines)
    export=json.loads(result.splitlines()[-1])
    log["A13"]["output"]=export
    if "result" in export:
        save(work/"export.json",export["result"])
        run("A13 replay",vm,"run","trial.ir.json","--scenario","export.json")
    else:
        errors.append("export")
    purchase=timed("""if (tick === 2) { MoneyModule.add_player_money("Player_1", 1); }
    if (tick === 3) { MoneyModule.add_player_money("Player_2", 100); }
    if (tick <= 2) {
        if ((MoneyModule.get_player_money("Player_1") ?? 0) >= 100) { MoneyModule.add_player_money("Player_1", -100); }
        if ((MoneyModule.get_player_money("Player_2") ?? 0) >= 100) { MoneyModule.add_player_money("Player_2", -100); }
    }""",start.replace("500","99")+'\nMoneyModule.set_player_money("Player_2", 100);')
    deliver("purchase",purchase)
    deliver("refs",refs)
    spec=read(ex/"vm/purchase.json")
    trial("A14 before",purchase.replace("tick <= 2","tick <= 3"),spec,1)
    trial("A14 after",purchase,spec)
    shutil.copyfile(ex/"vm/purchase.ts",work/"main.ts")
    bad=run("negative",ts,"agent","validate","main.ts","--ra3vm",vm,"--scenario",ex/"vm/purchase-wrong.json","--json",code=1)
    failure=next(e for e in bad["simulation"]["events"] if e["kind"]=="summary")["firstFailure"]
    save(here/"delivery/negative/record.json",dict(claim="pass",answer={k:failure[k] for k in ("frame","path","actual","expected")}))
    shutil.copyfile(ex/"vm/main.ts",work/"main.ts")
    run("A15 build",ts,"build","main.ts","out","--debug")
    build=read(work/"out/build-info.json")["debug"]["buildId"]
    lua=(work/"out/main/init.lua").read_text(encoding="utf8").splitlines()
    line,=[i for i,s in enumerate(lua,1) if "ra3ts_dbg_trace(" in s and "MoneyModule.set_player_money" in s]
    event=dict(buildId=build,lua="init.lua",luaLine=line,frame=0,name="MoneyModule.set_player_money",kind="action")
    (work/"trace.log").write_text("[RA3TS] "+json.dumps(event),encoding="utf8")
    mapped=run("A15",ts,"diagnose","out","trace.log","--json")["events"][0]["source"]
    save(here/"delivery/debug/record.json",dict(claim="pass",answer=dict(file=Path(mapped["file"]).name,line=mapped["line"])))
    trial("A16",reward,scenario([500,500,525,525]))
    ctx["things"]["items"][0]["value"]="TrialHQ"
    ctx["things"]["items"][0]["symbol"]="Headquarters"
    ctx["players"]["items"].append(dict(id="players-2",symbol="Recipient",value="Player_1"))
    save(work/"context.json",ctx)
    dynamic=refs+"function find(name: string): Unit|nil { return UnitHelper.get_unit_from_name(name); }\nfind(\"guard01\");\n"
    (work/"main.ts").write_text(dynamic,encoding="utf8")
    run("A17",ts,"agent","references","main.ts","--context","context.json","--json")
    log["A17"].update(source=dynamic,context=ctx)
    mission=refs+start+'''
if (guard !== nil) {
    const [gx, gy, gz] = guard.get_position();
    if (guard.is_alive() && gx === x && gy === y && x !== nil && y !== nil) {
        MoneyModule.add_player_money("Player_1", 25);
    }
}
'''
    for x in (50,100):
        world=dict(units=[dict(unit,x=x,thing="TrialHQ",instanceId=41)],waypoints=[point])
        case=scenario([525 if x==100 else 500]*2,**world)
        for prop in ("x","y","instanceId"):
            case["assertions"].append(dict(frame=1,path="/units/guard01/"+prop,equals=world["units"][0][prop]))
        trial("A18 "+str(x),mission,case)
    trees=[dict(unit,name=f"tree{i}_{y}",thing="Tree",x=i,y=y) for i in range(20,181,20) for y in (30,70)]
    assert all(abs(a["y"]-50)>=15 and all((a["x"]-b["x"])**2+(a["y"]-b["y"])**2>=100 for b in trees if b!=a) for a in trees)
    trial("A19",refs,dict(frames=1,units=trees,assertions=[dict(frame=1,path="/units/"+a["name"]+"/y",equals=a["y"]) for a in trees]))
    trial("A20",mission,scenario([525,525],**world))
    run("A20 refs",ts,"agent","references","main.ts","--context","context.json","--json")
    trial("A20 moved",mission,scenario([500,500],units=world["units"],waypoints=[dict(point,x=110)]))
    save(here/"evidence.json",log)
    if not errors:
        result=subprocess.run([sys.executable,"-X","utf8",here.parent/"run.py",here/"delivery",
                               "--ts",ts,"--vm",vm],capture_output=True,encoding="utf8")
        if result.returncode:
            print(result.stderr)
            errors.append("automatic exercises")
        save(here/"report.json",json.loads(result.stdout))
    print("unexpected",errors)
    sys.exit(bool(errors))
