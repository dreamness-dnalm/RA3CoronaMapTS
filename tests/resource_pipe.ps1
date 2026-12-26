$ErrorActionPreference = 'Stop'
$name = 'ra3ts-' + [guid]::NewGuid().ToString('N')
$acl = [System.IO.Pipes.PipeSecurity]::new()
$acl.AddAccessRule([System.IO.Pipes.PipeAccessRule]::new([System.Security.Principal.WindowsIdentity]::GetCurrent().User,'FullControl','Allow'))
$pipe = [System.IO.Pipes.NamedPipeServerStream]::new($name,'InOut',1,'Byte','Asynchronous',4096,4096,$acl)
[Console]::WriteLine("pipe://$name")
try {
    foreach ($id in 'TestTank','Expired') {
        if (!$pipe.WaitForConnectionAsync().Wait(15000)) { throw 'connect timeout' }
        $utf8 = [System.Text.UTF8Encoding]::new($false)
        $reader = [System.IO.StreamReader]::new($pipe,$utf8,$false,4096,$true)
        $writer = [System.IO.StreamWriter]::new($pipe,$utf8,4096,$true)
        $writer.NewLine = [char]10
        $writer.AutoFlush = $true
        foreach ($method in 'resource.open','resource.get','resource.close') {
            $q = $reader.ReadLine() | ConvertFrom-Json
            if ($q.method -ne $method -or $q.jsonrpc -ne '2.0') { throw 'method' }
            $reply = @{jsonrpc='2.0';id=$q.id}
            if ($method -eq 'resource.open') {
                $reply.result = @{schemaVersion=1;sessionId='s';modFingerprint='fake';revision='1'}
            } elseif ($q.params.sessionId -ne 's') { throw 'session' }
            elseif ($method -eq 'resource.close') { $reply.result = @{} }
            elseif ($q.params.id -ne $id -or $q.params.type -ne 'GameObject') { throw 'query' }
            elseif ($id -eq 'Expired') { $reply.error = @{code=-32001;message='expired'} }
            else { $reply.result = @{id=$id;exists=$true;fields=@{maxHealth=500};missingFields=@('speed')} }
            $writer.WriteLine(($reply | ConvertTo-Json -Compress -Depth 6))
            if ($reply.error) { break }
        }
        $writer.Dispose()
        $reader.Dispose()
        $pipe.Disconnect()
    }
} finally { $pipe.Dispose() }
