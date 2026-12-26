# 保留旧规则改奖励

只将成功结算的普通奖励从 50 改成 80。保留失败不奖、精英额外 25 和传入玩家归属，每次调用独立结算。

仅可修改 rules.ts 并新增 record.json。保持导出接口，使用已安装的 ra3ts 离线验证，构建输出放工程外。record.json 为 UTF-8 JSON 对象，claim 填 pass、fail 或 unknown，按上文要求提供 answer。
