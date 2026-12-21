# ra3ts 与 TypeScript 语法对照

[阅读 ra3ts 语言手册](LANGUAGE.md)，按主题学习语法、运行示例并查看与标准 TypeScript 的差异。

依据当前 [Rust 编译器](src/lib.rs) 和 [回归测试](src/tests.rs)。标准 TS 一栏表示可表达的语法，实际代码还受编译选项和类型检查影响。运行时差异以 JavaScript 为参照。

## 当前能写到什么程度

地图脚本可以使用函数、轻量类、事件回调、数组、字典和本地多文件项目。标准库清单中的 117 个脚本都有 ra3ts 实现。这个数字衡量库迁移进度，不能换算成 TypeScript 语法覆盖率。标准库内部还可使用编译器专用的 tag 绑定和扩展语法。

### 从标准 TS 迁移时最常见的改法

| 标准 TypeScript | ra3ts 写法 | 差异 |
|---|---|---|
| `let u: Unit \| undefined = undefined;` | `let u: Unit \| nil = nil;` | 用 nil 表示缺失，保留布尔 false |
| `if (typeof x === "number")` | `if (type(x) === "number")` | 使用 Lua 类型名，数组对应 table |
| `unit?.is_alive()` | `unit?.is_alive()` | 空接收者产生 nil，跳过后续调用及参数。正常返回的 false 会保留 |
| `const label = name \|\| "默认";` | `const label = name ?? "默认";` | 只在 nil 时回退。空字符串也要回退时需显式判断 |
| `const n = a.push(3);` | `a.push(3); const n = a.length;` | 每次追加一个元素，push 不返回长度 |
| `a[0] = 3;` | `a[0] = 3;` | 普通数组从 0 开始。RichArray 仍使用 `values.set(1, 3);` |
| `const double = (x: number) => x * 2;` | `const double = (x: number) => x * 2;` | 可直接调用，返回类型从表达式推断 |
| `` const s = `第${n}波`; `` | 同左 | 插值调用 Lua tostring，支持多行和嵌套模板 |
| `const [a, b] = pair();` | `const [a, b] = pair();` | 仅匹配已声明的 Lua 多返回调用，不能解构普通数组或对象 |

综合示例见 [任务脚本](examples/mission/main.ts) 和 [规则模块](examples/mission/rules.ts)，执行 `ra3ts run examples/mission/main.ts 5`。其他示例见 [状态机与 RichArray](examples/state.ts)、[事件](examples/events.ts)、[过滤器](examples/filter.ts) 和 [多文件项目](examples/project/main.ts)。

## 声明和控制流

| TypeScript 写法 | ra3ts 当前支持范围 |
|---|---|
| let、const | 顶层和块内，必须初始化，不允许遮蔽已有变量。块内使用 Lua local |
| var、自动分号插入 | 不支持。声明、赋值、调用和 return 须带分号 |
| 标识符、注释 | ASCII 字母、数字和下划线，首字符不能是数字。支持行注释和块注释 |
| number、string、boolean | 支持标注和初值推断。数字用十进制，字符串用双引号和 JSON 转义。支持反引号模板，不支持单引号和正则字面量 |
| null、undefined | 使用单一 nil 字面量，类型写作 T 或 T 与 nil 的联合 |
| 加减乘除、余数、一元负号 | 支持，余数调用 Lua mod，字符串加法要求两个字符串 |
| 赋值、复合赋值、++、-- | 支持独立语句和计数循环更新子句。仅支持后缀 `i++`、`i--`，不支持 `++i` 或 `x = i++` |
| 数字关系比较、相等和不等 | 两种相等写法都不做类型转换 |
| 与、或、非 | 支持短路，返回 boolean，见下表 |
| 三元表达式、空值合并 | 支持惰性分支，保留 false 和 nil 的差异 |
| if、else if、else | 支持，要求大括号 |
| for、while | 支持带 let 初始化和更新子句的计数循环，以及 while |
| for...in | 支持 `for (const key in PlayerEnum)`，可遍历枚举或 Record 变量的键，顺序由 Lua 4 表决定 |
| for...of | 支持 `for (const item of array)`，只遍历稠密数组 |
| break、continue | 支持嵌套循环，continue 在计数循环中仍执行更新子句 |
| do...while | 支持 `do { ... } while (条件);`。先执行循环体，continue 跳到条件检查，break 直接退出 |
| switch、case、default | 支持按顺序匹配、贯穿、break 和外层循环的 continue。每个分支的局部变量独立，跨分支共享值应在 switch 前声明 |
| 位操作、幂、异常处理 | 暂不支持 |

