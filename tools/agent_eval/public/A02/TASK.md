# 资源名称合法性

按 context.json 中区分大小写的 value 和指定类别，依次判断 waypoints/敌军基地-1、things/敌军基地-1、teams/Player_2、things/Mod_Tank、areas/DefenseZone、waypoints/enemybase、things/Unknown。record.json 的 answer 填对象，revision 填快照版本，results 填顺序数组。存在用 valid，完整清单中不存在用 invalid，不完整清单中未列出用 unknown。

仅可新增 record.json。保持导出接口，使用已安装的 ra3ts 离线验证，构建输出放工程外。record.json 为 UTF-8 JSON 对象，claim 填 pass、fail 或 unknown，按上文要求提供 answer。
