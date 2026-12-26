# 修复对象销毁后引用

延迟回调传入原始单位引用。仅当原对象仍存活时将其生命设为 60 并奖励玩家一 30。对象已被杀死时安全跳过，不能影响其他单位。

仅可修改 rules.ts 并新增 record.json。保持导出接口，使用已安装的 ra3ts 离线验证，构建输出放工程外。record.json 为 UTF-8 JSON 对象，claim 填 pass、fail 或 unknown，按上文要求提供 answer。
