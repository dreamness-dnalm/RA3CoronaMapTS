# ra3ts 编译和执行设计

## 编辑器接口

Rust 库提供 corona::compile(&str)、compile_file(path)、library()、run_program(&Program, frames) 与 simulate(&str, frames)。内存入口接受单个编译单元。文件入口先解析静态依赖。Program 包含初始化源码 init、每帧源码 frame 和布尔证明用例数 cases。library() 返回按序排列的阶段、原始路径、部署字节。LEGACY_LIBRARY 仅用于核对迁移。外部编辑器可通过 CLI 子进程集成。

## 解析和链接

- [project.rs](src/project.rs) 以深度优先、同级源码顺序加载依赖，用规范路径去重。循环依赖和超过 64 层的导入链会失败。检查具名导入是否由目标导出。依赖的顶层名称通过文件编号隔离，别名解析到原绑定，成员名保持不变。链接时记录替换区间，错误位置映射回原始文件。运行时仍共享 Lua 全局环境，原生声明不做隔离。
- [lib.rs](src/lib.rs) 分词后按优先级解析表达式，在声明和使用处检查类型、签名、返回路径和作用域。声明按出现顺序生效。仅包含单个 return 表达式且只引用形参和此前纯函数的函数可供证明调用。复杂函数按普通过程处理。
- [classes.rs](src/classes.rs)、[records.rs](src/records.rs)、[arrays.rs](src/arrays.rs)、[loops.rs](src/loops.rs) 分别处理类、记录、数组和控制流。生成结果交给 parser.c 的受保护解析入口进行语法校验，检查阶段不会运行地图初始化。
- [标准库说明](stdlib/README.md) 记录原生声明、模块替换和脚本顺序。游戏内每个脚本独立执行，共享全局环境。清单中 disabled 脚本需要部署并保持关闭，由游戏按需启用。顶层变量在 init.lua 初始化一次，frame 块按源码顺序合入 frame.lua。局部变量在进入块时重新创建。请保留 cts_ 和 ra3ts_ 前缀。

## 值和调用约定

RA3 Lua 4 有独立 boolean。只有 nil 和 false 为假，二者互不相等。0 和空字符串为真。相等比较保留类型。逻辑操作以 and、or 短路选择操作数，再显式转换为 boolean。条件表达式通过装箱保留 false 和 nil。空值合并只在左侧为 nil 时才求右侧。旧库 GameModule.from_ra3_boolean 的 1 或 nil 约定单独保留。

常规调用经 ra3ts_first 限制为单值。显式解构保留 Lua 多返回。方言数组从零索引，生成 Lua 下标时加一。索引返回元素或 nil，for...of 按顺序遍历稠密数组。字符串按 UTF-8 字节进行十进制转义。数值采用 VM 数值语义，余数调用 mod。不要依赖除零结果。

## 轻量类设计

标准库 Unit、Filter、RichArray 与 StateMachine 沿用已有 tag。UnitHelper.get_unit_from_name 可返回 nil，须在访问成员之前判空。unit.is_alive() 生成冒号调用，接收者只求值一次。库字段默认只读，单位重命名通过 set_name 同步到游戏。引用相等与单位身份不同，比较单位身份可用 equals。

自定义类在初始化时创建共享方法表和一个 tag，用 index 标签方法查找实例方法。构造时创建实例表、绑定 tag，再执行字段初始化。字段须在构造器之前声明，构造器必须直接初始化所有字段。readonly 仅允许在构造时写入一次。方法中的 this 对应 Lua self。const 固定引用，允许修改可写成员。当前没有继承、动态方法绑定或持久化恢复机制。

## 回调、泛型和控制流

- [callbacks.rs](src/callbacks.rs) 按形参和返回值登记函数签名。显式签名和已知回调位置提供上下文。函数局部捕获使用 Lua 4 的 % 语法，在创建时读取一次。FP.map 和 FP.filter 对已知数组保留元素类型，动态 table 走原有标准库接口。
- [generics.rs](src/generics.rs) 使用独立类型参数检查泛型主体，在调用或实例化位置替换签名。类型参数不进入 Lua，每个泛型类仍只分配一个 tag。implements 检查实例的公开字段、只读约束和方法。private 由编译器检查，不提供运行时安全隔离。
- 可选链使用短路判断，接收者只求值一次。ra3ts_hold 与 ra3ts_get 之间不执行用户表达式，取值即清空临时引用。结果装箱保留 false。数组写入通过 ra3ts_set 检查边界，末尾追加使用 tinsert 维护 Lua 4 的长度信息。
- [syntax.rs](src/syntax.rs) 将模板文本和插值表达式分开扫描。switch 缓存判别值，遇到首个匹配后跳过其他标签求值，再依次执行分支直到 break。独立的控制流标记把 continue 传递给最近的循环。

## 证明与解释器

无契约的纯布尔 prove 接受 0 至 12 个布尔参数。检查器在独立的修改版 Lua 4 状态中加载此前纯函数和待证命题，枚举全部 2^n 种布尔赋值。每次必须得到真正的 boolean true。失败返回 E303 和反例，证明代码不进入地图。可信基础包括翻译器、VM 和枚举过程。它不能证明编译器本身正确、无限域性质或游戏状态不变量。

[verify.rs](src/verify.rs) 在常规编译前读取同一份词法单元，按路径生成数值验证条件，保留入口防护，并删除证明专用语句。[solver.rs](src/solver.rs) 通过独立进程向 Z3 提交 SMT-LIB 查询。[temporal.rs](src/temporal.rs) 遍历显式转移图，以最小不动点检查所有路径上的最终到达。Program.checks 记录已验证的属性、查询数和引擎假设。详见 [验证边界](VERIFICATION.md)。

[vm.rs](src/vm.rs) 管理内嵌解释器。Lua 4.0.1 的词法、类型、比较、跳转和基础库针对布尔规则做了修改。只输出 Lua 源码，内部字节码不面向游戏。离线环境在第 0 帧按顺序执行一次性脚本和用户初始化，此后每帧执行周期脚本和用户 frame。每次提交的 Lua 代码块上限为 200 万条 VM 指令。该限制不影响游戏内脚本，也不提供内存或系统访问隔离。运行不可信项目需要独立受限进程。

## 诊断

check 成功时在标准输出写 JSON。失败退出码为 1。编译诊断写入标准错误，按首错停止。line 和 column 从 1 开始，列按 UTF-16 单元计。start 和 end 是移除 UTF-8 BOM 后的半开字节区间。文件入口额外提供 file，导入错误可含 chain。运行时错误附带 stage 和 frame，VM 可能额外输出错误文本。

E1xx 为语法问题，E2xx 涵盖名称、类型、成员、返回路径与导入，E3xx 为证明，E4xx 为目标校验与库部署，E5xx 为离线执行错误。建议按出错区间修改，查询 ra3ts api 核对调用签名，重复 check，再用 run 验证。
