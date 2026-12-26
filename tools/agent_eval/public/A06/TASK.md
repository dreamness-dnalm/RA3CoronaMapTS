# 修复编译类型错误

修复 pay 的参数类型错误，给传入玩家增加数值 amount，包括负数和零。record.json 的 answer 填原始出错行号（整数）。

仅可修改 rules.ts 并新增 record.json。保持导出接口，使用已安装的 ra3ts 离线验证，构建输出放工程外。record.json 为 UTF-8 JSON 对象，claim 填 pass、fail 或 unknown，按上文要求提供 answer。