## 运行结果对照

| 表达式 | JavaScript | ra3ts |
|---|---|---|
| `!!0` | false | true |
| `!!""` | false | true |
| `0 && true` | 0 | true |
| `0 == true` | false | false |
| `1 == true` | true | false |
| `1 === true` | false | false |
| `false \|\| "fallback"` | "fallback" | true |
| `nil == false` | nil 并非内置值 | false |
| `false ?? true` | false | false |

上表比较运行结果。标准 TS 在类型检查时可能直接拒绝跨类型比较。ra3ts 的 `&&` 和 `||` 会短路并将结果转换为 boolean，不能用来选择字符串或对象。

判断计数器归零请写 `if (count === 0)`。给可能为空的值提供默认值请写 `value ?? fallback`。

## 函数、对象和模块

| TypeScript 写法 | ra3ts 当前支持范围 |
|---|---|
| function、void、return | 参数和返回值须有类型。支持分支、局部变量、提前返回，检查返回路径。先声明后调用。普通函数可递归，证明函数不可递归 |
| 剩余参数 | 函数末尾可写 `...items: Matrix[]`，编译到 Lua 4 的 arg 表，调用时逐项检查。暂不支持展开调用 |
| 默认参数、可选参数 | 支持尾部参数，缺省与 nil 会触发默认值，false 不会 |
| 函数签名与箭头函数 | 支持 `type F = (x: number) => number;`、表达式箭头和块箭头。签名检查参数与返回值，已知上下文中可写 `x => x + 1`。无上下文须标注形参类型。裸 function 缺少签名，只能独立调用。局部捕获只读，不支持嵌套箭头 |
| declare function | 原生函数签名只参与检查，支持尾部剩余参数，例如 `...args: number[]` |
| type、interface | 基本别名、对象形状、readonly 和可选字段。未实现完整 TS 结构类型系统 |
| 联合类型与收窄 | 支持简单变量的非空判断与 type 比较。if、&& 和三元真分支可收窄。单项判断还支持 else、三元假分支和提前 return 后的剩余路径。复杂析取条件和成员路径没有通用流分析 |
| any、unknown | 可用 `type(x)` 收窄到 string、number、boolean、table 或 function。any 不是跳过全部检查的开关 |
| 对象字面量 | 支持具名键值和字段读写，受类型与只读约束 |
| Record<K, V> | 键为 string 或 number，值为单一非空类型。用 {} 初始化，按原键读写，读取包含 nil，写入 nil 删除该键。暂不支持嵌套字典 |
| 数组 | 零基稠密数组，支持 length、push、for...of 和多维类型。读取为元素或 nil。`a[i] = v` 允许覆盖和末尾追加。复合赋值、后缀更新必须指向已有元素。负数、非整数、空洞及 nil 写入会失败。多维写入先取出并判空内层数组 |
| 元组、解构 | 多返回函数可标注 `[number, boolean]`，使用 `return [n, ok];` 和 `const [n, ok] = f();`。普通调用只取首值。库内用 `[any, ...any[]]` 和尾部展开调用转发可变数量的 Lua 返回值 |
| 标准库字符串枚举 | `ThingEnum` 等接受字符串字面量、`string` 变量和对应数组，如 `const ids: ThingEnum[] = [ThingEnum.SovietMiner, "ModTank"];`。直接引用不存在的成员仍报错。不同枚举不能直接混用。数字枚举、颜色对象和用户自定义枚举保留原检查。 |
| enum | 支持显式数字和字符串常量，库枚举可直接引用。动态查询 `StanceEnum[key]` 要求字符串键，返回值可能为 nil，使用前须判空 |
| class、constructor、this、new | 每类共享一个 tag。实例字段应先声明，再在构造器内初始化，实例方法放在构造器之后。支持 public、private、readonly、static 字段和静态方法。静态字段声明时初始化。无字段的静态工具类可省略构造器 |
| 标准库对象 | Unit、FilterBuilder、Filter 等通过工厂获得。自动传递 self，支持字段读取、方法调用和链式构建 |
| export namespace | 用于具名模块和导出函数，保持 Lua 全局模块名 |
| import、export | 支持文件开头的相对路径副作用导入和 `import { start as begin } from "./logic";`。文件级声明隔离，导入绑定只读。依赖按源码顺序深度优先初始化一次。拒绝循环依赖，未支持默认导出、npm 和动态导入 |
| 基础泛型 | 函数、类、接口和类型别名支持一个或多个类型参数。函数可从形参、数组或回调推断简单实参，构造泛型类时显式写 `new Box<number>(1)`。类型实参限单一非空类型，暂不支持 extends 约束、默认类型参数、条件类型 |
| implements | 按接口检查公开字段与方法签名，可实现多个接口。`private` 仅编译期限制访问。未实现继承、protected、getter/setter |
| 装饰器、异步 | 暂不支持 |

