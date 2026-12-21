# RA3 Corona Map TS

ra3ts 是面向日冕地图的静态类型脚本方言。Rust 编译器输出 RA3 Lua 4 源码。离线解释器在 Lua 4.0.1 上实现独立的 boolean 类型，按地图脚本顺序执行标准库、初始化代码和每帧代码。

## 安装和运行

Windows x64 用户可从 [GitHub Releases](https://github.com/dreamness-dnalm/RA3CoronaMapTS/releases) 下载 ZIP，解压后在该目录打开 PowerShell。

```powershell
.\ra3ts.exe --version
.\ra3ts.exe check examples/proofs.ts
.\ra3ts.exe run examples/mission/main.ts 5
```

从源码构建需要 Rust stable、Cargo 和 C 编译器。Windows 可使用 MSVC 和 Windows SDK。无需单独安装 Lua。

```powershell
cargo install --path . --locked
ra3ts check examples/counter.ts
ra3ts run examples/events.ts 5
ra3ts build examples/project/main.ts target/demo
ra3ts api Unit:is_alive
ra3ts run examples/state.ts 1
ra3ts run examples/mission/main.ts 5
ra3ts stdlib
```

check 检查类型、执行 prove 并校验 Lua 语法。run 默认执行一帧，指定 0 只做初始化。build 覆盖输出目录中的同名文件。按 manifest.json 的数组顺序导入独立脚本，保留文件名、enabled、runOnce 和 interval 配置。以清单为准，避免导入之前构建残留的文件。超级地编还没有接入该清单。

## 示例

| 文件 | 演示内容 |
|---|---|
| [counter.ts](examples/counter.ts) | 计数器、布尔证明、每帧更新 |
| [units.ts](examples/units.ts) | Unit 判空、方法调用、FilterBuilder 链式构建 |
| [filter.ts](examples/filter.ts) | 区域过滤、双返回值、数组与遍历 |
| [waves.ts](examples/waves.ts) | 轻量类、只读字段、两个独立实例 |
| [events.ts](examples/events.ts) | 订阅、延迟派发、取消订阅和调度器 |
| [project/main.ts](examples/project/main.ts) | 多文件导入、依赖去重和跨帧状态 |

示例中的 guard 是离线测试单位。真实地图须创建相应单位、计数器和文本资源。离线环境会加载整份脚本清单，但 [游戏模拟接口](tools/mock.lua) 只覆盖部分游戏行为。未模拟的函数可能在执行时失败。游戏版本、存档恢复和多人同步仍需要实机验证。

详见 [语法对照表](SYNTAX.md)、[设计文档](DESIGN.md) 和 [迁移说明](stdlib/README.md)。

## 形式化验证（v0.1.1）

[证明示例](examples/proofs.ts) 包含数值命题、函数契约、类不变量、循环归纳和有限状态模型。详见 [验证指南](VERIFICATION.md)。Windows x64 发布包已附带 Z3，解压后请将 z3.exe 与 ra3ts.exe 放在同一目录。数值验证和完整测试套件需要 Z3，运行已编译的地图无需安装求解器。

```powershell
python -m pip install --user z3-solver
cargo run --locked -- check examples/proofs.ts
```

## 开发

```powershell
cargo test --locked
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

仅在更新上游库接口后执行 `python tools/import.py`，需要 Python 3.10 以上。它会重建原生声明、字段、接口、枚举索引和部署顺序。请检查生成的差异。

上游 [Ra3CoronaMapLuaLib 1.5.2](https://github.com/dreamness-dnalm/Ra3CoronaMapLuaLib/tree/e118b1c2b32438023818c71c2f731f26f585112f) 遵循 [MIT 许可](stdlib/LICENSE)。[Lua 4.0.1](https://www.lua.org/ftp/lua-4.0.1.tar.gz) 修改版见 [版权声明](vendor/lua/COPYRIGHT)。
