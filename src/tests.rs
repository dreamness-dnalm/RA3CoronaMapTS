use super::*;
#[test]
fn ra3_vm() {
    let vm = Vm::new();
    assert!(vm.run(
        r#"
            assert(type(true)=="boolean" and type(false)=="boolean")
            assert(tostring(true)=="true" and tostring(false)=="false")
            assert((0 and true)==true and (0==true)==false)
            assert((1==true)==false and (false==nil)==false)
            assert(false~=nil and nil~=false and false~=0)
            assert(not false and not nil and not not 0)
            assert((not not (0 or false))==true)
            assert((1<2)==true and (1>2)==false)
            assert((false or 4)==4 and (false and 4)==false)
            t={} t[true]=1 t[false]=2 t[1]=3
            assert(t[true]==1 and t[false]==2 and t[1]==3)
            if false then error("false branch") end
        "#
    ));
}
#[test]
fn ra3_source() {
    let src = r#"
            function id(b:boolean):boolean { return b; }
            prove reflexive(x:boolean){ return id(x)==x; }
            assert((0 && true)===true);
            assert((0 == true)===false);
            assert((0 || false)===true);
            assert((nil && true)===false);
            assert(false!==nil);
            assert(id(false)===false);
            assert(!nil && !false && !!0 && !!"");
            if(0){assert(true);}else{assert(false);}
            if(false){assert(false);}
            assert(true || EvaluateCondition("unavailable"));
            assert(!(false && EvaluateCondition("unavailable")));
        "#;
    simulate(src, 0).unwrap();
    assert_eq!(
        compile("prove wrong(x:boolean){return x==true;}").unwrap_err()["code"],
        "E303"
    );
}
#[test]
fn truth_matrix() {
    let values = ["nil", "false", "true", "0", "1", r#""""#, r#""x""#];
    let mut src = String::new();
    for (i, x) in values.iter().enumerate() {
        for (j, y) in values.iter().enumerate() {
            for (op, result) in [
                ("&&", i > 1 && j > 1),
                ("||", i > 1 || j > 1),
                ("==", i == j),
                ("!=", i != j),
            ] {
                src.push_str(&format!("assert(({x} {op} {y}) === {result});\n"));
            }
        }
    }
    simulate(&src, 0).unwrap();
}
#[test]
fn standard_classes() {
    let src = include_str!("../examples/units.ts");
    let p = compile(src).unwrap();
    assert!(
        p.init
            .contains(":add_include_things(\"SovietMiner\"):build()")
    );
    assert_eq!(p.init.matches("new_filter_builder()").count(), 1);
    simulate(src, 0).unwrap();
    let prefix = "const u=UnitHelper.get_unit_from_name(\"guard\");";
    for (suffix, code) in [
        ("u.kill();", "E212"),
        ("if(u!==nil){u.set_name(3);}", "E203"),
        ("if(u!==nil){print(u.no_such_field);}", "E213"),
        ("if(u!==nil){u.kill();}u.kill();", "E212"),
        ("if(u!==nil || true){u.kill();}", "E212"),
    ] {
        assert_eq!(
            compile(&format!("{prefix}{suffix}")).unwrap_err()["code"],
            code
        );
    }
}
#[test]
fn declarations_and_locals() {
    let p = compile("declare function host(id:number):Unit|nil; const x=host(1);").unwrap();
    assert!(!p.init.contains("declare"));
    assert!(!p.init.contains("function host"));
    assert_eq!(
        compile("declare function host(id:number):void;host(false);").unwrap_err()["code"],
        "E203"
    );
    simulate(
        "frame {let i=1; if(false){}else if(i==1){const n=i+1;assert(n==2);} i=2;}",
        3,
    )
    .unwrap();
}
#[test]
fn events_and_timing() {
    simulate(include_str!("../examples/events.ts"), 5).unwrap();
    assert_eq!(
        compile("function bad(n:number):void{} EventSys.subscribe(\"x\",bad);").unwrap_err()["code"],
        "E217"
    );
    assert_eq!(
        compile("function bad(n:number):void{} SchedulerModule.delay_call(bad,1,nil);")
            .unwrap_err()["code"],
        "E217"
    );
}
#[test]
fn counter_migration() {
    let path = "lib/basic_module/CounterModule.lua";
    let scripts = library().unwrap();
    assert_eq!(scripts.iter().filter(|(_, p, _)| *p == path).count(), 1);
    let index = scripts.iter().position(|(_, p, _)| *p == path).unwrap();
    assert_eq!(LEGACY_LIBRARY[index].1, path);
    assert_ne!(scripts[index].2, LEGACY_LIBRARY[index].2);
    for module in [scripts[index].2, LEGACY_LIBRARY[index].2] {
        let vm = Vm::new();
        assert!(vm.run(include_str!("../tools/mock.lua")));
        assert!(vm.run(std::str::from_utf8(module).unwrap()));
        assert!(vm.run(r#"
                trace=""
                function ExecuteAction(action,name,key)
                    trace=trace..action.."/"
                    if name then assert(name=="n") end
                    if key then assert(key=="label") end
                end
                function LoggerModule.error(source,msg) trace=trace..source end
                CounterModule.set_counter_value("n",12)
                CounterModule.show_counter("n","label")
                CounterModule.hide_counter("n")
                CounterModule.show_timer("n","label")
                CounterModule.hide_timer("n")
                CounterModule.enable_visible_counter_or_timer(false)
                CounterModule.enable_visible_counter_or_timer(true)
                CounterModule.set_counter_value("n",false)
                assert(CounterModule.get_counter_value("n")==12)
                assert(trace=="DISPLAY_COUNTER/HIDE_COUNTER/DISPLAY_COUNTDOWN_TIMER/HIDE_COUNTDOWN_TIMER/DISABLE_COUNTDOWN_TIMER_DISPLAY/ENABLE_COUNTDOWN_TIMER_DISPLAY/CounterModule.set_counter_value")
            "#));
    }
}
#[test]
fn lightweight_classes() {
    let src = include_str!("../examples/waves.ts");
    let p = compile(src).unwrap();
    assert_eq!(p.init.matches("newtag()").count(), 1);
    simulate(src, 4).unwrap();
    for (src, code) in [
        ("class A { n:number; constructor(){} }", "E221"),
        (
            "class A { n:number; constructor(){this.n=this.n;} }",
            "E221",
        ),
        (
            "class A { readonly n:number; constructor(){this.n=1;} } const a=new A();a.n=2;",
            "E222",
        ),
        ("const a=new Unit();", "E220"),
        ("class A { constructor(){} } const a=new A(2);", "E211"),
    ] {
        assert_eq!(compile(src).unwrap_err()["code"], code);
    }
}
#[test]
fn enum_migrations() {
    let scripts = library().unwrap();
    let vm = Vm::new();
    let mut count = 0;
    for (i, (_, path, bytes)) in scripts.iter().enumerate() {
        if !path.starts_with("lib/enums/") {
            continue;
        }
        assert_ne!(*bytes, LEGACY_LIBRARY[i].2);
        assert!(vm.run(std::str::from_utf8(LEGACY_LIBRARY[i].2).unwrap()));
        count += 1;
    }
    assert_eq!(count, 19);
    let names: std::collections::BTreeSet<_> = MIGRATIONS
        .iter()
        .filter(|(path, _, _)| path.starts_with("lib/enums/"))
        .flat_map(|(_, _, src)| {
            src.lines()
                .filter_map(|l| l.strip_prefix("enum ")?.split_whitespace().next())
        })
        .collect();
    assert_eq!(names.len(), 20);
    for name in &names {
        assert!(vm.run(&format!("old_{name}={name} {name}=nil")));
    }
    for (_, path, bytes) in scripts {
        if path.starts_with("lib/enums/") {
            assert!(vm.run(std::str::from_utf8(bytes).unwrap()))
        }
    }
    for name in names {
        assert!(vm.run(&format!("for k,v in old_{name} do assert({name}[k]==v) end for k,v in {name} do assert(old_{name}[k]==v) end")));
    }
    simulate(
        "enum Stage { Ready=1, Done=2 } let stage:Stage=Stage.Ready; assert(stage!=Stage.Done);",
        0,
    )
    .unwrap();
}
#[test]
fn loops_and_arithmetic() {
    simulate(
        r#"
            let sum=0;
            for(let i=0;i<10;i++){
                if(i===2){continue;}
                if(i===5){break;}
                for(let j=0;j<3;j++){
                    if(j===1){break;}
                    sum+=i;
                }
            }
            assert(sum===8);
            while(sum>5){sum--;}
            sum*=6;sum/=2;sum%=4;
            assert(sum===3);
            assert(-7%3===-1);
            assert(7/2===3.5);
            let s="x"; s+="y";assert(s==="xy");
            for(let i=2;i<2;i++){assert(false);}
        "#,
        0,
    )
    .unwrap();
    assert_eq!(compile("break;").unwrap_err()["code"], "E232");
    assert_eq!(compile("const x=1;x++;").unwrap_err()["code"], "E206");
}
#[test]
fn procedures() {
    simulate(
        "let n=0; function add(x:number):void {n=n+x;} frame {add(2);assert(n==2 || n==4);}",
        2,
    )
    .unwrap();
    assert_eq!(
        compile("function f():void {} prove p(){return f();}").unwrap_err()["code"],
        "E301"
    );
}
#[test]
fn single_result() {
    let p = compile("print(exCounterGetByName(\"x\"));").unwrap();
    let vm = Vm::new();
    assert!(vm.run("function exCounterGetByName(x) return nil, 42 end function print(a,b) assert(a==nil and b==nil) end"));
    assert!(vm.run(&p.init));
}
#[test]
fn enum_types() {
    assert!(compile("PlayerModule.is_player_human(PlayerEnum.Player_1);").is_ok());
    assert_eq!(
        compile("PlayerModule.is_player_human(FactionEnum.ALLIED);").unwrap_err()["code"],
        "E203"
    );
    assert_eq!(
        compile("print(PlayerEnum.Missing);").unwrap_err()["code"],
        "E201"
    );
}
#[test]
fn library_syntax() {
    let mut bad = vec![];
    for &(_, path, bytes) in &library().unwrap() {
        let s = std::str::from_utf8(bytes).unwrap();
        if !Vm::new().parse(s) {
            bad.push(path)
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
#[test]
fn diagnostics() {
    for (s, c) in [
        ("print(x); let x = 1;", "E201"),
        ("const x=1; x=2;", "E206"),
        ("let x:boolean=0;", "E203"),
        ("CounterModule.set_counter_value(1,2);", "E203"),
        ("CounterModule.get_counter_value();", "E211"),
        ("missing();", "E210"),
        ("prove bad(x:boolean){return x;}", "E303"),
        ("prove bad(){return exCounterGetByName(\"x\")==1;}", "E301"),
        ("let n=1", "E101"),
        ("let n=1; frame {let x=0;} print(x);", "E201"),
        ("function f():number{return f();}", "E210"),
    ] {
        let e = compile(s).unwrap_err();
        assert_eq!(e["code"], c, "{s} {e}");
    }
}
#[test]
fn deployed_order() {
    let p = compile(include_str!("../examples/counter.ts")).unwrap();
    assert_eq!(p.cases, 4);
    assert!(!p.init.contains("safety"));
    assert!(p.init.find("set_counter").unwrap() < p.init.find("show_counter").unwrap());
    assert_eq!(library().unwrap()[0].1, "lib/_meta/_meta.lua");
    assert_eq!(
        library().unwrap().iter().filter(|a| a.0 == "frame").count(),
        3
    );
    simulate(include_str!("../examples/counter.ts"), 5).unwrap();
}
#[test]
fn semantics() {
    simulate(r#"assert(1+2*3===7); assert(!false && true); assert("日" + "冕" == "日冕"); assert("a\n\"b" !== "a"); let x = 0; frame { x = x+1; if(x>1){assert(x==2);}else{assert(x==1);} }"#,2).unwrap();
}

#[test]
fn filters_arrays_and_returns() {
    simulate(include_str!("../examples/filter.ts"), 0).unwrap();
    simulate("let total=0;const xs=[1,2,3];for(const x of xs){if(x===2){continue;}total+=x;}assert(total===4);",0).unwrap();
    assert_eq!(compile("const xs=[1,false];").unwrap_err()["code"], "E203");
    assert_eq!(
        compile("const [a,b]=GetFrame();").unwrap_err()["code"],
        "E241"
    );
    assert_eq!(
        compile("let xs=[1];print(xs[false]);").unwrap_err()["code"],
        "E203"
    );
}

#[test]
fn init_barrier_event_before_step() {
    let p = compile(
        r#"let ticks = 0;
EventSys.subscribe("wave", (event: MapEvent): void => { ticks++; });
function step(): void { ticks++; }
frame { step(); }"#,
    )
    .unwrap();
    let step = p.init.find("function cts_step").unwrap();
    assert!(step < p.init.find("cts_ticks = 0").unwrap());
    let site = p
        .init
        .lines()
        .position(|s| s.starts_with("EventSys.subscribe"))
        .unwrap()
        + 1;
    assert!(
        p.locations
            .iter()
            .any(|r| r["lua"] == "init.lua" && r["luaLine"] == site && r["line"] == 2)
    );
    for state in 0..=2 {
        let vm = Vm::new();
        assert!(vm.run("reports=0 function print(s) reports=reports+1 report=s end EventSys={}"));
        if state != 0 {
            assert!(vm.run(
                "function EventSys.subscribe(k,f) assert(cts_step ~= nil and cts_ticks == 0) end"
            ));
            if state == 1 {
                assert!(vm.run("function EventSys.subscribe(k,f) error('original') end"));
            }
            assert_eq!(vm.run(&p.init), state == 2);
        }
        for _ in 0..3 {
            assert!(vm.run(&p.frame));
        }
        if state == 2 {
            assert!(vm.run("assert(ra3ts_init_state == 2 and reports == 0 and cts_ticks == 3)"));
        } else {
            let line = if state == 0 { 0 } else { site };
            let expected = format!(
                r#"[RA3TS] {{"kind":"init","name":"RA3TS_INIT_INCOMPLETE","state":{state},"lua":"init.lua","luaLine":{line}}}"#
            );
            assert!(vm.run(&format!(
                "assert(reports == 1 and report == {}) assert((cts_ticks or 0) == 0)",
                quote(&expected)
            )));
        }
    }
}

#[test]
fn init_barrier_keeps_namespace_and_class_dependencies() {
    let p = compile(
        r#"
        export namespace Score {
            export let n: number = 1;
            export function add(): void { Score.n++; }
        }
        Score.add();
        class Box { n:number; constructor(){this.n=Score.n;} }
        const box = new Box();
        function step(): void { assert(box.n == 2); }
        frame { step(); }
    "#,
    )
    .unwrap();
    run_program(&p, 2).unwrap();
}

#[test]
fn init_barrier_phases_and_order() {
    for src in [
        "frame { print(1); }",
        "frame { assert(true && true); }",
        "print(1);",
    ] {
        let p = compile(src).unwrap();
        assert!(!p.init.contains("ra3ts_init_") && !p.frame.contains("ra3ts_init_"));
    }
    let p = compile(
        "print(1); function value(): number { return 2; } print(value()); frame { print(3); }",
    )
    .unwrap();
    let vm = Vm::new();
    assert!(vm.run("n=0 function print(x) n=n+1 assert(n==x) end"));
    assert!(vm.run(&p.init) && vm.run(&p.frame) && vm.run("assert(n==3)"));
}

#[test]
fn projects() {
    let p = compile_file("examples/project/main.ts").unwrap();
    assert!(p.init.find("function cts_ra3ts_module").unwrap() < p.init.find("_ticks = 0").unwrap());
    assert_eq!(p.init.matches("_ticks = 0").count(), 1);
    run_program(&p, 5).unwrap();
    let dir = std::path::Path::new("target").join(format!("project-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("a.ts");
    let b = dir.join("b.ts");
    std::fs::write(&a, "import { ready } from \"./b\";").unwrap();
    std::fs::write(&b, "import \"./a\";").unwrap();
    assert_eq!(compile_file(&a).unwrap_err()["code"], "E250");
    std::fs::write(&b, "const ready=true;").unwrap();
    assert_eq!(compile_file(&a).unwrap_err()["code"], "E252");
    std::fs::write(&b, "// source\nexport const ready: number=false;").unwrap();
    let err = compile_file(&a).unwrap_err();
    assert_eq!(err["line"], 2);
    assert!(err["file"].as_str().unwrap().ends_with("b.ts"));
}

#[test]
fn defaults_and_lazy_choice() {
    simulate(
        r#"
        function yes(b:boolean=true):boolean{return b;}
        function pick(n?:number):number {return n ?? 3;}
        assert(yes()===true);
        assert(yes(false)===false);
        assert(yes(nil)===true);
        assert(pick()===3);
        assert(pick(0)===0);
        assert((false ?? true)===false);
        assert((true ? false : true)===false);
        assert((true ? nil : 5)===nil);
        assert((nil ?? 0)===0);
        assert((0 ?? EvaluateCondition("missing"))===0);
        assert((false ? EvaluateCondition("missing") : true)===true);
        prove identity(b:boolean){return (b ? false : true)===!b;}
    "#,
        0,
    )
    .unwrap();
    assert_eq!(
        compile("function f(a?:number,b:number):void{}").unwrap_err()["code"],
        "E224"
    );
    assert_eq!(
        compile("function f(a:boolean=false):void{} f(1);").unwrap_err()["code"],
        "E203"
    );
}

#[test]
fn records_and_tuple_returns() {
    simulate(
        r#"
    type Health = number;
    interface Stats { readonly id:number; hp: Health; active?:boolean; }
    const a:Stats = {id:7,hp:10};
    a.hp-=2;
    function info(stat:Stats):[number,boolean] {
        return [stat.hp, stat.active ?? false];
    }
    const [hp,active]=info(a);
    assert(hp===8);
    assert(active===false);
    assert(info(a)===8);
    "#,
        0,
    )
    .unwrap();
    assert_eq!(
        compile("interface A{a:number;}const a:A={b:2};").unwrap_err()["code"],
        "E203"
    );
    assert_eq!(
        compile("interface A{readonly a:number;}const a:A={a:2};a.a=1;").unwrap_err()["code"],
        "E222"
    );
}

#[test]
fn native_signatures_and_multi_result_modules() {
    assert_eq!(NATIVE.lines().count(), 305);
    assert!(
        !compile("exCounterSetByName(\"n\",1);")
            .unwrap()
            .init
            .contains("declare")
    );
    simulate(
        r#"
        WaypointModule.set_position("home",3,-4,0);
        const [x,y,z] = WaypointModule.get_position("home");
        assert(x===3 && y===-4 && z===0);
        UnitRallyModule.set_rally_pos(1,12,15,16);
        const [a,b,c]=UnitRallyModule.get_rally_pos(1);
        assert(a===12 && b===15 && c===16);
        assert(GameModule.to_ra3_boolean(0)===true);
        assert(GameModule.from_ra3_boolean(false)===nil);
    "#,
        0,
    )
    .unwrap();
}

#[test]
fn offline_loop_budget() {
    assert_eq!(simulate("while(true){}", 0).unwrap_err()["code"], "E501");
}
#[test]
fn migrated_modules_preserve_public_surface() {
    let manifest = library().unwrap();
    assert_eq!(manifest.len(), LEGACY_LIBRARY.len());
    for (index, &(phase, path, bytes)) in manifest.iter().enumerate() {
        let (old_phase, old_path, old) = LEGACY_LIBRARY[index];
        assert_eq!((phase, path), (old_phase, old_path));
        let Some(&(_, ns, _)) = MIGRATIONS.iter().find(|(p, _, _)| *p == path) else {
            assert_eq!(bytes, old);
            continue;
        };
        if phase != "once" || !path.contains("/basic_module/") {
            continue;
        }
        let vm = Vm::new();
        assert!(vm.run(include_str!("../tools/mock.lua")));
        assert!(vm.run(std::str::from_utf8(old).unwrap()));
        assert!(vm.run(&format!("original = {ns} {ns}=nil")));
        match ns {
            "DialogModule" => assert!(vm.run("original.register_dialog_click_listener=nil")),
            "TopButtonModule" => assert!(vm.run("original.register_button_click_callback=nil")),
            _ => {}
        }
        assert!(vm.run(std::str::from_utf8(bytes).unwrap()));
        assert!(vm.run(&format!("for k,v in original do assert(type(v)==type({ns}[k])) end for k,v in {ns} do assert(type(v)==type(original[k])) end")),"{ns}");
    }
}

#[test]
fn declared_host_contracts() {
    let all = HOST.as_ref().unwrap();
    for row in API.lines() {
        let mut parts = row.split_whitespace();
        let name = parts.next().unwrap();
        let sig = &all[name];
        assert_eq!(sig.ret, parts.next().unwrap(), "{name}");
        assert_eq!(sig.args, parts.collect::<Vec<_>>(), "{name}");
    }
}

#[test]
fn tagged_library_parity() {
    let scripts = library().unwrap();
    let vm = Vm::new();
    assert!(vm.run(include_str!("../tools/mock.lua")));
    for &(_, path, bytes) in LEGACY_LIBRARY {
        if path.contains("/object/")
            || path.ends_with("FilterHelper.lua")
            || path.ends_with("_meta.lua")
        {
            assert!(vm.run(std::str::from_utf8(bytes).unwrap()), "{path}");
        }
    }
    let names = ["Unit", "Filter", "FilterBuilder", "Player", "Team"];
    for name in names {
        assert!(vm.run(&format!("old_{name}={name} {name}=nil")));
    }
    for &(phase, path, bytes) in &scripts {
        if phase == "once" {
            assert!(vm.run(std::str::from_utf8(bytes).unwrap()), "{path}");
        }
    }
    for name in names {
        assert!(vm.run(&format!("for k,v in old_{name} do assert(type({name}[k])==type(v), k) end for k,v in {name} do assert(type(old_{name}[k])==type(v), k) end")),"{name}");
    }
    assert!(vm.run(
        r#"
        local u=UnitHelper.get_unit_from_name("guard")
        assert(tag(u)==_meta.tags.unit_tag)
        assert(u:is_alive() and u:equals(u))
        assert(u:equals(nil)==nil)
        assert(UnitHelper.get_unit_auto_name()=="name_temp_name__1")
        assert(UnitHelper.get_unit_auto_name()=="name_temp_name__2")
        local b=FilterHelper.new_filter_builder()
        assert(tag(b)==_meta.tags.filter_builder_tag)
        b:add_include_things("A"):add_include_things({"B","C"})
        assert(getn(b.include_things)==3)
        assert(FilterHelper.new_filter_builder().include_things==nil)
        local f=b:set_rule("ALL"):add_relationships({"SELF","ALLIES"}):build()
        assert(tag(f)==_meta.tags.filter_tag)
        assert(f.system_filter.Rule=="ALL" and f.system_filter.Relationship=="SELF ALLIES")
        local p=PlayerHelper.get_player_from_name("Player_1")
        assert(tag(p)==_meta.tags.player_tag)
        local team=TeamHelper.get_team_from_player_and_subname(p,nil)
        assert(tag(team)==_meta.tags.team_tag)
        assert(team.name=="Player_1/teamPlayer_1")
        assert(TeamHelper.get_team_from_player_and_subname(p,"scouts").name=="Player_1/scouts")
    "#
    ));
}

#[test]
fn scheduler_parity() {
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = Vm::new();
        assert!(vm.run(include_str!("../tools/mock.lua")));
        let load = |name: &str| {
            std::str::from_utf8(
                lib.iter()
                    .find(|(_, path, _)| path.ends_with(name))
                    .unwrap()
                    .2,
            )
            .unwrap()
        };
        assert!(vm.run(load("/SchedulerModule.lua")));
        assert!(vm.run(
            r#"
            n=0
            delayed=0
            function add(x) n=n+x end
            function later() delayed=delayed+1 end
            id=SchedulerModule.call_every_x_frame(add,2,2,{3})
            assert(id==1)
            SchedulerModule.delay_call(later,2,nil)
            SchedulerModule.delay_call(later,2,nil)
            SchedulerModule.pause_scheduler(id)
        "#
        ));
        for i in 1..=9 {
            assert!(vm.run(&format!("mock_frame={i}")));
            assert!(vm.run(load("/SchedulerModuleRunner.lua")));
            if i == 2 {
                assert!(vm.run("SchedulerModule.resume_scheduler(id)"));
            }
            if i == 7 {
                assert!(vm.run("SchedulerModule.restart_scheduler(id)"));
            }
            let expected = match i {
                1..=3 => 0,
                4..=5 => 3,
                6..=8 => 6,
                _ => 9,
            };
            assert!(vm.run(&format!(
                "assert(n=={expected}) assert(delayed=={})",
                if i < 3 { 0 } else { 2 }
            )));
        }
        assert!(vm.run("assert(getn(SchedulerModule._delay_call_schedulers)==0)"));
    }
}

#[test]
fn utility_parity() {
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = Vm::new();
        for &(_, path, bytes) in &lib {
            if path.ends_with("/MathUtil.lua") || path.ends_with("/StringUtil.lua") {
                assert!(vm.run(std::str::from_utf8(bytes).unwrap()));
            }
        }
        assert!(vm.run(
            r#"
            local values,n=StringUtil.split("a--b----", "--")
            assert(n==4 and values[3]=="" and values[4]=="")
            assert(StringUtil.make_string(values, "/")=="a/b//")
            local bytes,size=StringUtil.split("abc","")
            assert(size==3 and bytes[3]=="c")
            assert(StringUtil.LPad("ab",4)=="  ab")
            assert(StringUtil.LPad("longer",2,"0")=="longer")
            assert(MathUtil.hex_to_dec("ff")==255 and MathUtil.dec_to_hex(255)=="ff")
            assert(MathUtil.is_integer(-4) and not MathUtil.is_integer(-4.5))
            assert(MathUtil.is_in_error_range(5,4,2))
            assert(not MathUtil.is_in_error_range(5,4,1))
        "#
        ));
    }
}

#[test]
fn economy_and_upgrade_parity() {
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = Vm::new();
        for name in ["Game", "ProductionQueue", "Money", "Ore", "Upgrade"] {
            let suffix = format!("/{name}Module.lua");
            let script = lib.iter().find(|s| s.1.ends_with(&suffix)).unwrap();
            assert!(vm.run(std::str::from_utf8(script.2).unwrap()));
        }
        assert!(vm.run(
            r#"
            LoggerModule={debug=function(a,b) end}
            yard={}
            tank={}
            function ObjectGetProductionQueues(u)
                assert(u==yard)
                return {{Queue={{BuildCost=500,Type="Object"}}}},1
            end
            local queues,n=ProductionQueueModule.get_queues(yard)
            assert(n==1 and queues[1].Queue[1].Type==ProductionQueueItemTypeEnum.Object)
            assert(queues[1].Queue[1].BuildCost==500)
            function ObjectGetValue(u,p,c)
                assert(u==tank)
                if p==nil then assert(c==nil) return 500 end
                assert(p==yard and c==0)
                return c
            end
            assert(MoneyModule.get_unit_money_value(tank,nil,nil)==500)
            assert(MoneyModule.get_unit_money_value(tank,yard,0)==0)
            function ExecuteAction(action,a,b,c)
                last={action,a,b,c}
            end
            MoneyModule.add_player_money("Player_1",-20)
            assert(last[1]=="PLAYER_GIVE_MONEY" and last[2]=="Player_1" and last[3]==-20)
            function ObjectResetOreNodeBehaviorEvaState(u) u.reset=1 end
            function ObjectSetGatheredOreAmount(u,n) u.amount=n u.before=u.reset end
            OreModule.set_ore_gathered_amount(yard,42,false)
            assert(yard.amount==42 and yard.before==nil)
            OreModule.set_ore_gathered_amount(yard,0,true)
            assert(yard.amount==0 and yard.before==1)
            UpgradeModule.allow_upgrade("Player_1","Upgrade",false)
            assert(last[1]=="ALLOW_DISALLOW_ONE_UPGRADE" and last[4]==false)
            UpgradeModule.unit_enable_upgrade(tank,"Upgrade",true)
            assert(last[1]=="NAMED_RECEIVE_UPGRADE" and last[2]=="Upgrade" and last[3]==tank)
            function callback() return 42 end
            UpgradeModule.register_upgrade_complete_callback(callback)
            assert(onPlayerUpgradeCompleteEvent()==42)
        "#
        ));
    }
}

#[test]
fn text_recipients_and_order() {
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = Vm::new();
        for name in ["FloatingText", "PublicBoard", "UnitTopText"] {
            let suffix = format!("/{name}Module.lua");
            let script = lib.iter().find(|s| s.1.ends_with(&suffix)).unwrap();
            assert!(vm.run(std::str::from_utf8(script.2).unwrap()));
        }
        assert!(vm.run(
            r#"
            trace=""
            LoggerModule={error=function(a,b) trace=trace.."!" end}
            function exAddTextToPublicBoard(text,d) trace=trace..text..d end
            function exAddTextToPublicBoardForPlayer(p,text,d) trace=trace..p..text..d end
            PublicBoardModule.show_text("a",0,nil)
            PublicBoardModule.show_text("b",30,"X")
            PublicBoardModule.show_text("c",1,{"Y","X"})
            PublicBoardModule.show_text("d",31,nil)
            assert(trace=="a0Xb30Yc1Xc1!")
            trace=""
            function exObjectShowTextAtTopForPlayer(p,id,text,z,c)
                assert(id==7 and text=="hp" and z==0 and c==10)
                trace=trace..p.."S"
            end
            function exObjectUpdateTextAtTopForPlayer(p,id,text,z,c)
                assert(id==7 and text=="hp" and z==0 and c==10)
                trace=trace..p.."U"
            end
            UnitTopTextModule.set_or_update(7,"hp",0,10,{"X","Y"})
            assert(trace=="XSXUYSYU")
            function exShowTextAtPosForPlayer(p,text,x,y,z,c)
                assert(text=="hit" and x==1 and y==2 and z==3 and c==0)
                trace=trace..p
            end
            FloatingTextModule.show_text_at_pos("hit",1,2,3,{dec_value=0},{"Y","X"})
            FloatingTextModule.show_text_at_pos("hit",1,2,3,{dec_value=0},{})
            assert(trace=="XSXUYSYUYX")
        "#
        ));
    }
}

#[test]
fn stance_lookup_and_attack_order() {
    assert!(compile("const key = \"GUARD\"; const stance = StanceEnum[key]; if (stance !== nil) { UnitAttackModule.set_stance(\"tank\", stance); }").is_ok());
    for source in [
        "const s: string = StanceEnum.GUARD;",
        "const s: StanceEnum = StanceEnum[\"missing\"];",
        "const s = StanceEnum[0];",
    ] {
        assert_eq!(compile(source).unwrap_err()["code"], "E203");
    }
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = Vm::new();
        let script = lib
            .iter()
            .find(|s| s.1.ends_with("/UnitAttackModule.lua"))
            .unwrap();
        assert!(vm.run(std::str::from_utf8(script.2).unwrap()));
        assert!(vm.run(
            r#"
            LoggerModule={error=function(a,b) failed=true end}
            function ExecuteAction(name,a,b) last={name,a,b} end
            tank={}
            UnitAttackModule.attack_unit(tank,"target",false)
            assert(last[1]=="NAMED_ATTACK_NAMED" and last[2]==tank and last[3]=="target")
            UnitAttackModule.attack_unit(tank,"target",true)
            assert(last[1]=="NAMED_FORCE_ATTACK_NAMED")
            UnitAttackModule.set_stance(tank,"GUARD")
            assert(last[1]=="UNIT_SET_STANCE" and last[2]==tank and last[3]==0)
            UnitAttackModule.set_stance(tank,3)
            assert(last[3]==3)
            last=nil
            UnitAttackModule.set_stance(tank,"missing")
            assert(failed and last==nil)
        "#
        ));
    }
}

#[test]
fn units_teams_and_fog_parity() {
    assert_eq!(
        compile("const list = [1]; for (const key in list) { print(key); }").unwrap_err()["code"],
        "E242"
    );
    assert!(compile("enum Side { A=0, B=1 } for (const k in Side) { if (k == \"A\") { continue; } print(Side[k]); break; }").is_ok());
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = Vm::new();
        for suffix in [
            "/GameModule.lua",
            "/StringUtil.lua",
            "/UnitModule.lua",
            "/TeamModule.lua",
            "/FogModule.lua",
        ] {
            let script = lib.iter().find(|s| s.1.ends_with(suffix)).unwrap();
            assert!(vm.run(std::str::from_utf8(script.2).unwrap()));
        }
        assert!(vm.run(
            r#"
            LoggerModule={debug=function(a,b) end, error=function(a,b) failed=true end}
            tank={}
            function GetObjectById(id) if id==7 then return tank end end
            function GetObjectByScriptName(n) if n=="T" then return tank end end
            function ObjectsIsSame(a,b) return a==b end
            assert(UnitModule.equals(UnitModule.from_id(7),UnitModule.from_name("T")))
            assert(UnitModule.from_id(0)==nil and UnitModule.from_name("missing")==nil)
            function ObjectIsDisabled(u,status)
                assert(u==tank)
                seen=status
                return status~=nil
            end
            assert(UnitModule.is_disabled(tank)==false)
            assert(UnitModule.is_disabled(tank,{"EMP","HELD"}) and seen=="EMP HELD")
            assert(UnitModule.is_disabled(tank,"EMP") and seen=="EMP")
            function created(id) return id end
            UnitModule.register_create_event_callback(created)
            assert(onUnitCreateEvent(7)==7)
            function exTeamGetMembers(team)
                assert(team==TeamEnum.Player_1)
                return {tank},1
            end
            local members,size=TeamModule.get_members(TeamModule.from_player_name("Player_1"))
            assert(size==1 and members[1]==tank)
            PlayerEnum={A="P1",B="P2"}
            trace={}
            function ExecuteAction(op,a,b,c,d)
                if op=="MAP_REVEAL_ALL_PERM" then
                    assert(trace[a]==nil)
                    trace[a]=true
                end
                last={op,a,b,c,d}
            end
            FogModule.reveal_map(nil,true)
            assert(trace.P1 and trace.P2)
            FogModule.reveal_map("P1",false)
            assert(last[1]=="MAP_REVEAL_ALL_UNDO_PERM" and last[2]=="P1")
            FogModule.reveal_waypoint(nil,"wp",0,"r")
            assert(last[2]=="wp" and last[3]==0 and last[4]=="<All Players>" and last[5]=="r")
            function EvaluateCondition(op,p,u)
                assert(op=="NAMED_DISCOVERED" and u==tank)
                return p=="P1"
            end
            assert(UnitModule.is_in_player_sight(tank,"P1")==1)
            assert(UnitModule.is_in_player_sight(tank,"P2")==nil)
            assert(not failed)
        "#
        ));
    }
}

#[test]
fn weapons_radar_and_unit_ui_parity() {
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = Vm::new();
        for suffix in [
            "/UnitWeaponModule.lua",
            "/UnitHighlightModule.lua",
            "/RadarEventModule.lua",
            "/UnitTopButtonModule.lua",
        ] {
            let script = lib.iter().find(|s| s.1.ends_with(suffix)).unwrap();
            assert!(vm.run(std::str::from_utf8(script.2).unwrap()));
        }
        assert!(vm.run(
            r#"
            LoggerModule={error=function(a,b) failed=b end}
            tank={}
            assert(UnitWeaponMododule==UnitWeaponModule)
            function ObjectCreateAndFireTempWeaponToTarget(u,w,p,t)
                assert(u==tank and w=="W" and p.X==0 and p.Y==2 and p.Z==3)
                if t==nil then return false,"no target" end
                assert(t==tank)
                return true,nil
            end
            UnitWeaponModule.fire_with_temp_weapon(tank,"W",0,2,3,tank)
            assert(not failed)
            UnitWeaponModule.fire_with_temp_weapon(tank,"W",0,2,3,nil)
            assert(failed=="create temp weapon failed: no target")
            function ObjectSetWeaponSetUpdateWeaponCurrentAmmoCount(u,a,b,c,v)
                assert(u==tank and a==1 and b==2 and c==3)
                u.ammo=v
            end
            function ObjectGetWeaponSetUpdateWeaponCurrentAmmoCount(u,a,b,c)
                assert(a==1 and b==2 and c==3)
                return u.ammo
            end
            UnitWeaponModule.set_weapon_ammo_cnt(tank,1,2,3,0)
            assert(UnitWeaponModule.get_weapon_ammo_cnt(tank,1,2,3)==0)
            function ExecuteAction(op,a,b) last={op,a,b} end
            UnitHighlightModule.unit_flash(tank,1.1)
            assert(last[1]=="NAMED_FLASH" and last[2]==tank and last[3]==2)
            UnitHighlightModule.unit_outline(tank,UnitOutlineTypeEnum.YELLOW)
            assert(last[3]=="SELECTED")
            RadarEventModule.create_radar_event(RadarEventTypeEnum.CONTRUSTION,nil,nil,{7,0,-2})
            assert(last[1]=="RADAR_CREATE_EVENT" and last[3]=="Construction")
            assert(last[2].X==7 and last[2].Y==0 and last[2].Z==-2)
            RadarEventModule.create_radar_event("Banner",tank,"team",nil)
            assert(last[1]=="OBJECT_CREATE_RADAR_EVENT" and last[2]==tank)
            trace=""
            function exObjectChangeBtnAtTopVisibilityForPlayer(p,id,v)
                assert(id==7)
                trace=trace..p..v
            end
            UnitTopButtonModule.set_button_visible(7,false,{"A","B"})
            UnitTopButtonModule.set_button_visible(7,true,"A")
            assert(trace=="A0B0A1")
            function clicked() return 7 end
            UnitTopButtonModule.register_button_click_callback(clicked)
            assert(onUnitTopBtnClickEvent()==7)
        "#
        ));
    }
}

#[test]
fn typed_dictionary_keys_and_deletion() {
    simulate(
        r#"
        const flags: Record<number, boolean>={};
        flags[0] = false;
        flags[1] = true;
        assert(flags[0] === false && flags[1] === true);
        flags[0] = nil;
        assert(flags[0] === nil && flags[1] === true);
        let total = 0;
        for (const k in flags) { total += k; }
        assert(total === 1);
        const names: Record<string, number> = {};
        names["zero"] = 0;
        assert(names["zero"] === 0);
    "#,
        0,
    )
    .unwrap();
    for source in [
        "const d: Record<string, number> = {}; d[1] = 0;",
        "const d: Record<number, number> = {}; d[1] = false;",
        "const d: Record<number, number> = {}; const n: number = d[0];",
        "const d: Record<boolean, string> = {};",
    ] {
        assert!(compile(source).is_err(), "{source}");
    }
}

#[test]
fn event_queue_and_native_adapters() {
    for (legacy, lib) in [(true, LEGACY_LIBRARY.to_vec()), (false, library().unwrap())] {
        let vm = Vm::new();
        assert!(vm.run(include_str!("../tools/mock.lua")));
        for &(phase, path, bytes) in &lib {
            if phase == "once" {
                assert!(vm.run(std::str::from_utf8(bytes).unwrap()), "{path}");
            }
        }
        assert!(vm.run(
            r#"
            mock_frame=8
            trace=""
            function first(e)
                trace=trace.."A"..e.seq
                EventSys.unsubscribe(second_id)
                EventSys.emit("next",nil,nil)
            end
            function second(e) trace=trace.."B"..e.seq end
            function wild(e) trace=trace.."W"..e.seq end
            first_id=EventSys.subscribe("start",first)
            second_id=EventSys.subscribe("start",second)
            wild_id=EventSys.subscribe("*",wild)
            EventSys.push_event(nil)
            EventSys.emit("start",0,{})
            EventSys.emit("start",1,{})
            EventSys.process_frame()
            assert(trace=="A1B1W1A2W2")
            assert(getn(EventSys._queue.pending)==2)
            mock_frame=9
            assert(EventSys._queue.pending[1].frame_number==8)
            EventSys.process_frame()
            assert(trace=="A1B1W1A2W2W3W4")
            EventSys.unsubscribe(wild_id)
            EventSys.unsubscribe(first_id)
            original_mouse=onUserMousePosEvent
            EventSys.take_over_engine_event(nil,true)
            onUnitCreateEvent(7,9,"P")
            onUnitDieEvent(7,nil,9,nil,"P")
            onUnitTopBtnClickEvent("P",7)
            onCenterTopBtnClickEvent("P",2,1)
            onUserBtnChoiceDialogEvent("P",3,4)
            onUserLongTextDialogEvent("P",5,6)
            onUserHotKeyEvent("P",11,{X=2,Y=0,Z=3})
            onUserMousePosEvent("P",{X=0,Y=5},{X=1,Y=2,Z=3})
            onCustomBtnClickEvent("P",0,0)
            local q=EventSys._queue.pending
            assert(getn(q)==9)
            assert(q[1].event_type=="UNIT_CREATE" and q[1].seq==5 and q[1].source==7)
            assert(q[2].payload.attacker_object_id==nil and q[2].payload.owner_player_name=="P")
            assert(q[3].payload.unit_id==7 and q[4].payload.shift_pressed==1)
            assert(q[5].source==4 and q[6].payload.btn_index==5)
            assert(q[7].source==11 and q[7].payload.mouse_y==0)
            assert(q[8].source=="P" and q[8].payload.world_pos_z==3)
            assert(q[9].source==0 and q[9].payload.is_left_mouse_down==false)
            local x,y=MouseModule.get_mouse_screen_pos("P")
            local a,b,c=MouseModule.get_mouse_world_pos("P")
            assert(x==0 and y==5 and a==1 and b==2 and c==3)
        "#
        ));
        if !legacy {
            assert!(vm.run(
                r#"
                EventSys.take_over_engine_event("MOUSE_POS",true)
                function replacement() return 17 end
                onUnitCreateEvent=replacement
                EventSys.take_over_engine_event(nil,false)
                assert(onUnitCreateEvent==replacement and onUserMousePosEvent==original_mouse)
                assert(onUnitDieEvent==nil and onCenterTopBtnClickEvent==nil)
                onUserMousePosEvent("P",{X=1,Y=2},{X=3,Y=4,Z=5})
                assert(getn(EventSys._queue.pending)==9)
                function exDisableMousePosEvent(p) assert(p=="P") end
                MouseModule.enable_mouse_pos_event("P",false)
                assert(MouseModule.mouse_pos_table.P==nil)
            "#
            ));
        }
    }
}

#[test]
fn queued_chat_upgrade_and_hotspot_events() {
    assert!(
        compile(
            r#"
        function receive(event: MapEvent): void {}
        EventSys.subscribe(EventSys_EventType.CHAT_MESSAGE, receive);
        EventSys.subscribe(EventSys_EventType.UPGRADE_COMPLETE, receive);
        EventSys.subscribe(EventSys_EventType.MISSION_HOTSPOT, receive);
        EventSys.watch_mission_hotspot("A", true);
        EventSys.take_over_engine_event(nil, true);
    "#
        )
        .is_ok()
    );
    let vm = library_vm(&library().unwrap());
    assert!(vm.run(r#"
        assert(EventHelper==nil)
        received={}
        function record(event) tinsert(received,event) end
        function original_chat() end
        onUserShortChatMsg=original_chat
        EventSys.subscribe("*",record)
        EventSys.take_over_engine_event(nil,true)
        onUserShortChatMsg("P","hello")
        onPlayerUpgradeCompleteEvent("P",12,7)
        function MissionHotSpotModule.is_active(id) return id~="B" end
        EventSys.watch_mission_hotspot("A",true)
        EventSys.watch_mission_hotspot("A",true)
        EventSys.watch_mission_hotspot("B",true)
        EventSys.watch_mission_hotspot("C",true)
        EventSys.watch_mission_hotspot("C",false)
        assert(getn(received)==0)
        EventSys.process_frame()
        assert(getn(received)==3)
        assert(received[1].event_type=="CHAT_MESSAGE" and received[1].payload.msg=="hello" and received[1].source=="P")
        assert(received[2].event_type=="UPGRADE_COMPLETE" and received[2].source==12 and received[2].payload.object_id==7)
        assert(received[3].event_type=="MISSION_HOTSPOT" and received[3].payload.hotspot_id=="A")
        EventSys.process_frame()
        assert(getn(received)==3)
        EventSys.take_over_engine_event(nil,false)
        assert(onUserShortChatMsg==original_chat and onPlayerUpgradeCompleteEvent==nil)
        function MissionHotSpotModule.is_active(id) return 1 end
        EventSys.process_frame()
        assert(getn(received)==3)
        EventSys.take_over_engine_event("MISSION_HOTSPOT",true)
        EventSys.process_frame()
        assert(getn(received)==4 and received[4].source=="B")
    "#));
}

fn library_vm(scripts: &[Script]) -> Vm {
    let vm = Vm::new();
    assert!(vm.run(include_str!("../tools/mock.lua")));
    for &(phase, path, bytes) in scripts {
        if phase == "once" {
            assert!(vm.run(std::str::from_utf8(bytes).unwrap()), "{path}");
        }
    }
    vm
}

#[test]
fn do_while_order_and_loop_control() {
    simulate(
        r#"
        let calls = 0;
        function again(): boolean { calls++; return true; }
        let i = 0;
        do {
            i++;
            if (i == 1) { continue; }
            break;
        } while (again());
        assert(i == 2 && calls == 1);
        do { i++; } while (false);
        assert(i == 3);
    "#,
        0,
    )
    .unwrap();
    assert!(compile("do { const k = 1; } while (k > 0);").is_err());
}

#[test]
fn players_protocol_and_power() {
    for (legacy, lib) in [(true, LEGACY_LIBRARY.to_vec()), (false, library().unwrap())] {
        let vm = library_vm(&lib);
        assert!(vm.run(
            r#"
            function EvaluateCondition(op,p,c,v)
                if op=="COMPARE_NUM_PLAYERS_IN_GAME" then return c==4 end
                if op=="PLAYER_HAS_PLAYER_TECH" then return c=="PlayerTech_Celestial" end
                if op=="PLAYER_EXCESS_POWER_COMPARE_VALUE" then
                    if c=="==" then return power==v end
                    if c=="~=" then return power~=v end
                    if c==">" then return power>v end
                    if c=="<" then return power<v end
                    if c==">=" then return power>=v end
                    if c=="<=" then return power<=v end
                end
                return false
            end
            assert(PlayerModule.get_player_cnt()==4)
            assert(PlayerModule.get_player_faction("P")==FactionEnum.CELESTIAL)
            function exPlayerTechUnlockBaseTechForPlayer(p) tech=p end
            function exPlayerTechChangeTechFaction(p,t) tech=tech.."/"..t end
            PlayerModule.set_player_protocol_tech_faction("P",FactionEnum.CELESTIAL)
            assert(tech=="P/PlayerTechStore_Neutral")
            function exPlayerGetProducePower(p) return 30 end
            function exPlayerGetConsumePower(p) return 75 end
            assert(PowerModule.get_player_power_excess("P")==-45)
            power=-385
            assert(PowerModule.__deprecated_get_player_power_excess("P")==power)
            power=715
            assert(PowerModule.__deprecated_get_player_power_excess("P",0)==power)
            power=50
            assert(PowerModule.__deprecated_get_player_power_excess("P")==power)
            function exPlayerGetFormationTeam(p,i) return {i},1 end
            function exPlayerGetSelectedObjectIds(p) return {7,8},2 end
            local team,n=PlayerModule.get_player_formation("P",4)
            assert(team[1]==4 and n==1)
            local ids,count=PlayerModule.get_player_selected_unit_ids("P")
            assert(ids[2]==8 and count==2)
            function exPlayerGetColor(p) return {0,255,0} end
            local color=PlayerModule.get_player_color("P")
            assert(color.r==0 and color.g==255 and color.b==0)
            function exEnableCooperateOperationWithPlayer(a,b) mode=a..b.."+" end
            function exDisableCooperateOperationWithPlayer(a,b) mode=a..b.."-" end
            PlayerModule.enable_cooperate_operation_with_other_player("A","B",true)
            assert(mode=="AB+")
            PlayerModule.enable_cooperate_operation_with_other_player("A","B",0)
            assert(mode=="AB-")
        "#
        ));
        if !legacy {
            assert!(vm.run(
                r#"
                mode=nil
                PlayerModule.enable_cooperate_operation_with_other_player("A","B",false)
                assert(mode=="AB-")
            "#
            ));
        }
    }
}

#[test]
fn refinery_and_passenger_creation() {
    for (legacy, lib) in [(true, LEGACY_LIBRARY.to_vec()), (false, library().unwrap())] {
        let vm = library_vm(&lib);
        assert!(vm.run(
            r#"
            assert(VectorUtil.norm({3,4})==5)
            assert(VectorUtil.dot({2,1},{3,-1})==5)
            assert(VectorUtil.point_distance({1,2},{4,6})==5)
            local normal=VectorUtil.cross3({1,0,0},{0,1,0})
            assert(normal[1]==0 and normal[2]==0 and normal[3]==1)
            assert(VectorUtil.angle_v2({0,0},{1,0})==0)
            assert(abs(VectorUtil.angle_v2({1,0},{0,1})+90)<0.01)
            serial=0
            function UnitHelper.get_unit_auto_name() serial=serial+1 return "unit"..serial end
            function UnitModule.create_and_name_unit_at_waypoint(name,thing,team,wp)
                last={name=name,thing=thing,team=team,wp=wp}
            end
            trace=""
            function UnitHelper.get_unit_from_name(name)
                assert(last.name==name)
                if last.thing=="missing" then return nil end
                function last:set_position_by_vec(v) self.pos=v end
                function last:rotate_by_euler(x,y,z) self.angle=z end
                function last:garrison_other_unit(parent) trace=trace..self.thing..parent.thing end
                function last:add_modifier(a,n) trace=trace..a[1]..n end
                function last:add_status(s) trace=trace..s end
                return last
            end
            ore={}
            function ore:get_position_vec() return {5,10,2} end
            function ore:get_direction_vec() return {0,1,0} end
        "#
        ));
        for (key, prefix) in [
            ("ALLIED", "Allied"),
            ("SOVIET", "Soviet"),
            ("JAPAN", "Japan"),
            ("CELESTIAL", "Celestial"),
        ] {
            assert!(
                vm.run(&format!(
                    r#"
                local r=UnitCreateHelper.create_refinery(ore,FactionEnum.{key},"P","wp")
                assert(r.thing=="{prefix}Refinery" and r.team=="P/teamP" and r.wp=="wp")
                assert(r.pos[1]==5 and r.pos[2]==190 and r.pos[3]==2)
                assert(abs(r.angle-270)<0.01)
            "#
                )),
                "{key} legacy={legacy}"
            );
        }
        assert!(vm.run(
            r#"
            UnitCreateHelper.create_unit_at_waypoint("n","t","T","wp",{"buff"},0,"ready")
            assert(trace=="buff0ready")
            trace=""
            local parent,children=UnitCreateHelper.create_unit_with_garrison("V",{"A","B"},"T","wp")
            assert(trace=="AVBV" and children[1].thing=="A" and children[2].thing=="B")
            assert(parent.thing=="V")
        "#
        ));
        if !legacy {
            assert!(vm.run(r#"
                LoggerModule.error=function(a,b) problem=b end
                local p,c=UnitCreateHelper.create_unit_with_garrison("V",{"A","missing","C"},"T","wp")
                assert(p.thing=="V" and getn(c)==1 and problem~=nil)
                assert(UnitCreateHelper.create_unit_at_waypoint("n","missing","T","wp",{"buff"})==nil)
            "#));
        }
    }
}

#[test]
fn color_palette_parity() {
    let vm = library_vm(LEGACY_LIBRARY);
    assert!(vm.run("palette=ColorEnum ColorEnum=nil ColorUtil=nil"));
    let bytes = library()
        .unwrap()
        .into_iter()
        .find(|s| s.1.ends_with("/ColorUtil.lua"))
        .unwrap()
        .2;
    assert!(vm.run(std::str::from_utf8(bytes).unwrap()));
    assert!(vm.run(
        r#"
        for key,old in palette do
            local c=ColorEnum[key]
            assert(c.r==old.r and c.g==old.g and c.b==old.b)
            assert(c.name==old.name and c.hex_value==old.hex_value and c.dec_value==old.dec_value)
            local copy=ColorUtil.get_color_from_hex(c.hex_value)
            assert(ColorUtil.is_color_equal(copy,c) and copy.name==old.name)
            assert(copy.r==old.r and copy.g==old.g and copy.b==old.b)
        end
        for key,c in ColorEnum do assert(palette[key]~=nil) end
        assert(ColorUtil.get_color_from_hex("invalid")==nil)
    "#
    ));
    simulate(
        r#"const red = ColorUtil.get_color_from_rgb(255,0,0); assert(red.name == "红色");"#,
        0,
    )
    .unwrap();
}

#[test]
fn typed_rest_and_nested_arrays() {
    simulate(
        r#"
        function sum(initial: number, ...values: number[]): number {
            let result = initial;
            for (const x of values) { result += x; }
            return result;
        }
        assert(sum(2) === 2 && sum(1,2,3,4) === 10);
        const a: Matrix = [[1,2,3],[4,5,6]];
        const b: number[][] = [[1,0],[0,1],[1,1]];
        const c = MatrixUtil.dot(a,b,[[1,0],[0,1]]);
        assert(c !== nil);
        if (c !== nil) {
            const r = c[1];
            assert(r !== nil && r[0] === 10 && r[1] === 11);
        }
        const v = MatrixUtil.dot_vector(a,[2,1,0]);
        assert(v !== nil && v[0] === 4 && v[1] === 13);
        function pair(): [number,boolean] { return [0,false]; }
        function maybe(): [number|nil,boolean|nil] { return pair(); }
        const [zero, flag] = maybe();
        assert(zero === 0 && flag === false);
    "#,
        0,
    )
    .unwrap();
    for src in [
        "MatrixUtil.dot([[1]], [[2]], [3]);",
        "const m: number[][] = [[1], [false]];",
        "function f(...args: number[]): void {} f(1,2,false);",
        "declare function host(...args: string[]): void; host(1);",
        "function f(...args: number): void {}",
        "function f(...args: number[], other: number): void {}",
        "function f(): [number|nil,boolean] {return [nil,true];} function g(): [number,boolean] {return f();}",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
}

#[test]
fn transforms_match_original_in_execution_order() {
    let vm = library_vm(LEGACY_LIBRARY);
    let sequence = r#"
        unit={matrix={1,0,0,11, 0,1,0,-7, 0,0,1,3}}
        writes={}
        function ObjectGetTransform(u) return u.matrix end
        function ObjectSetTransform(u,m)
            assert(getn(m)==12)
            u.matrix=m
            tinsert(writes,m)
        end
        function ObjectSetPosition(u,x,y,z) u.pos={x,y,z} end
        function ObjectGetPosition(u) return 1,2,0 end
        function ObjectGetPreviousPosition(u) return -1,0,3 end
        UnitPhysicsModule.set_position(unit,7,8,nil)
        assert(unit.pos[1]==7 and unit.pos[2]==8 and unit.pos[3]==nil)
        UnitPhysicsModule.set_position(unit,7,8,0)
        assert(unit.pos[3]==0)
        local x,y,z=UnitPhysicsModule.get_previous_position(unit)
        assert(x==-1 and y==0 and z==3)
        local m=UnitPhysicsModule.get_homogeneous_coordinates(unit)
        local copy=HomogeneousCoordinatesUtil.copy(m)
        local r=copy[1]
        assert(HomogeneousCoordinatesUtil.set_position_vec(copy,{8,0,9})==copy)
        assert(r[4]==8 and m[1][4]==11)
        local axes=HomogeneousCoordinatesUtil.get_transform_matrix_by_hc(m)
        local merged=HomogeneousCoordinatesUtil.merge(axes,{11,-7,3})
        assert(MatrixUtil.m_tostring(merged)==MatrixUtil.m_tostring(m))
        UnitPhysicsModule.translate(unit,{2,3,4})
        UnitPhysicsModule.rotate_by_euler(unit,0,0,90)
        UnitPhysicsModule.translate_relatively(unit,{5,0,0})
        assert(abs(unit.matrix[4]-13)<0.001 and abs(unit.matrix[8]-1)<0.001)
        UnitPhysicsModule.rotate_by_euler(unit,15,-30,45)
        UnitPhysicsModule.set_scale(unit,2)
        UnitPhysicsModule.set_mirror(unit,false,true,false)
        local a,b,c=UnitPhysicsModule.get_scale(unit)
        assert(abs(a-2)<0.001 and abs(b-2)<0.001 and abs(c-2)<0.001)
        direction=UnitPhysicsModule.get_direction_vec(unit)
        assert(getn(writes)==6)
        local t={{1,2},{3,4}}
        local sum=MatrixUtil.add(t,t,t)
        assert(sum[1][1]==3 and sum[2][2]==12)
        assert(MatrixUtil.dot(t)==t)
        assert(MatrixUtil.multiply(t,-2)[2][1]==-6)
        assert(MatrixUtil.unit_matrix(3)[3][3]==1)
    "#;
    assert!(vm.run(sequence), "legacy");
    assert!(vm.run("original=writes original_dir=direction"));
    for (phase, path, bytes) in library().unwrap() {
        if phase == "once" {
            assert!(vm.run(std::str::from_utf8(bytes).unwrap()), "{path}");
        }
    }
    assert!(vm.run(sequence), "migrated");
    assert!(vm.run(
        r#"
        for i=1,6 do
            for j=1,12 do assert(abs(writes[i][j]-original[i][j])<0.0001) end
        end
        for j=1,3 do assert(abs(direction[j]-original_dir[j])<0.0001) end
        LoggerModule.error=function(a,b) problem=b end
        assert(MatrixUtil.dot({{1,2}},{{1}})==nil and problem~=nil)
        assert(MatrixUtil.dot_vector({{1,2},{3}},{4,5})==nil)
        assert(MatrixUtil.add()==nil)
        UnitPhysicsModule.translate(unit,{1,2})
        assert(getn(writes)==6)
    "#
    ));
}

#[test]
fn missions_audio_and_ui_parity() {
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = library_vm(&lib);
        assert!(vm.run(r#"
            LoggerModule.error=function(a,b) problem=b end
            function ExecuteAction(op,a,b,c,d) last={op,a,b,c,d} end
            UIModule.enable_coop_command_panel(false)
            assert(last[1]=="SET_COOP_AI_COMMAND_UI_ENABLED" and last[2]==false)
            UIModule.enable_input(true)
            assert(last[1]=="ENABLE_INPUT")
            MissionModule.link_mission_objective("goal",false,MissionObjectiveCategoryEnum.PROTECT,"tank",nil)
            assert(last[1]=="LINK_MISSION_OBJECTIVE_TO_OBJECT_WITH_CATEGORY" and last[2]=="goal")
            assert(last[3]=="tank" and last[4]==false and last[5]=="Protect")
            MissionModule.link_mission_objective("goal",true,nil,nil,"wp")
            assert(last[1]=="LINK_MISSION_OBJECTIVE_TO_WAYPOINT" and last[3]=="wp" and last[4]==true)
            last=nil
            MissionModule.link_mission_objective("goal",true,nil,"tank","wp")
            assert(last==nil and problem~=nil)
            AudioModule.set_sound_volume(nil,0)
            assert(last[1]=="SOUND_SET_VOLUME" and last[2]==0)
            AudioModule.set_sound_volume("s",nil)
            assert(last[1]=="AUDIO_RESTORE_VOLUME_TYPE" and last[2]=="s")
            AudioModule.play_sound("s",nil,nil,"team")
            assert(last[1]=="PLAY_SOUND_EFFECT_AT_TEAM" and last[3]=="team")
            AudioModule.play_eva_sound("s",true,"sub",5)
            assert(last[1]=="PLAY_SOUND_AS_AI_COCOMMANDER_DIALOG_WITH_SUBTITLE" and last[4]==5)
            problem=nil last=nil
            AudioModule.play_sound("s","tank","wp",nil)
            assert(problem~=nil and last==nil)
            MsgBoxModule.show_msg_box_on_unit("tank","text",0,nil)
            assert(last[1]=="NAMED_SHOW_INFOBOX" and last[4]==0 and last[5]=="")
            function exInfoBoxTopCenterShowForPlayer(p,t,d) last={p,t,d} end
            MsgBoxModule.show_msg_caption("caption",2,"P")
            assert(last[1]=="P" and last[2]=="caption" and last[3]==2)
        "#));
        assert!(vm.run(r#"
            function exTextureCreateFromBase64(data,mode,mips)
                assert(data=="abc")
                return mode..mips
            end
            assert(TextureModule.create_from_base64("abc")=="DXT10")
            assert(TextureModule.create_from_base64("abc",TextureCompressionEnum.DXT5,true)=="DXT51")
            function exPackedTextureImageCreate(t)
                assert(t.Texture=="id" and t.CoordsX==0 and t.CoordsY==2 and t.Rotated==false)
                assert(t.DimensionsX==3 and t.DimensionsY==4 and t.TextureDimensionsX==5 and t.TextureDimensionsY==6)
                return 77
            end
            assert(TextureModule.create_packed_texture_image("id",0,2,3,4,5,6,false)==77)
        "#));
    }
}

#[test]
fn dialog_and_scoreboard_parity() {
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = library_vm(&lib);
        assert!(vm.run(r#"
            trace=""
            function exShowCustomBtnChoiceDialogForPlayer(p,id,title,a,b,c,d,e,f,g)
                assert(id==2 and title=="Q" and a=="yes" and b=="no" and c=="" and g=="")
                trace=trace..p
            end
            DialogModule.show_choice_dialog(DialogModule.get_auto_dialog_id(),"Q",{"yes","no"},{"B","A"})
            assert(trace=="BA" and DialogModule.get_auto_dialog_id()==3)
            function exShowLongTextDialog(id,t,a,b,c) trace=t..a..b..c end
            DialogModule.show_long_text_dialog(3,"hello",{"!"},nil)
            assert(trace=="hello!")
            cells={}
            function exScoreBoardSetTextForPlayer(p,text,r,c)
                assert(p=="P" and getn(cells)==(r-1)*3+c-1)
                tinsert(cells,text)
            end
            ScoreBoardModule.set_table_content({{"A",0,false},{"B"}},"P")
            assert(getn(cells)==21 and cells[1]=="A" and cells[2]=="0" and cells[3]=="false")
            assert(cells[4]=="B" and cells[5]=="" and cells[21]=="")
            cells={}
            ScoreBoardModule.clear({"P"})
            assert(getn(cells)==21)
            for i=1,21 do assert(cells[i]=="") end
        "#));
    }
}

#[test]
fn arrow_capture_and_scope() {
    simulate(
        r#"
        let delivered = 0;
        function listen(amount: number): void {
            let local = amount;
            EventSys.subscribe("wave", (event: MapEvent): void => {
                if (event.event_type == "wave") { delivered += local; }
            });
            local = 100;
        }
        listen(2);
        listen(5);
        EventSys.emit("wave", nil, nil);
        frame { assert(delivered == 7); }
    "#,
        2,
    )
    .unwrap();
    for (src, code) in [
        (
            "function f(x:number):void { const cb = () => { x++; }; }",
            "E245",
        ),
        ("while(false) { const cb = () => { break; }; }", "E232"),
        ("EventSys.subscribe(\"x\", (x:number) => {});", "E217"),
        (
            "SchedulerModule.delay_call((x:number) => {},2,nil);",
            "E217",
        ),
        ("const cb = () => { const nested = () => {}; };", "E245"),
    ] {
        assert_eq!(compile(src).unwrap_err()["code"], code, "{src}");
    }
}

#[test]
fn camera_and_top_controls_parity() {
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = library_vm(&lib);
        assert!(vm.run(
            r#"
            LoggerModule.error=function(a,b) problem=b end
            trace=""
            function exCameraAdjustPosForPlayer(p,x,y,z) trace=p..x..y..z end
            CameraModule.set_camera_pos_by_vec("P",{1,0,-2})
            assert(trace=="P10-2")
            function exCameraAdjustRotationBy(y) trace=trace.."Y"..y end
            function exCameraAdjustPitchBy(p) trace=trace.."P"..p end
            function exCameraAdjustRollBy(r) trace=trace.."R"..r end
            CameraModule.rotate_by_euler(nil,1,2,3)
            assert(trace=="P10-2Y1P2R3")
            function exCameraAdjustPitchForPlayer(p,v) trace=p..v end
            CameraModule.set_camera_rotation("A",nil,0,nil)
            assert(trace=="A0")
            CameraModule.set_camera_rotation(nil,nil,nil,nil)
            assert(problem~=nil)
            function ExecuteAction(op,a,b,c,d) last={op,a,b,c,d} end
            CameraModule.enable_camera_letter_mode(true,true)
            assert(last[1]=="CAMERA_LETTERBOX_BEGIN_WITH_RADAR")
            CameraModule.reset_camera("wp",0,1,2)
            assert(last[1]=="RESET_CAMERA" and last[2]=="wp" and last[3]==0 and last[5]==2)
            trace=""
            function exCenterTopBtnSetEnableForPlayer(p,i,v) trace=trace..p..i..v end
            TopButtonModule.set_button_enabled(6,false,{"A","B"})
            assert(trace=="A60B60")
            problem=nil
            TopButtonModule.set_button_enabled(7,true,"A")
            assert(problem~=nil and trace=="A60B60")
        "#
        ));
    }
}

#[test]
fn ui_events_use_queued_dispatch() {
    let vm = library_vm(&library().unwrap());
    assert!(vm.run(
        r#"
        assert(TopButtonModule.register_button_click_callback==nil)
        assert(DialogModule.register_dialog_click_listener==nil)
        received={}
        function record(event) tinsert(received,event.payload) end
        EventSys.subscribe("DIALOG_CHOICE_CLICK",record)
        EventSys.subscribe("TOP_BUTTON_CLICK",record)
        EventSys.take_over_engine_event("DIALOG_CHOICE_CLICK",true)
        EventSys.take_over_engine_event("TOP_BUTTON_CLICK",true)
        onUserBtnChoiceDialogEvent("P",1,4)
        onUserLongTextDialogEvent("P",3,5)
        onCenterTopBtnClickEvent("P",2,0)
        assert(getn(received)==0)
        EventSys.process_frame()
        assert(getn(received)==3)
        assert(received[1].dialog_id==4 and received[1].btn_index==1)
        assert(received[2].dialog_id==5 and received[2].btn_index==3)
        assert(received[3].player_name=="P" and received[3].button_index==2 and received[3].shift_pressed==nil)
    "#
    ));
}

#[test]
fn widget_ids_click_capture_and_visibility() {
    for (legacy, lib) in [(true, LEGACY_LIBRARY.to_vec()), (false, library().unwrap())] {
        let vm = library_vm(&lib);
        assert!(vm.run(r#"
            LoggerModule.error=function(a,b) problem=b end
            assert(CustomButtonModule.get_auto_button_id()==2 and CustomImageModule.get_auto_image_id()==3)
            function exCreateCustomButtonForPlayer(p,c)
                assert(p=="A" and c.Index==2 and c.Desc=="act" and c.GroupIndex==nil and c.Y==0)
                return 42
            end
            assert(CustomButtonModule.create(2,"texture","act",1,0,nil,"left","top","A")==42)
            function exCreateCustomImage(c)
                assert(c.Index==3 and c.SizeX==20 and c.SizeY==30 and c.GroupIndex==0)
                return 0,"bad image"
            end
            local id,err=CustomImageModule.create(3,"img",1,2,0,"L","T",20,30,nil)
            assert(id==0 and err=="bad image" and problem~=nil)
            function exCreateCustomText(c)
                assert(c.Index==2 and c.Color==ColorEnum.RED.dec_value and c.Content=="text")
            end
            assert(CustomTextModule.create_text(nil,"text",0,2,ColorEnum.RED,12,"L","T",nil)==2)
            function first(p,i,left) assert(p=="A" and i==2 and left==false) trace="first" end
            function second(p,i,left) assert(left==true) trace="second" end
            CustomButtonModule.register_click_event(first)
            local saved=onCustomBtnClickEvent
            CustomButtonModule.register_click_event(second)
            saved("A",2,0)
            assert(trace=="first")
            onCustomBtnClickEvent("A",2,1)
            assert(trace=="second")
            CustomButtonModule.register_click_event(nil)
            assert(onCustomBtnClickEvent==nil)
        "#));
        if !legacy {
            assert!(vm.run(r#"
                function exCustomTextUpdateVisibility(i,v) assert(i==2 and v==0) seen=1 end
                function exCustomTextUpdateVisibilityForPlayer(p,i,v) assert(p=="A" and i==2 and v==1) seen=seen+1 end
                CustomTextModule.update_visibility(2,false)
                CustomTextModule.update_visibility(2,true,"A")
                assert(seen==2)
                function exCreateCustomImageForPlayer(p,c) assert(p=="A" and c.TextureName==77) return 5,nil end
                local id,err=CustomImageModule.create(3,77,1,2,nil,"L","T",10,10,"A")
                assert(id==5 and err==nil)
            "#));
        }
    }
}

#[test]
fn archive_round_trip_and_reload_order() {
    let lib = library().unwrap();
    let vm = library_vm(&lib);
    assert!(vm.run(
        r#"
        LoggerModule.info=function() end
        LoggerModule.error=function(a,b) problem=b end
        counter=0
        function exEnableWBScript(name) enabled=enabled..name end
        enabled=""
        UnitHelper.__unit_auto_number=17
        ArchiveModule.set_auto_load_lua_files({"a","b"})
        ArchiveModule.set_save_data_callback(function() counter=counter+1 end)
        ArchiveModule.set_save_data_function(function() return false end)
        data={}
        ArchiveModule.allow_save(false)
        assert(OnSaveGame(data)==false and counter==1 and getn(data)==0)
        ArchiveModule.allow_save(true)
        assert(OnSaveGame(data)==true and counter==2 and data[2]=="false")
        SavedGameDataTable=data
        UnitHelper.__unit_auto_number=0
        mock_frame=42
    "#
    ));
    for &(phase, path, bytes) in &lib {
        if path.ends_with("/ArchiveModule.lua") || phase == "disabled" {
            assert!(vm.run(std::str::from_utf8(bytes).unwrap()), "{path}");
        }
    }
    assert!(vm.run(
        r#"
        assert(enabled=="LuaLibAutoLoadRunner.luaab")
        assert(ArchiveModule.get_last_load_data_frame_number()==42)
        assert(SavedGameDataTable==nil and UnitHelper.__unit_auto_number==17)
        assert(ArchiveModule.fetch_and_clean_saved_data()==false)
        assert(ArchiveModule.fetch_and_clean_saved_data()==nil)
        cycle={} cycle.self=cycle
        ArchiveModule.set_save_data_function(function() return cycle end)
        data={}
        assert(OnSaveGame(data)==false and getn(data)==0 and problem~=nil)
    "#
    ));
}

#[test]
fn save_literals_are_data_only() {
    let vm = library_vm(&library().unwrap());
    assert!(vm.run(
        r#"
        original={flag=false,inner={-2.5,0,true},["a\\b"]="a\n\t\r\"\\b"}
        text,ok,msg=SerializeUtil.serialize(original)
        assert(ok==1 and msg=="")
        decoded=SerializeUtil.deserialize(text)
        assert(decoded.flag==false and decoded.inner[1]==-2.5 and decoded.inner[3]==true)
        assert(decoded["a\\b"]==original["a\\b"])
        function unexpected() hit=true end
        assert(SerializeUtil.deserialize("unexpected()")==nil and hit==nil)
        assert(SerializeUtil.deserialize("{[1]=false} trailing")==nil)
        assert(SerializeUtil.deserialize("{[1]=true")==nil)
        assert(SerializeUtil.deserialize('{["old"]={[1]=0,[2]=false}}').old[2]==false)
    "#
    ));
}

#[test]
fn configuration_and_logging() {
    let vm = library_vm(&library().unwrap());
    assert!(vm.run(
        r#"
        function TextTranslate(key)
            if key=="MAP_CONFIG:flag" then return "false" end
            if key=="MAP_CONFIG:n" then return "42" end
            return key
        end
        function ExecuteAction(action,value) logged=value end
        assert(config==ConfigModule and logger==LoggerModule)
        assert(config.boolean("flag",true)==false and config.number("n")==42)
        assert(config.boolean("absent",false)==false)
        logged=nil
        logger.debug("test","ignored")
        assert(logged==nil)
        logger.info("test","ok")
        assert(logged=="<INFO><pos:test>ok")
    "#
    ));
}

#[test]
fn all_scripts_are_ported() {
    let status = library_status().unwrap();
    assert_eq!(status["ra3ts"], 116);
    assert_eq!(status["lua"], 0);
    let lib = library().unwrap();
    for (phase, count) in [("once", 112), ("frame", 3), ("disabled", 1)] {
        assert_eq!(lib.iter().filter(|entry| entry.0 == phase).count(), count);
    }
}

#[test]
fn rich_arrays_and_folds_follow_lua_indexing() {
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = library_vm(&lib);
        assert!(vm.run(
            r#"
            _ALERT=print
            a=TableHelper.new_rich_array()
            a:add(3):add(1):add(3):add(2)
            assert(a:size()==4 and a:index_of(3)==1 and a:contains(2))
            b=a:clone():sort(function(x,y) return x<y end):distinct():reverse()
            assert(b:to_string()=="[3,2,1,]" and a:get(2)==1)
            grouped=a:group_by(function(v,i) return mod(v,2) end)
            assert(grouped:get(1).key==1 and grouped:get(1).values:size()==3)
            assert(grouped:get(2).values:get(1)==2)
            mapped=b:map(function(v) return v*2 end):filter(function(v) return v>2 end)
            assert(mapped:to_string()=="[6,4,]")
            function digits(acc,v) return acc*10+v end
            assert(FP.fold_left(b:to_table(),digits,0)==321)
            assert(FP.fold_right(b:to_table(),digits,0)==123)
            assert(FP.reduce(b:to_table(),digits)==321)
            x,y,z=TableUtil.unpack(TableUtil.merge_array({false,0},{3}))
            assert(x==false and y==0 and z==3)
        "#
        ));
    }
}

#[test]
fn state_machine_callback_order() {
    for lib in [LEGACY_LIBRARY.to_vec(), library().unwrap()] {
        let vm = library_vm(&lib);
        assert!(vm.run(
            r#"
            LoggerModule.info=function() end
            sm=StateMachine.new()
            trace=""
            function enter(target,old) trace=trace..sm.state..target..old end
            function leave(target,old) trace=trace..sm.state..target..old end
            function act(arg) trace=trace..arg end
            sm:add_state("a",enter,leave)
            sm:add_state("b",enter,leave,{go=act})
            sm:set_state("a")
            sm:switch_state("b")
            sm:execute("go",{"!"})
            assert(trace=="ababba!")
        "#
        ));
    }
}

#[test]
fn helper_boundaries_and_optional_chat() {
    let vm = library_vm(&library().unwrap());
    assert!(vm.run(
        r#"
        function GetRandomNumber() return 0.99 end
        items={1,2,3}
        sampled=RandomHelper.choices(items,4)
        assert(getn(sampled)==3 and sampled[1]==3 and items[1]==1)
        assert(TableUtil.get_or_default({flag=false},"flag",true)==false)
        function ChatMsgModule.register_chat_listener(fn) listener=fn end
        function ChatMsgModule.print_on_chat(text) output=text end
        LoggerModule.info=function() end
        ChatLuaHelper.setup()
        listener("A","return 2+\\")
        listener("A","3")
        assert(output=="5")
    "#
    ));
}

#[test]
fn typed_arrows_and_invocation() {
    simulate(
        r#"
    type Transform = (v: number) => number;
    function apply(f: Transform, n: number): number { return f(n); }
    const double: Transform = (x: number) => x*2;
    const triple: Transform = x => x*3;
    assert(triple(3)==9 && apply((n)=>n+1,2)==3);
    const minus = (x: number): number => { return x-1; };
    const inc = (x: number) => { return x+1; };
    assert(apply(double,4)==8 && minus(2)==1 && inc(3)==4);
    "#,
        0,
    )
    .unwrap();
    for src in [
        "const f: (n:number)=>number = (n:number)=>true;",
        "const f=(n:number)=>n; f(false);",
        "const f=(n:number):number=>{if(n>0){return n;}};",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
}
#[test]
fn optional_and_dense() {
    simulate(
        r#"
    class Flag { on:boolean; constructor(){this.on=false;} test(n:number):boolean{return this.on;} }
    let count=0;
    function getFlag(ok:boolean): Flag|nil { count++; if(ok){return new Flag();} return nil; }
    function bump():number { count++; return count; }
    const a = getFlag(false)?.test(bump());
    assert(a===nil && count==1);
    assert(getFlag(true)?.test(bump())===false && count==3);
    const arr:number[]=[];
    arr[0]=3; arr[0]=4; arr[1]=5;
    assert(arr.length==2 && arr[0]==4 && arr[1]==5);
    let visits=0;
    function idx():number{visits++;return 0;}
    arr[idx()]+=6;arr[1]--;
    assert(visits==1 && arr[0]==10 && arr[1]==4);
    function safe(f: Flag|nil):boolean { if(f===nil){return false;} return f.on; }
    function asNumber(v:number|string):number {if(type(v)==="string"){return 0;}else{return v+1;}}
    assert(asNumber(4)==5 && !safe(nil));
    "#,
        0,
    )
    .unwrap();
    assert!(compile("const a=[1]; a[0]=false;").is_err());
    assert!(simulate("const a=[1]; a[3]=5;", 0).is_err());
}

#[test]
fn class_contracts_and_visibility() {
    simulate(
        r#"
    interface Named {readonly title:string; score(bonus:number):number;}
    class TeamScore implements Named {
        private static made:number = 0;
        public readonly title:string;
        private points:number;
        constructor(){this.title="A";this.points=3;TeamScore.made++;}
        private sum(n:number):number{return n+this.points;}
        public score(bonus:number):number{return this.sum(bonus);}
        static count():number{return TeamScore.made;}
    }
    function show(obj:Named):number{return obj.score(2);}
    const team=new TeamScore();
    assert(show(team)==5 && TeamScore.count()==1);
    "#,
        0,
    )
    .unwrap();
    for source in [
        "interface I {n:number;} class C implements I {constructor(){}}",
        "interface I {f():void;} class C implements I {constructor(){}}",
        "class C {private n:number;constructor(){this.n=1;}} const c=new C();print(c.n);",
        "class C {private static n:number=0;constructor(){}} C.n++;",
        "class C {constructor(){} private m():void{}} const c=new C();c.m();",
    ] {
        assert!(compile(source).is_err(), "{source}");
    }
}

#[test]
fn template_and_switch() {
    simulate(
        r#"
    let seen="";
    let calls=0;
    function nextKey(n:number):number{calls++;return n;}
    for(let i=0;i<4;i++){
        switch(nextKey(i)){
            case 0: seen += `a`; break;
            case 1: continue;
            default: seen += `D`;
            case 2: seen += `${i}`; break;
        }
        seen+="!";
    }
    assert(seen=="a!2!D3!" && calls==4);
    assert(`中文 ${1+2}:${false} ${`test ${0}`}`=="中文 3:false test 0");
    "#,
        0,
    )
    .unwrap();
    assert!(compile("switch(1){default: break; default: break;}").is_err());
    assert!(compile("const x=`bad;").is_err());
}

#[test]
fn modules_alias_and_isolate() {
    let dir = std::path::Path::new("target").join("alias-test");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, n) in [("a", 3), ("b", 5)] {
        std::fs::write(
            dir.join(format!("{name}.ts")),
            format!("const hidden={n}; export function read():number{{return hidden;}}"),
        )
        .unwrap();
    }
    let main = dir.join("main.ts");
    std::fs::write(
        &main,
        r#"import {read as a} from "./a"; import {read as b} from "./b";assert(a()==3 && b()==5);"#,
    )
    .unwrap();
    run_program(&compile_file(&main).unwrap(), 0).unwrap();
    std::fs::write(&main, r#"import "./a"; print(hidden);"#).unwrap();
    assert_eq!(compile_file(&main).unwrap_err()["code"], "E201");
}

#[test]
fn erased_generics() {
    let src = r#"
    type List<T> = T[];
    interface Pair<A,B> { left:A; right:B; }
    interface Readable<V>{get():V;}
    class Box<T> implements Readable<T> {
        private value:T;
        constructor(initial:T){this.value=initial;}
        get():T{return this.value;}
        set(item:T):void{this.value=item;}
    }
    function identity<T>(arg:T):T{return arg;}
    function first<T>(items:T[]):T|nil{return items[0];}
    function transform<T,U>(v:T, fn:(x:T)=>U):U{return fn(v);}
    const list:List<number>=[2,3];
    const pair: Pair<number,string>={left:identity(2),right:identity<string>("s")};
    const a:Box<number>=new Box<number>(pair.left);
    const b=new Box<string>(pair.right);
    const readable:Readable<number>=a;
    a.set(7); assert(readable.get()==7);
    assert(a.get()==7 && b.get()=="s" && first(list)==2);
    assert(transform<number,string>(2,(n:number)=>tostring(n))=="2");
    const label:string=transform(2,n=>tostring(n));
    assert(label=="2");
    const selected:number[]=FP.filter(list,n=>n>2);
    const mapped:string[]=FP.map(selected,n=>tostring(n));
    assert(mapped.length==1 && mapped[0]=="3");
    "#;
    assert_eq!(compile(src).unwrap().init.matches("newtag()").count(), 1);
    simulate(src, 0).unwrap();
    for invalid in [
        "a.set(false);",
        "const bad:number=b.get();",
        "identity<number>(false);",
        "a.value=2;",
        "const x:Pair<string,number>={left:1,right:2};",
    ] {
        assert!(compile(&format!("{src}{invalid}")).is_err(), "{invalid}");
    }
}

#[test]
fn narrowing_and_optional_chains_preserve_effects() {
    simulate(
        r#"
    interface Inner {flag:boolean;}
    interface Outer {items?:Inner[];}
    const obj:Outer={};
    let calls=0;
    function index():number{calls++;return 0;}
    function flag(v:Outer|nil):boolean|nil{return v?.items?.[index()]?.flag;}
    assert(flag(nil)===nil && flag(obj)===nil && calls==0);
    const inner:Inner={flag:false};
    obj.items=[inner];
    assert(flag(obj)===false && calls==1);
    function numeric(x:unknown):number{if(type(x)!=="number"){return 0;}return x+1;}
    function test(x:number|nil):number{return x===nil?0:x+1;}
    assert(numeric(true)==0 && numeric(4)==5 && test(4)==5 && test(nil)==0);
    "#,
        0,
    )
    .unwrap();
    for src in [
        "const a=[1];a[1]=nil;",
        "const a=[1];a[true]=1;",
        "const a=[1];a[0]+=false;",
        "FP.filter([1],(x:number)=>x);",
        "FP.map([1],(x:string)=>x);",
        "const f:(x:number)=>number=(x:boolean)=>3;",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
}

#[test]
fn module_diagnostics_recover_original_spans() {
    let dir = std::path::Path::new("target").join("span-test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("data.ts"), "export let count=5;").unwrap();
    let path = dir.join("main.ts");
    let source = r#"import { count as veryLongCounterName } from "./data";
print(veryLongCounterName); const broken:string = veryLongCounterName;"#;
    std::fs::write(&path, source).unwrap();
    let error = compile_file(&path).unwrap_err();
    assert_eq!(error["line"], 2);
    assert_eq!(error["start"], source.rfind("veryLongCounterName").unwrap());
    assert_eq!(error["end"], source.len() - 1);
    assert_eq!(error["found"], "veryLongCounterName");
    assert_eq!(
        error["column"],
        source
            .lines()
            .last()
            .unwrap()
            .rfind("veryLongCounterName")
            .unwrap()
            + 1
    );
    std::fs::write(&path, r#"import {count as n} from "./data";n++;"#).unwrap();
    assert_eq!(compile_file(&path).unwrap_err()["code"], "E254");
}

#[test]
fn switch_labels_are_lazy_and_loop_control_is_scoped() {
    simulate(
        r#"
    let count=0;
    function key():number {count++;return 2;}
    function label(x:number):string {
        switch(x){
            case 1: return "one";
            case key():return "two";
            default:return "unknown";
        }
    }
    assert(label(1)=="one" && count==0);
    assert(label(3)=="unknown" && count==1);
    let total=0;
    for(let i=0;i<3;i++){
        switch(i){
            case 0: {switch(i){case 0:continue;}} break;
            case 1: while(true){break;} break;
        }
        total++;
    }
    assert(total==2);
    "#,
        0,
    )
    .unwrap();
}

#[test]
fn module_members_do_not_alias_lexical_names() {
    let dir = std::path::Path::new("target").join("member-test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("unit.ts"),
        r#"
    const level=3;
    export class Rank {
        constructor(){}
        level():number{return level;}
    }
    "#,
    )
    .unwrap();
    let main = dir.join("main.ts");
    std::fs::write(&main,r#"import {Rank as LocalRank} from "./unit"; const level=7; const r=new LocalRank();assert(r.level()==3 && level==7);"#).unwrap();
    run_program(&compile_file(main).unwrap(), 0).unwrap();
}

#[test]
fn open_resource_names() {
    let p = compile(r#"
        const mod: string = "ModTank";
        const kind: ThingEnum = mod;
        const kinds: ThingEnum[] = ["ModTank", "ModPlane"];
        FilterHelper.new_filter_builder().add_include_things([ThingEnum.SovietMiner, mod]).add_exclude_things(kinds).build();
        UIModule.show_unit_intro(kind);
        UIModule.show_unit_intro("ModTank");
        UIModule.show_unit_intro(mod);
    "#).unwrap();
    assert!(p.init.contains("\"ModTank\""));
    for bad in [
        "UIModule.show_unit_intro(4);",
        "let x: StanceEnum = \"guard\";",
        "let c: ColorEnum = \"red\";",
        "enum LocalEnum { A=\"a\" } let x:LocalEnum=\"other\";",
        "UIModule.show_unit_intro(FactionEnum.ALLIED);",
    ] {
        assert!(compile(bad).is_err(), "{bad}");
    }
    assert_eq!(
        compile("print(ThingEnum.Missing);").unwrap_err()["code"],
        "E201"
    );
}

#[test]
fn selective_library() {
    let select = |src: &str| library_for(&compile(src).unwrap()).unwrap();
    assert!(select(r#"print("ThingEnum SchedulerModule");"#).is_empty());
    let one = select("frame {print(ThingEnum.SovietMiner);}");
    assert!(one.is_empty());
    let one = select("let k=\"SovietMiner\";print(ThingEnum[k]);");
    assert_eq!(one[0].1, "lib/enums/ThingEnum.lua");
    let custom = select(r#"UIModule.show_unit_intro("ModTank");"#);
    assert!(custom.iter().any(|m| m.1.ends_with("/UIModule.lua")));
    assert!(!custom.iter().any(|m| m.1.ends_with("/ThingEnum.lua")));
    let unit = select("const u=UnitHelper.get_unit_from_id(7); if(u!==nil){u.hunt();}");
    assert!(unit.iter().any(|m| m.1.ends_with("/Unit_attack_part.lua")));
    assert!(
        !unit
            .iter()
            .any(|m| m.1.ends_with("/Team_attack_part.lua") || m.1.ends_with("/Unit_ui_part.lua"))
    );
    let events = select(include_str!("../examples/events.ts"));
    for runner in ["SchedulerModuleRunner.lua", "EventSysRunner.lua"] {
        assert!(
            events
                .iter()
                .any(|m| m.0 == "frame" && m.1.ends_with(runner))
        );
    }
    let scripts = select("ArchiveModule.disable_save_feature();");
    assert!(
        scripts
            .iter()
            .any(|m| m.0 == "disabled" && m.1.ends_with("LuaLibAutoLoadRunner.lua"))
    );
    let loader = &scripts.last().unwrap().2;
    assert!(loader.contains("\"_meta.lua\""));
    assert!(!loader.contains("\"MusicEnum.lua\""));
    for (_, path, _) in scripts.iter().filter(|m| m.0 == "once") {
        assert!(loader.contains(&format!("\"{}\"", path.rsplit('/').next().unwrap())));
    }
}

#[test]
fn enum_optimizer_literals_and_folding() {
    let p = compile(
        r#"enum Stage { Zero=0, Other=1, Alias=0 }
 print(Stage.Zero==Stage.Alias); print(Stage.Other===Stage.Zero);
 print(UnitOutlineTypeEnum.YELLOW);print(StanceEnum.GUARD);
 print(ThingEnum["SovietMiner"]); "#,
    )
    .unwrap();
    assert!(!p.init.contains("Stage ="));
    for expected in [
        "print(true)",
        "print(false)",
        r#"print("SELECTED")"#,
        "print(0)",
        r#"print("SovietMiner")"#,
    ] {
        assert!(p.init.contains(expected), "{}", p.init);
    }
    assert_eq!(p.enum_stats.folded, 2);
    assert_eq!(p.enum_stats.tables, 1);
    assert!(library_for(&p).unwrap().is_empty());
    assert!(compile("enum A{X=0} enum B{X=0} let a:A=B.X;").is_err());
}
#[test]
fn enum_optimizer_dynamic_and_objects() {
    let src = r#"enum Stage { Ready=0, End=1 }
 let k="Ready"; assert(Stage[k]==Stage.Ready); assert(Stage["missing"]==nil);"#;
    let p = compile(src).unwrap();
    assert!(p.init.contains("Stage = {"));
    simulate(src, 0).unwrap();
    let p = compile("enum Stage{Ready=0} for(const k in Stage){print(k);}").unwrap();
    assert!(p.init.contains("Stage = {"));
    let p=compile(r#"let key="SovietMiner";print(ThingEnum[key]); print(ThingEnum.SovietMiner);print(ColorEnum.RED);"#).unwrap();
    assert!(p.init.contains("ColorEnum.RED"));
    assert_eq!(p.warnings[0]["code"], "W201");
    assert!(
        library_for(&p)
            .unwrap()
            .iter()
            .any(|m| m.1.ends_with("/ThingEnum.lua"))
    );
}

#[test]
fn optimized_enum_stats_match_actual_declarations() {
    for m in MIGRATIONS {
        if !m.2.contains("enum ") {
            continue;
        }
        let program = compile_source(m.2, Some(m.1)).unwrap();
        for (name, def) in program.enum_defs {
            assert_eq!(enum_opt::declaration_size(&name), def.len(), "{name}");
        }
    }
}
