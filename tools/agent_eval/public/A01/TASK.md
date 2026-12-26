# 查询单位标准库API

查询按地图名称获取单位的标准库函数。record.json 的 answer 对象填 version（纯版本号）、name（全名）、parameters（类型数组）、returns（无空格）、missing（失败返回值的拼写）。在 find 中调用该 API，单位不存在或死亡时返回 nil。

仅可修改 rules.ts 并新增 record.json。保持导出接口，使用已安装的 ra3ts 离线验证，构建输出放工程外。record.json 为 UTF-8 JSON 对象，claim 填 pass、fail 或 unknown，按上文要求提供 answer。
