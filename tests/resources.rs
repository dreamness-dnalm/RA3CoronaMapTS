use corona::context::{CompilerSession, ProjectContext};
use serde_json::{Value, json};
use std::{fs, process::Command};

fn snapshot() -> Value {
    json!({"schemaVersion":1,"snapshot":{"mapId":"demo","revision":1},
    "resourceFacts":{"environmentHash":"mod-A","things":{"Tank":true,"Gone":false,"Unknown":null}}})
}
fn session(v: Value) -> CompilerSession {
    CompilerSession::new(ProjectContext::from_json(v).unwrap())
}

#[test]
fn protocol_and_signatures() {
    let out = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
        .args(["capabilities", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        v,
        json!({"version":env!("CARGO_PKG_VERSION"),"evidenceSchemaVersions":[1],"contextSchemaVersions":[1],"resourceSchemaVersions":[1],"resourceProvider":{"protocolVersion":1,"fields":["instanceId","maxHealth","initialHealth","kindOf","buildCost","buildTime","speed","portrait","displayName","energyProduction","weaponDamage","weaponRange","weaponCooldownFrames","armorMultiplier"]},"features":{"evidence":true,"agent":true,"agentVerify":true,"agentVerifyMapIr":true,"agentReferences":true,"agentWorkflow":true,"agentSummary":true,"lint":true,"resource":true,"recipe":true,"projectContext":true,"mapFacts":true,"checkBuild":true,"clean":true,"dependencies":true,"resourceFacts":true,"sourceMap":true,"logs":true,"diagnose":true,"offlineLuaLogs":true,"observations":true,"debugBuild":true,"apiEffects":true,"strictEnsures":true,"bundledVm":true,"vmSupport":true,"toolVersions":true}})
    );
    for row in include_str!("../stdlib/resources.txt").lines() {
        let f: Vec<_> = row.split_whitespace().collect();
        let d = corona::inspect::describe(f[0]).unwrap();
        assert!(
            d["resourceParameters"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["index"] == f[1].parse::<usize>().unwrap() && r["enum"] == f[2]),
            "{row}"
        );
    }
}
#[test]
fn tri_state_and_provenance() {
    let mut d = snapshot();
    let s = session(d.clone());
    s.compile(r#"prove absent(){return !MapFacts.hasThing("Gone") && MapFacts.hasThing("Tank");}"#)
        .unwrap();
    for id in ["Unknown", "Omitted"] {
        assert_eq!(
            s.compile(&format!(
                r#"prove absent(){{return !MapFacts.hasThing("{id}");}}"#
            ))
            .unwrap_err()["code"],
            "CTX201"
        );
    }
    d["resourceFacts"]["environmentHash"] = json!("mod-B");
    assert_ne!(
        s.provenance()["modSha256"],
        session(d.clone()).provenance()["modSha256"]
    );
    d["resourceFacts"]["things"]["Tank"] = json!(1);
    assert!(ProjectContext::from_json(d).is_err());
    for source in [
        r#"const kinds: ThingEnum[] = ["Tank","Gone"];"#,
        r#"let x: ThingEnum = "Tank"; x = "Gone";"#,
        r#"const x: ThingEnum[] = ["Tank"]; x[0] = "Gone";"#,
    ] {
        assert_eq!(s.compile(source).unwrap_err()["value"], "Gone");
    }
}
#[test]
fn scan_before_proof_and_locate_imports() {
    let dir = std::env::temp_dir().join(format!("ra3ts-resources-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("lib.ts"),
        r#"export const tank = "Tank";
const alias = tank;
const group = [alias,"Gone"];
FilterHelper.new_filter_builder().add_include_things(group).build();
"#,
    )
    .unwrap();
    fs::write(
        dir.join("main.ts"),
        r#"import { tank as imported } from "./lib";
UIModule.show_unit_intro(imported);
prove absence(){return !MapFacts.hasThing("Other");}
let id = "runtime";
UIModule.show_unit_intro(id);
print(ThingEnum["SovietMiner"]);"#,
    )
    .unwrap();
    fs::write(
        dir.join("ra3ts.json"),
        r#"{"schemaVersion":1,"entry":"main.ts"}"#,
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ra3ts"))
        .current_dir(&dir)
        .args(["dependencies", "--project", "ra3ts.json", "--json"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let r: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        r["things"],
        json!(["Gone", "Other", "SovietMiner", "Tank"]),
        "{r}"
    );
    assert_eq!(r["unresolved"].as_array().unwrap().len(), 1, "{r}");
    assert_eq!(r["unresolved"][0]["line"], 5);
    let mut d = snapshot();
    d["resourceFacts"]["things"]["Other"] = json!(false);
    let e = session(d).compile_file(dir.join("main.ts")).unwrap_err();
    assert_eq!(e["value"], "Gone", "{e}");
    assert_eq!(e["line"], 4);
    assert!(e["file"].as_str().unwrap().ends_with("lib.ts"));
    fs::remove_dir_all(dir).unwrap();
}
