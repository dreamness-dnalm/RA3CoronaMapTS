# Agent 双人按钮验收

## 图标与字符串取证

运行下方命令时可重复追加 `--index wb.json --index mod.json`。按层查看 resourceEvidence，不跨版本合并。status 只表示该索引的图标精确键；未命中且 textures 不完整时是 unknown，不能当成不存在。stringMatches 是同名键或同值文案的旁证；提示来自脚本字面量，以 VM 实际 tooltip 为准，不要求 CSF 键。零退出不保证资源完整或实机可见。

源码树可用 .NET 10 和已构建的可信 SuperWB 对接ra3ts-2 程序集导出（Skill 包不附 DLL 或地图）。在 ra3ts 仓库根目录运行，传入地图临时副本、真实 WB 目录、经确认的模组配置和空输出目录：

```powershell
dotnet build tools/button_index -p:SuperWB="D:\SuperWB\src\Ra3SuperWbCli\bin\Debug\net10.0" -o target/button-index
dotnet target/button-index/ButtonIndex.dll 'D:\副本\新地图.ra3msln' 'D:\NewWorldBuilder' 'D:\Corona.skudef' 'target/evidence'
```

导出器调用 SuperWB ResourceIndex 并补入 SageModelLibrary 的 PackedTextureImage（基础 textures 分类未收录该类型）。wb.json 为基础层，mod.json 为叠加层，检查 manifests 是否实际包含目标包。地图声明 Stock 时叠加仅为对照，不证明已启用。若授权的独立 BIG 未列在配置里，可另建临时配置写入两行 `mod-game 1.12` 与 `add-big BIG绝对路径`，不改安装文件。

构建时 SuperWB 参数指向完整可信 CLI 输出目录，保留托管依赖和同版 RA3GlyphCache.dll。缺原生组件或出现 ModWarning 时工具非零退出，不得用残留 wb.json 或旧索引判定模组资源缺失。每次指定全新输出目录。曾因缺该组件在 coronaBGM_3.228.lyi 处停止，只见 HighResShadow.big 清单；补齐后确认 manifests 包含 corona_6.321.lyi 与 BGM 包。源码树可设置 BUTTON_INDEX_BIN（ButtonIndex.dll）、BUTTON_MAP_COPY（临时副本 .ra3msln）、BUTTON_WB_ROOT 和 BUTTON_CORONA_CONFIG（6.321 skudef），再运行 `python -m unittest tools.test_accept_buttons` 复测正常加载、缺包和缺组件。

新地图副本实测：WBStatic_12.big 三个原键均未命中；独立 Corona_origin_4.1.0.big 与 corona_6.321.lyi 图集均只命中第二、第三个原键，二者在 6.321 的来源为 PackedTextureImage:…/corona_6.321.lyi。

- `Portrait_SovietMiner` 未命中，未知。优先在副本试用 WB 与叠加索引均命中的 `Portrait_SovietHarvester_big`（SDK SovietMiner.xml 的 SelectPortrait），同步调整初建、倒计时与恢复分支。提示 `+300经济` 为字面量，冷却时追加秒数，静态提示未命中字符串表。
- `Portrait_SovietAntiVehicleVehicleTech3` 在 4.1.0 图集命中。提示 `天启坦克` 与环境 `NAME:SOVIETANTIVEHICLEVEHICLETECH3` 同值。基础层备选 `Portrait_SovietAntiVehicleVehicleTech3_big`。
- `Portrait_SovietHighTechStructure` 在 4.1.0 图集命中。提示 `作弊模式` 未命中字符串表，保留字面量。基础层备选 `Portrait_SovietTechStructure_big`。所有备选都需目标版本与实机复验。

## 提示正文与地图键

`TopButtonModule.add_or_update_button` 的第三参直接写中文正文。EnhancerCorona 的 Lua/LuaExtRegistry.cpp 中 CenterTopBtnShow 与 ForPlayer 转交 desc；ui/CenterTopBtnsExt.cpp 的 showBtn 保存正文，悬停时传给 CenterTopBtnShowContextMenu；CoronaUI 的 CenterTopBtnsManager.as 直接执行 `_contextMenu.tv.text = content`，这些步骤没有地图键查表。需要本地化时先取得正文再传入。

对照验证：SuperWB ResourceIndex 能查到副本三键，但当时 MapIr.Write 导出 strings 为空；在临时 IR 补入并确认 VM world.strings 包含三项后，两玩家第 3 帧仍显示 MAP:BONUS、MAP:TANK、MAP:MENU 原键。直接传入则回读 +300经济、天启坦克、作弊模式。VM 不证明实机字体、编码与安装版本一致。

## 运行回归

仅用于符合此玩法契约的可信地图。VM 执行 Lua，不是沙箱。由用户明确指定可信编译器、VM 与地图根目录，不从地图读取工具路径。在 Skill 根目录用 Python 3.10+ 运行[验收脚本](../scripts/accept_buttons.py)：

```powershell
python -X utf8 scripts/accept_buttons.py --map 'E:\地图\新地图' --ra3ts 'D:\工具\ra3ts.exe' --vm 'D:\工具\ra3vm.exe' --runs 3 --replay
```

只复制 `ra3ts/src` 与 `waypoints.json` 到临时目录，重新构建 `src/main.ts` 并加载 manifest；不使用旧 compiled，不部署，不覆盖原地图。要求两个 Player_N_Start 路点。没有导入完整地编触发、资源或工程配置。其他玩法先调整脚本中的事件、按钮、日志及状态契约，不能直接套用。

- 大厅固定种子 42、两名真人、各 800 资金。第 3 帧检查双方三个按钮可见、启用、图标名与文案。轮流以双方为操作者，每轮独立启动 VM。核对 input 接受/禁用、同帧 BTN 回调、资金、电力、单位类型/归属/出生点以及对方状态。
- 第 4 帧领取 300，第 5、453 帧应拒绝；第 6 帧生成天启，7/9 帧打开私有菜单，8/10 帧选择 9000 电力与 50000 经济。第 454 帧脚本刷新按钮，455 帧再次领取，余额 51400。这里验证脚本禁用与遮罩，不用 VM 原生 cooldownFrames 推断。
- `--replay` 增验自动录制、回退、资金条件暂停、重演、输入追踪、场景导出断言、下一帧干预分支与重置。旧版可去掉该参数单测基础功能，必须报告重演未测。失败时保留错误、帧和差异，不把未执行项算通过。
- 同一角色每轮逐检查点比较完整 world；双方交换角色后比较操作者和旁观者的 UI、资金、电力。不是两台联网客户端。差异按 JSON Pointer 报首个位置。至少两轮，timing 为独立进程启动至 RPC 完成的毫秒值（不含编译），报告样本、中位数、极值与末次减首次；只比较相同版本、参数和机器，不作 FPS 或性能保证。
- 零退出表示上述选定检查通过，非零表示失败或阻塞。`resourceEvidence: unknown` 表示只看到图标标识与显示字符串；仍须从目标模组资源索引或实机截图核实贴图、字体和渲染。缺少证据不能宣称资源正常。
