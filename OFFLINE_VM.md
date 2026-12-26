# 超级地编离线工具与 RA3VM 验收

只运行用户明确选择的可信工具、脚本和场景。VM 和编译器均有本机进程权限。地图配置不能指定工具路径。编辑器预览 MapIR 时不需要启动本流程。

## 运行示例

在仓库根目录运行，或在随包 Skill 的 references 目录运行。将 $ts 指向可信发行目录内的 ra3ts.exe。

```powershell
& $ts capabilities --json
& $ts run examples/vm/main.ts 3
& $ts run examples/vm/main.ts --engine ra3vm --frames 3
& $ts agent validate examples/vm/main.ts --bundled-vm --scenario examples/vm/scenario.json --json
```

默认 run 和 agent validate 仍用内置模拟。features.bundledVm 为 true 才可选同目录 VM。run 也接受 --engine builtin；选 ra3vm 时，位置帧数、--frames 和 --scenario 三选一，默认 1 帧。agent validate --bundled-vm 可带 --frames 或 --scenario。场景自带帧数。示例在第 0、2、3 帧验证玩家资金依次为 500、525、525。

若旧版仅有显式外部接口，继续用 `agent validate FILE --ra3vm EXE --scenario FILE --json`。显式路径只能由调用者传递。旧 VM 没有 support 时报告 unavailable，保留实际执行结果。同目录模式要求 support v1。两个入口都只将临时构建交给 `ra3vm simulate MANIFEST SCENARIO`，不会调用 VM 的 run 或 serve。

run 外部模式直接输出报告，agent 报告位于 simulation。失败 JSON 在 stderr，ra3ts 返回 1。exitCode 保留 VM 原码，0 需要成功摘要，1 为执行或断言错误，2 为输入或环境错误，3 为未模拟。events 保留 [RA3TS] 行的 JSON。coverage 自动查询 support --json，仅静态扫描 main/*.lua 对原生函数、ExecuteAction 与 EvaluateCondition 的直接调用。known 表示能力表列出，unknown 表示未列出，dynamic 表示无法确定参数。后两类即使分支未执行也阻止通过。间接调用及标准库内部依赖依靠 VM 运行诊断，不能推断全路径覆盖。assertions.status 为 none 表示没有场景断言，unverified 不计通过。runtime 始终需实机核实。

## 版本与信任

在由 --project 或工作目录发现的 ra3ts.json 中可加入 `"toolVersions":{"ra3ts":"0.2.5","ra3vm":"0.1.0"}`，按实际版本填写，可只锁一个。编译器读取工程时精确核对自身版本，外部模拟时再核对 VM。发行目录 tools.lock.json 记录版本及文件 SHA-256，运行时校验编译器、VM 和外置 Lua。无清单的开发目录只查当前编译器同目录，锁定 VM 时要求其 --version 可验证，显式 --ra3vm 同样遵守工程版本。冲突直接失败。不可把地图目录当成发行目录。清单本身需由可信渠道提供摘要。

## Windows 离线打包

在源码根目录使用 Python 3.11+，输入由发行者核实，版本与源码对应。先 cargo build --locked --release。下列变量均由打包方指定。

```powershell
python tools/package_ra3.py --staging $stage --ra3ts target/release/ra3ts.exe --ra3vm $vm --vm-license $vmLicense --vm-lua-copyright "$vmRoot/vendor/lua/COPYRIGHT" --z3 $z3 --z3-license $z3License
python tools/package_ra3.py --staging $stage --verify --manifest-sha256 $trustedDigest
```

输出到新目录 staging/tools/ra3，已有目录拒绝覆盖。包含编译器、VM、Z3、许可证、Skill、示例、support.json 和 tools.lock.json。探测编译器能力、Z3 版本、VM 能力并在隔离 PATH 下执行三条断言。默认要求内嵌 Lua，旧版另传 --lua4 指定兼容 Lua 4.0.1。没有 --version 的旧 VM 须同时提供 --legacy-vm-version 与可信构建记录的 --legacy-vm-sha256。缺 VM 授权文件时只能用 --internal-test 生成 redistributable=false 的本地测试包，禁止分发。发行方还须核对实际授权、源码提供义务和签名。

licenses 下的 Lua.txt 和 RA3VM-Lua.txt 分别保留两个项目的 Lua 版权全文，Lua-modifications.txt 说明修改版来源。保存输出 sha256 到独立可信渠道。--verify 仅核对磁盘文件，不运行程序；省略摘要时仅验证内部一致性。请在部署前校验完整目录，包括 Z3 和文档。
本地回归可设置 `$env:RA3_STAGE=$stage` 后运行 `python tools/test_package_ra3.py`。测试将可信包复制到临时目录，检查版本冲突、动态调用、文件篡改和缺少授权文件等路径。

