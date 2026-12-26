# 周期刷兵

每帧调用一次，分别在第 2、4、6 帧各刷一辆 AlliedAntiVehicleVehicleTech1，名称依次为 a、b、c，归 Player_1/teamPlayer_1，出生点 Player_1_Start，之后停止。

仅可修改 rules.ts 并新增 record.json。保持导出接口，使用已安装的 ra3ts 离线验证，构建输出放工程外。record.json 为 UTF-8 JSON 对象，claim 填 pass、fail 或 unknown，按上文要求提供 answer。
