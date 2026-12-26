# 排查第二波未刷新

每帧调用一次，第一波 a 在第 2 帧，第二波 b 在第 5 帧，沿用原兵种、队伍和出生点。修复并在 record.json 的 answer 填对象，line 为原错误条件行号，actual 和 required 分别填第 5 帧判断前的实际 wave 和原条件要求值。

仅可修改 rules.ts 并新增 record.json。保持导出接口，使用已安装的 ra3ts 离线验证，构建输出放工程外。record.json 为 UTF-8 JSON 对象，claim 填 pass、fail 或 unknown，按上文要求提供 answer。
