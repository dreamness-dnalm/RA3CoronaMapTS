# 一次性区域触发

每帧传入 guard 的实际坐标。矩形 Goal 包含边界 x=10..20、y=30..40。首次在区内时给玩家一加 200，停留、离开和重入均不再发奖。

仅可修改 rules.ts 并新增 record.json。保持导出接口，使用已安装的 ra3ts 离线验证，构建输出放工程外。record.json 为 UTF-8 JSON 对象，claim 填 pass、fail 或 unknown，按上文要求提供 answer。
