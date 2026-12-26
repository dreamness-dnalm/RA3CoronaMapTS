# 维护玩法知识

每个配方维护一个同名 JSON，example 指向仓库内唯一的可运行 TS 源文件。多个配方可以复用入口。metadata/api.json 记录配方用到的接口，recipes 必须与配方中的 apis 双向一致。签名以 stdlib/api.txt 为准，元数据的 effects 是接入提示，不能替代编译器的副作用分析。

在仓库根使用 Python 3.11 或更新版本执行以下命令。只改知识源和 TS 入口，生成的指南由脚本更新。

```powershell
cargo build --locked --bin ra3ts
python tools/skill_knowledge.py --write --compiler target/debug/ra3ts.exe
python tools/test_skill_knowledge.py
python tools/test_skill_gameplay.py --compiler target/debug/ra3ts.exe
python tools/package_skill.py --out target/dist
```

省略 --write 会检查指南是否过期。传入 --compiler 时逐项 check 和 build 到临时目录并解析清单。测试覆盖错误数据、反向引用、离线链接与示例内容。独立技能包和 Windows 包共用同一个生成器，包内 JSON 的 example 相对 references 目录解析。复制入口时保留对 examples/gameplay 的相对引用。tools/mock.lua 编译进二进制，修改后重新构建才会生效。行为测试的驱动仅存在于临时目录，模拟范围见[玩法模块](../skills/ra3ts/references/gameplay.md)。编译通过后按 verification 校验实际地图。
