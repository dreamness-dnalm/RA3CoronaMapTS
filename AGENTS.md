## 超级地编本机开发安装
按用户要求，每轮 ra3ts、RA3VM、Viewer 或超级地编工具集成开发完成后，由主协调者在所有相关修改合并后执行一次本机安装并核对结果。并行子任务不要同时部署。PowerShell 命令如下。

```powershell
$config = Get-Content "$env:LOCALAPPDATA/RA3SuperWB/dev-tools.json" -Raw -Encoding UTF8 | ConvertFrom-Json
python (Join-Path $config.ts 'tools/install_superwb.py')
if ($LASTEXITCODE) { throw 'SuperWB 本机安装失败' }
```

脚本读取 RA3VM 工作树中与 ra3ts 同版本的 ra3vm 与 ra3viewer，走联合打包流程，把同一份内部联合包同步到版本化用户目录和编辑器宿主旁的 tools/ra3，验证清单及联合断言。不要再解压仅含编译器的旧 ZIP，也不要事后手工拷 viewer 或改 lock。若本机尚无配置，在 ra3ts 仓库运行 `python tools/install_superwb.py --vm <RA3VM 0.2.6 工作树> --editor <超级地编实际宿主exe>`，需已有配套 Z3 和许可证。此流程仅用于本机内部测试，不对外分发。