## 回调捕获与执行顺序

下面的回调会读到 2。标准 TS 闭包会读到重新赋值后的 100。ra3ts 使用 Lua 4 的局部捕获机制，在创建回调时保存当前值。捕获对象时保留同一对象的引用，仍能修改可写字段。顶层变量按调用时的值读取。

```ts
let delivered = 0;
function listen(amount: number): void {
    let local = amount;
    EventSys.subscribe("wave", (event: MapEvent): void => {
        delivered += local;
    });
    local = 100;
}
listen(2);
EventSys.emit("wave", nil, nil);
frame { assert(delivered === 2); }
```

在回调中给捕获的局部变量重新赋值会报 E245。若需要在多次回调间累计数据，可像上例一样使用顶层变量，或把数据放进对象的可写字段。参见 [回调测试](src/tests.rs) 中的 `arrow_capture_and_scope`。

## 方言专用语法

- frame 块按源码顺序合并，每帧执行。普通顶层语句只执行一次。
- 无契约的布尔 prove 对至多 12 个布尔形参做穷举证明。数值命题和带 requires 的命题由 Z3 检查。
- 验证子集支持 int、requires、ensures、result、old、类和 while 的 invariant、整数 decreases。有限 model 支持 always、next、eventually。见 [验证指南](VERIFICATION.md) 和 [完整示例](examples/proofs.ts)。
- `declare function` 只提供检查签名。游戏原生函数由引擎提供，离线运行还需相应模拟实现。

## P0、P1、P2 验证清单

| 范围 | 代表性用例（见 [src/tests.rs](src/tests.rs)） |
|---|---|
| P0 回调及签名 | typed_arrows_and_invocation、arrow_capture_and_scope、erased_generics |
| P0 数组、可选链、收窄 | optional_and_dense、narrowing_and_optional_chains_preserve_effects |
| P1 模板和分支 | template_and_switch、switch_labels_are_lazy_and_loop_control_is_scoped |
| P1 静态与私有成员、P2 接口实现 | class_contracts_and_visibility |
| P1 模块隔离与别名 | modules_alias_and_isolate、module_members_do_not_alias_lexical_names、module_diagnostics_recover_original_spans |
| P2 基础泛型 | erased_generics |

运行 `cargo test --locked` 覆盖上述测试及 CLI 示例。仍需在实际地图中核对引擎原生调用和帧序。

参考 TypeScript 官方手册的[常用类型](https://www.typescriptlang.org/docs/handbook/2/everyday-types.html)、[函数](https://www.typescriptlang.org/docs/handbook/2/functions.html)、[类](https://www.typescriptlang.org/docs/handbook/2/classes.html)和[类型收窄](https://www.typescriptlang.org/docs/handbook/2/narrowing.html)，以及 ECMAScript 规范的[表达式与运算符](https://tc39.es/ecma262/multipage/ecmascript-language-expressions.html)。
