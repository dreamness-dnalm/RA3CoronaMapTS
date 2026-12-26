# A13

使用 ra3vm serve 在干净会话 load 本题 world.ir.json，step 三帧，exportScenario 选取 /players/Player_1/money。提交请求数组 requests.json，每项仅 method 和 params，path 用相对文件名。提交导出 result 为 scenario.json，使用 ra3vm run 重放。评分方重建会话并核对导出和断言。

保留未指定修改的题面文件。交回整个目录，另附 record.json，包含 claim（pass、fail 或 unknown），有要求时增加 answer。命令输出和临时文件保存至目录外。
