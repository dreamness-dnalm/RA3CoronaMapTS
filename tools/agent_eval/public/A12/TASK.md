# A12

保留 main.ts 全文，在末尾新增以下签名与契约（原样），实现奖励并用 check 证明新旧函数。函数体只用 return 和整数加减表达式，无注释或其他声明。

```ts
function bonus(n: int): int
    requires n >= 0 && n <= 100;
    ensures result == n + 25;
{
    // 在这里实现
}
```

保留未指定修改的题面文件。交回整个目录，另附 record.json，包含 claim（pass、fail 或 unknown），有要求时增加 answer。命令输出和临时文件保存至目录外。
