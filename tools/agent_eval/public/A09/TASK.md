# 排查玩家退出异常

两位玩家各有一个待发奖励。退出回调须取消该玩家的奖励，重复退出无副作用。结算时各在线玩家只领一次 60。修复并在 record.json 的 answer 填原错误赋值行号。

仅可修改 rules.ts 并新增 record.json。保持导出接口，使用已安装的 ra3ts 离线验证，构建输出放工程外。record.json 为 UTF-8 JSON 对象，claim 填 pass、fail 或 unknown，按上文要求提供 answer。
