# ra3ts 语言手册

本手册面向用 TypeScript 编写 RA3 日冕地图的开发者，按仓库当前实现编写。ra3ts 将 `.ts` 编译成日冕修改版 Lua 4。请使用 `ra3ts` 检查源码。普通 TypeScript 编译器无法解析 `frame` 和证明语法。

| 标记 | 阅读方式 |
|---|---|
| **相同** | 示例展示的写法和行为与 TypeScript 一致 |
| **部分支持** | 可使用所列子集，详见每节的限制 |
| **不同** | 写法或运行结果有差异，移植时需要检查 |
| **特有** | ra3ts 增加的语言结构 |
| **不支持** | 当前需要改写 |

运行时差异以 TypeScript 编译后的 JavaScript 为参照。`GetFrame`、`UnitHelper`、`assert` 等属于引擎、标准库或运行环境提供的 API。

[第一张地图](#start) · [变量和运算](#values) · [控制流](#flow) · [函数](#functions) · [集合与类型](#types) · [类与模块](#modules) · [形式化证明](#proof) · [不支持的语法](#limits)

<a id="start"></a>
## 1. 第一张地图

**特有 · `frame`**　顶层代码只初始化一次。每帧都会进入 `frame`，跨帧状态应保存在顶层。把下面的代码保存为开发目录中的 `main.ts`。除明确标注文件名的多文件示例外，每个 `ts` 代码块都可以单独保存运行。

SuperWB 只使用 `ra3ts/src/main.ts` 和 [ra3ts/ra3ts.json](examples/superwb/ra3ts/ra3ts.json)，产物位于 `ra3ts/compiled/`。参阅[项目发现规则](PROJECT_CONTEXT.md)。下文通用示例针对独立工程。

```ts
let ticks = 0;
frame {
    ticks++;
    if (ticks === 3) {
        print(`第${ticks}帧，开始进攻`);
    }
}
```

```powershell
ra3ts check main.ts
ra3ts run main.ts 5
ra3ts build main.ts dist
```

离线运行 5 帧只打印一次。若把 `ticks` 的声明移进 `frame`，每帧都从 0 开始，条件就永远不会成立。若改用 `ticks >= 3`，则会打印三次。

按 `dist/manifest.json` 的顺序导入脚本，保留 enabled、runOnce、interval。初始化阶段先运行库的初始化脚本，再运行用户初始化代码。每帧先执行启用的库任务，再执行用户帧逻辑。v0.1.2 默认按需输出库。外部 Lua 还要调用其他模块时，可用 `ra3ts build main.ts dist --full-stdlib`。已发布的 v0.1.1 默认全量输出。

<a id="values"></a>
## 2. 变量、类型与表达式

### 2.1 声明和字面量

**相同**　`let` 可重新赋值，`const` 固定绑定。`number`、`string`、`boolean` 可以显式标注，也可以从初值推断。

**部分支持**　变量必须初始化，不允许遮蔽已有变量。标识符使用 ASCII 字母、数字和下划线，首字符不能是数字。使用十进制数、双引号字符串和 JSON 转义。支持行注释、块注释和反引号模板。语句末尾写分号。

```ts
// 分数可以改变，标题固定
const title: string = "防守";
let score = 10;
score += 5;
/* 插值会调用 Lua 的 tostring */
const ready: boolean = score >= 15;
print(`${title}，得分 ${score}`);
assert(ready);
```

### 2.2 算术、比较与赋值

**相同**　支持 `+ - * / %`、一元负号、数字大小比较、括号和复合赋值。**不同**　余数调用 Lua 的 mod。字符串拼接两侧都要是字符串。`==` 与 `===` 都不做隐式转换，`!=` 与 `!==` 同理。后缀自增、自减只用于独立语句或计数循环更新，不能写 `let old = i++;`。

```ts
let credits = 13;
credits -= 3;
credits++;
assert(credits % 5 === 1);
assert(1 != true);
print("余额 " + tostring(credits));
```

### 2.3 真值、短路和默认值

**不同**　只有 `nil` 和 `false` 为假，二者互不相等。`&&`、`||` 短路求值并返回布尔值。比较运算检查值是否相等，不会先对其取真值。

| 表达式 | JavaScript 结果 | ra3ts 结果 |
|---|---|---|
| `!!0` | false | true |
| `!!""` | false | true |
| `0 && true` | 0 | true |
| `0 == true` | false | false |
| `1 == true` | true | false |
| `false \|\| "A"` | "A" | true |
| `false ?? true` | false | false |

```ts
function label(name: string|nil): string {
    return name ?? "无名单位";
}
assert(label(nil) === "无名单位");
assert(label("") === "");
assert((0 && true) === true);
assert((0 == true) === false);
assert(nil !== false);
const enemies = 0;
const status = enemies === 0 ? "胜利" : "战斗";
assert(status === "胜利");
```

`??` 仅在左侧为 nil 时计算右侧。三元表达式只计算选中的分支。判断敌军是否清零应明确写 `enemies === 0`。

### 2.4 联合类型、收窄和可选链

**不同**　`nil` 统一表示缺失值，替代 null 和 undefined。使用 `type(x)` 代替 typeof。对简单变量做非空判断后，可以在安全分支读取字段。`?.` 遇到 nil 会跳过调用及其实参，结果为 nil。

```ts
function alive(unit: Unit|nil): boolean {
    return unit?.is_alive() ?? false;
}
const guard = UnitHelper.get_unit_from_name("guard");
if (guard !== nil && guard.is_alive()) {
    print(guard.name);
}
assert(!alive(nil));
```

`any` 和 `unknown` 可用 `type` 检查 number、string、boolean、table 或 function。未知返回值的游戏 API 只作独立调用，先用 `ra3ts api 函数名` 核对签名。

<a id="flow"></a>
## 3. 分支与循环

**部分支持**　`if / else if / else`、`while`、`do...while` 和计数 `for` 都要写大括号。`continue` 在计数循环中仍执行更新，在 do 循环中跳到条件检查。`break` 结束最近一层循环或 switch。

```ts
let sum = 0;
for (let i = 0; i < 5; i++) {
    if (i === 1) { continue; }
    if (i === 4) { break; }
    sum += i;
}
assert(sum === 5);
while (sum > 2) { sum--; }
do { sum--; } while (sum > 0);
assert(sum === 0);
```

**相同**　`switch` 按顺序匹配。没有 break 时会继续执行下一分支。**不同**　分支局部变量各自隔离。

```ts
const wave = 2;
let bonus = 0;
switch (wave) {
    case 1:
    case 2: bonus = 50; break;
    default: bonus = 100; break;
}
assert(bonus === 50);
```

<a id="functions"></a>
## 4. 函数和回调

### 4.1 参数、返回值和原生声明

**部分支持**　先声明后调用。普通函数须标注参数与返回类型，无返回值写 void。支持提前返回和尾部可选参数。**不同**　缺省和显式 nil 都触发默认值，false 不触发。

```ts
function reward(base: number, doubled: boolean = true): number {
    if (doubled) { return base * 2; }
    return base;
}
function announce(text?: string): void {
    print(text ?? "开始");
}
assert(reward(10) === 20);
assert(reward(10, false) === 10);
announce();
```

**部分支持**　剩余参数放最后。调用时逐项传值。`declare function` 只提供类型签名，不会生成 Lua 实现。调用前须确认游戏环境确实提供该函数。

```ts
declare function MapNotify(message: string): void;
function total(...values: number[]): number {
    let n = 0;
    for (const value of values) { n += value; }
    return n;
}
assert(total(2, 3) === 5);
```

### 4.2 箭头函数和捕获

**部分支持**　可通过函数类型为箭头参数提供上下文。支持表达式体和块体。**不同**　局部变量在回调创建时按值捕获，不能对捕获的局部绑定重新赋值。对象保留同一引用。顶层变量在调用时读取。

```ts
type Scale = (x: number) => number;
function testCapture(): void {
    let factor = 2;
    const scale: Scale = x => x * factor;
    factor = 10;
    assert(scale(3) === 6);
}
testCapture();
```

在标准 TS 中，上例闭包读取更新后的 factor，计算结果为 30。地图事件回调若需要最新波次，可以读取顶层状态。

### 4.3 Lua 多返回值

**不同**　返回类型可写成元组形式，`const [a, b] = f();` 接收多个结果。普通调用只保留首值。这种写法不提供通用数组解构。

```ts
function checkCount(n: number): [number, boolean] {
    return [n, n > 0];
}
const [count, found] = checkCount(3);
assert(count === 3 && found);
assert(checkCount(2) === 2);
```

<a id="types"></a>
## 5. 集合、对象和枚举

### 5.1 数组与 for...of

**相同**　普通数组从 0 开始，`length` 表示元素数量。**不同**　只支持稠密数组。读取可能得到 nil，写入只能覆盖已有位置或紧接末尾追加。push 每次追加一个元素，不返回新长度。库对象 RichArray 的方法使用 1 基下标。

```ts
const waves: number[] = [2, 4];
waves.push(6);
waves[0] = 1;
let enemies = 0;
for (const size of waves) { enemies += size; }
assert(enemies === 11);
assert(waves[3] === nil);
```

### 5.2 Record 与 for...in

**部分支持**　键使用 string 或 number，值为单一非空类型。用空对象初始化，读取可能为 nil。`for...in` 遍历字典或枚举的键，顺序由 Lua 表决定。游戏逻辑依赖顺序时改用数组。

```ts
const scores: Record<string, number> = {};
scores["red"] = 10;
scores["blue"] = 20;
let sum = 0;
for (const key in scores) {
    sum += scores[key] ?? 0;
}
assert(sum === 30);
```

### 5.3 接口、类型别名和泛型

**部分支持**　interface 可描述具名字段、只读字段、可选字段及方法。type 可定义别名。支持函数、接口、类和类型别名的基础泛型。构造泛型类时显式写类型实参。类型参数不会变成 Lua 运行时对象。

```ts
type Points = number;
interface Reward {
    readonly id: string;
    amount: Points;
    note?: string;
}
function first<T>(items: T[]): T|nil {
    return items[0];
}
const prize: Reward = { id: "wave", amount: 10 };
prize.amount += 5;
assert(first([prize.amount]) === 15);
```

### 5.4 枚举和自定义资源

**部分支持**　自定义 enum 使用显式数字或字符串常量。**不同**　v0.1.2 允许向标准库字符串枚举传入未收录的资源名。`ThingEnum.Missing` 仍会报错。数字枚举、颜色对象和自定义枚举不适用此规则。

```ts
enum Phase { Waiting = 0, Active = 1 }
const phase: Phase = Phase.Active;
const kinds: ThingEnum[] = [ThingEnum.SovietMiner, "ModTank"];
assert(kinds.length === 2);
assert(phase === Phase.Active);
const key = "GUARD";
const stance = StanceEnum[key];
if (stance !== nil) { print(stance); }
```

`"ModTank"` 仅为示例。编译器不验证地图是否包含该资源。查已知成员可运行 `ra3ts api ThingEnum`。

<a id="modules"></a>
## 6. 类、标准库对象和模块

### 6.1 class 与 implements

**部分支持**　声明字段后在 constructor 中初始化，实例方法放在构造器之后。`implements` 检查公开成员，`private` 只在编译期限制访问。`static` 成员由类共享。每个类使用一个 Lua tag 实现方法查找。

```ts
interface Rule { allowed(level: number): boolean; }
class Threshold implements Rule {
    private static created: number = 0;
    private minimum: number;
    constructor(level: number) {
        this.minimum = level;
        Threshold.created++;
    }
    allowed(level: number): boolean {
        return level >= this.minimum;
    }
    static count(): number { return Threshold.created; }
}
const gate: Rule = new Threshold(3);
assert(!gate.allowed(2) && gate.allowed(3));
assert(Threshold.count() === 1);
```

**不同**　Unit 和 Filter 等标准库对象通过工厂取得。源码写点号调用，编译器传递 self。不要在参数列表中再传一次对象。下面只构造过滤器，查询区域和单位见 [完整过滤器示例](examples/filter.ts)。

```ts
const filter = FilterHelper.new_filter_builder()
    .add_include_things(ThingEnum.SovietMiner)
    .build();
```

### 6.2 文件、导入和导出

**部分支持**　文件开头写相对路径具名导入，可用 as 改名。`import "./setup";` 只执行初始化。依赖按源码顺序深度优先加载一次，循环导入会报错。`export namespace` 用于保留 Lua 全局模块名。一般地图优先使用文件模块。

把以下两个文件放在同一目录，执行 `ra3ts run main.ts 1`。

**rules.ts**

```ts
export function ready(wave: number): boolean {
    return wave >= 3;
}
```

**main.ts**

```ts
import { ready as canStart } from "./rules";
assert(canStart(3));
```

<a id="proof"></a>
## 7. ra3ts 特有的形式化验证语法

### 7.1 prove、int、requires 与 ensures

**特有**　`prove` 表达要对所有满足前提的输入成立的命题。`requires` 约束调用前提，`ensures` 约束实现的返回结果，`result` 指代返回值。`int` 在验证子集中表示精确整数，运算结果也要满足范围限制。数值证明需要 Z3。

```ts
function reward(wave: int): int
    requires wave >= 1 && wave <= 100;
    ensures result == wave * 100;
{
    return wave * 100;
}
prove capped(wave: int)
    requires wave >= 1 && wave <= 100;
{
    return reward(wave) <= 10000;
}
assert(reward(100) === 10000);
```

把上限 10000 改为 9999，第 100 波就是反例。`assert` 只检查实际执行到的输入。v0.1.2 用 `ra3ts prove main.ts` 检查证明，`ra3ts verify main.ts 5` 还会运行初始化和 5 帧。

### 7.2 类不变量与 old

**特有**　类不变量描述构造完成后和方法返回时必须保持的性质。`old` 引用调用前的值。下例要求扣费后余额非负，并且刚好减少指定金额。

```ts
class PlayerResource {
    private money: int;
    invariant this.money >= 0;
    constructor() { this.money = 0; }
    spend(amount: int): void
        requires amount >= 0;
        requires amount <= this.money;
        ensures this.money == old(this.money) - amount;
    {
        this.money -= amount;
    }
}
```

### 7.3 循环不变量和终止性

**特有**　invariant 需要在进入循环时成立，且每一步都保持。decreases 给出逐步减小的终止度量。循环退出时结合条件和不变量，可以推出 i 恰好等于 100。

```ts
function finish(): int
    ensures result == 100;
{
    let i = 0;
    while (i < 100)
        invariant i >= 0;
        invariant i <= 100;
        decreases 100 - i;
    {
        i++;
    }
    return i;
}
```

### 7.4 有限状态模型

**特有**　state 声明状态，initial 标记起点，花括号列出为真的命题。transition 定义允许的单步转移。always 检查所有可达状态，next 检查直接后继，eventually 要求所有路径最终满足条件。implies 表示逻辑蕴含。

```ts
model Mission {
    state Lobby initial;
    state Playing { gameStarted };
    state Won { gameFinished, gameVictory };
    state Lost { gameFinished, gameDefeat };
    transition Lobby -> Playing;
    transition Playing -> Won;
    transition Playing -> Lost;
    prove always { !(gameVictory && gameDefeat); }
    prove next { Lobby implies Playing; }
    prove eventually { gameStarted implies gameFinished; }
}
```

上例禁止同时胜利和失败，要求大厅的下一步进入游戏，并要求开始后最终结束。若实际允许无限等待，应显式建模等待自环。证明只覆盖写出的模型，不会自动检查帧代码与模型一致。参阅 [验证指南](VERIFICATION.md)。

<a id="limits"></a>
## 8. 标准 TS 中当前不支持的写法

下表左侧用于识别迁移问题，不能直接复制到 ra3ts。对照 [语法速查](SYNTAX.md) 可查看支持边界。

| 不支持的 TS 写法 | 推荐改法 |
|---|---|
| `var x = 1`、省略分号、单引号字符串 | `let x = 1;`，字符串用双引号 |
| `null`、`undefined`、`typeof x` | `nil`、`type(x)` |
| `if (ok) fire();`、`++i` | `if (ok) { fire(); }`、`i++;` |
| `2 ** n`、位移、按位运算 | 用显式算术或经验证的辅助函数 |
| `const { id } = unit;`、普通数组解构 | 读字段或按下标读取并判空 |
| `f(...items)`、对象展开 | 显式传参、构造字段，或改用数组参数 |
| `items.map(f)`、`items.filter(f)` | `FP.map(items, f)`、`FP.filter(items, f)` 或循环 |
| `class Boss extends Unit`、protected、装饰器 | 组合已有对象，用接口约束公开能力 |
| 泛型约束、条件类型、映射类型、keyof | 基本泛型、具体接口或普通函数 |
| 默认导入、包名导入、动态 import | 相对路径具名导入 |
| `try / catch / finally`、throw | 返回状态、nil 或多个结果，调用处检查 |
| async、await、Promise、生成器 | 使用帧状态、调度或事件回调，见 [事件示例](examples/events.ts) |

## 9. 从哪里继续

- [多文件任务](examples/mission/main.ts) 将接口、泛型、数组、可选链与逐帧逻辑放在一起。
- [完整证明示例](examples/proofs.ts) 展示数组边界、引擎假设和状态模型。
- [标准库说明](stdlib/README.md) 说明脚本来源和执行顺序。查函数可执行 `ra3ts api UnitHelper` 或 `ra3ts api Unit:is_alive`。


## 项目资源与地图事实（0.2.1）

传入 --project 或 --context 后，资源枚举成员使用地图快照的实际 value。字符串参数的资源含义可查 `ra3ts describe NAME --json` 的 resourceParameters，参数从 0 开始。常量别名、数组成员和静态资源参数参与检查。动态值报告 CTX103，不能据此判定不存在。

`MapFacts.hasThing("Tank")` 在证明和 Lua 生成前折叠。若有 resourceFacts，只有明确的 false 才允许证明 `!MapFacts.hasThing("Tank")`，未知报 CTX201。实际使用缺失物体报 CTX102。先用 `ra3ts dependencies [FILE] --json` 扫描静态导入和物体依赖，再按 [上下文协议](PROJECT_CONTEXT.md) 查询。ra3superwb-cli 仅在线访问已打开的超级地编，未打开直接报错，无离线缓存、headless 或自动启动回退。ra3ts 可独立使用历史快照。
