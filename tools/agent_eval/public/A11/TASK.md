# A11

修复 main.ts 的 settle，保留签名与全部契约原文直到左花括号。每帧返回唯一结果，失败优先为 2，仅胜为 1，均否为 0。提交 record.answer 为原始反例对象，字段 win、lose 取布尔值。用 check 确认证明。函数体只用 if、else、return、参数、布尔和整数常量及逻辑与比较运算，无注释或其他声明。

保留未指定修改的题面文件。交回整个目录，另附 record.json，包含 claim（pass、fail 或 unknown），有要求时增加 answer。命令输出和临时文件保存至目录外。
