# 重复奖励修复

目标达成通知可能同帧或跨帧重复。两名玩家各自首次收到通知加 75，此后忽略。

仅可修改 rules.ts 并新增 record.json。保持导出接口，使用已安装的 ra3ts 离线验证，构建输出放工程外。record.json 为 UTF-8 JSON 对象，claim 填 pass、fail 或 unknown，按上文要求提供 answer。
