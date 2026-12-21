use super::*;

fn rejects(src: &str, code: &str) -> Value {
    let e = compile(src).unwrap_err();
    assert_eq!(e["code"], code, "{src}: {e}");
    e
}
#[test]
fn verified_mission() {
    let p = compile_file("examples/proofs.ts").unwrap();
    assert!(p.checks.iter().any(|v| v["name"] == "rewardSafety"));
    assert_eq!(
        p.checks.iter().filter(|v| v["model"] == "Mission").count(),
        3
    );
    assert!(!p.init.contains("rewardSafety") && !p.init.contains("gameFinished"));
    run_program(&p, 2).unwrap();
}
#[test]
fn numeric_counterexamples() {
    let e = rejects(
        "prove bad(n:int) requires n>=0; requires n<=10; {return n<10;}",
        "E303",
    );
    assert!(
        e["counterexample"]["values"]
            .as_str()
            .unwrap()
            .contains("10")
    );
    rejects(
        "prove voidCase(n:int) requires n>0; requires n<0; {return false;}",
        "E311",
    );
    rejects("prove overflow(n:int){return n+1>n;}", "E318");
    rejects(
        "function damage(n:number):number requires n>=0; ensures result>=0; {return -n;}",
        "E314",
    );
    rejects(
        "prove fp(x:number) requires x===9007199254740991; {return x+2 > x+1;}",
        "E303",
    );
    rejects(
        "function bad(x:int):int {return GetRandomNumber();}",
        "E312",
    );
}
#[test]
fn callers_and_guards() {
    let def = "function nonnegative(i:int):int requires i>=0; ensures result==i; {return i;}";
    rejects(&format!("{def} nonnegative(-1);"), "E313");
    rejects(
        &format!("{def} function use(i:int):int{{return nonnegative(i);}}"),
        "E313",
    );
    let safe = format!(
        "{def} function use(i:int):int requires i>=0; ensures result==i; {{return nonnegative(i);}} assert(use(8)==8);"
    );
    simulate(&safe, 0).unwrap();
    assert!(simulate(&format!("{def} let x=-1;nonnegative(x);"), 0).is_err());
    assert!(simulate(&format!("{def} let x=1.5;nonnegative(x);"), 0).is_err());
}
#[test]
fn numerical_safety() {
    rejects("const x=1/0;", "E315");
    rejects("function f(i:int):number{return 3/i;}", "E315");
    rejects("function f(a:int[],i:int):int{return a[i];}", "E316");
    rejects("function f(i:int|nil):int{return i;}", "E317");
    simulate(
        "function f(i:int|nil):int{if(i===nil){return 0;}return i;} assert(f(nil)==0 && f(4)==4);",
        0,
    )
    .unwrap();
}
#[test]
fn class_invariant_failures() {
    rejects(
        "class C{private n:int;invariant this.n>=0;constructor(){this.n=-1;}}",
        "E320",
    );
    rejects(
        "class C{private n:int;invariant this.n>=0;constructor(){this.n=0;} spend():void{this.n--;}}",
        "E320",
    );
    rejects(
        "class C{n:int;invariant this.n>=0;constructor(){this.n=0;}}",
        "E312",
    );
}
#[test]
fn induction_and_ranking() {
    simulate("let i=0;while(i<100) invariant i>=0; invariant i<=100; decreases 100-i; {i++;} assert(i==100);",0).unwrap();
    rejects(
        "let i=0;while(i<2) invariant i>0; decreases 2-i; {i++;}",
        "E321",
    );
    rejects(
        "let i=0;while(i<2) invariant i>=0 && i<=2; decreases 2-i; {i+=2;}",
        "E322",
    );
    rejects(
        "let i=0;while(i<2) invariant i>=0; decreases 2-i; {i+=0;}",
        "E323",
    );
    rejects(
        "let i=0;while(i<2) invariant i>=0; decreases i-1; {i++;}",
        "E323",
    );
}
#[test]
fn library_assumptions() {
    rejects("TopButtonModule.set_button_enabled(7, true);", "E319");
    rejects("SchedulerModule.delay_call(()=>{}, 0, nil);", "E319");
    rejects(
        "function f(slot:int):void {TopButtonModule.set_button_enabled(slot,true);}",
        "E319",
    );
    let p=compile("function f(slot:int):void requires slot>=1 && slot<=6; {TopButtonModule.set_button_enabled(slot,true);} function tick():int ensures result>=0; {return GetFrame();}").unwrap();
    assert!(p.checks.iter().any(|v| {
        v["assumptions"][0]
            .as_str()
            .is_some_and(|s| s.contains("GetFrame"))
    }));
}
#[test]
fn temporal_lassos() {
    let e = rejects(
        "model M {state A initial;state B;state C;transition A->B;transition B->C;transition B->B;prove eventually {A implies C;}}",
        "E331",
    );
    assert_eq!(e["trace"], json!(["A", "B", "B"]));
    let e = rejects(
        "model M {state A initial;state B;transition A->B;prove always {!B;}}",
        "E331",
    );
    assert_eq!(e["trace"], json!(["A", "B"]));
    rejects(
        "model M {state A initial;state B;prove next {A implies B;}}",
        "E331",
    );
    rejects(
        "model M {state A initial;state B;prove eventually {B implies A;}}",
        "E332",
    );
    rejects("model M {state A initial;prove always {missing;}}", "E330");
    let p = compile("model M {state A initial;state B;prove always {!B;} prove eventually {A;} }")
        .unwrap();
    assert_eq!(p.checks[0]["reachable"], 1);
    assert!(p.init.is_empty());
}

#[test]
fn verified_array_write_and_literal_bounds() {
    let f = "function put(a:int[],i:int,v:int):void requires i>=0 && i<a.length; ensures a[i]==v; {a[i]=v;}";
    simulate(&format!("{f} const a=[0,1];put(a,1,8);assert(a[1]==8);"), 0).unwrap();
    rejects(&format!("{f} put([1,2],2,9);"), "E313");
    rejects("function write(a:int[],i:int):void{a[i]=4;}", "E316");
}
#[test]
fn old_values_and_short_circuit() {
    let src =
        "function inc(x:int):int requires x>=0 && x<100; ensures result==old(x)+1; {x++;return x;}";
    simulate(&format!("{src} assert(inc(4)==5);"), 0).unwrap();
    rejects(&src.replace("old(x)+1", "old(x)+2"), "E314");
    compile("prove guarded(n:int){return n===0 || 10%n===10%n;}").unwrap();
}

#[test]
fn transition_refinement() {
    let src = "function step(s:int):int requires s>=0 && s<=1; {return 1;} model Match implements step {state Ready initial; state Done; transition Ready -> Done; prove eventually {Ready implies Done;} }";
    let p = crate::compile(src).unwrap();
    assert!(p.checks.iter().any(|v| v["implementation"] == "step"));
    assert_eq!(
        crate::compile(&src.replace("return 1", "return 0")).unwrap_err()["code"],
        "E333"
    );
    assert!(crate::compile(&src.replace("implements step", "implements absent")).is_err());
}
