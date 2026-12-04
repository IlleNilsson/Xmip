#requires -PSEdition Core
#requires -Version 7.7.0

<#
.SYNOPSIS
    A language server asked as an editor asks it: started over stdio,
    asked to initialize, asked to validate a document through the runtime
    library it was told, and shut down.

.DESCRIPTION
    The demo readiness check's extension part asks xmip-lsp this way
    (Test-XmipDemoExtension.ps1). The server loads no library on its own:
    it loads the one --runtime names, as the extension passes its
    xmip.runtime.library setting, and only when a document first needs the
    runtime, so the check asks it to validate the Reference Environment, the
    file the demo opens, and the answer names the library that answered
    (ADR-0028, amendment 2026-12-05). The messages are the Language Server
    Protocol's, framed by Content-Length.

    Style: doc/governance/powershell-style.md
#>


# How long the language server is given to answer before the check says it
# did not. An answer is milliseconds; how long it took is said either way.
[timespan] $script:XmipDemoServerWait = [timespan]::FromSeconds(10)


function Test-XmipLanguageServer {
    <#
        .SYNOPSIS
            Starts a language server over stdio with the runtime library it is
            to load, asks it to initialize and to validate a document, and
            shuts it down; returns what it answered in words, or throws what
            it answered instead, or that it did not.

        .PARAMETER Path
            The server's executable.

        .PARAMETER Runtime
            The runtime library the server is told to load, --runtime.

        .PARAMETER Document
            The configuration it is asked to validate.

        .PARAMETER Wait
            How long it is given to answer each request.
    #>
    [CmdletBinding()]
    [OutputType([string])]
    param(
        [Parameter(Mandatory)]
        [string] $Path,

        [Parameter(Mandatory)]
        [string] $Runtime,

        [Parameter(Mandatory)]
        [string] $Document,

        [Parameter()]
        [timespan] $Wait = $script:XmipDemoServerWait
    )

    $server = Start-XmipLanguageServer -Path $Path -Argument @('--runtime', $Runtime)

    try {
        [System.IO.Stream] $told = $server.StandardInput.BaseStream
        [System.IO.Stream] $heard = $server.StandardOutput.BaseStream
        [hashtable] $asked = @{
            jsonrpc = '2.0'; id = 1; method = 'initialize'
            params  = @{ processId = $PID; rootUri = $null; capabilities = @{} }
        }
        [System.Diagnostics.Stopwatch] $clock = [System.Diagnostics.Stopwatch]::StartNew()
        Write-XmipLspFrame -Stream $told -Message $asked
        [hashtable] $answer = Read-XmipLspAnswer -Stream $heard -Id 1 -Wait $Wait
        [int] $took = [int] $clock.Elapsed.TotalMilliseconds

        if ($null -eq $answer['result'] -or $null -eq $answer['result']['capabilities']) {
            [string] $said = ConvertTo-Json -InputObject $answer -Depth 8 -Compress
            throw "it answered initialize without its capabilities: $said"
        }

        [hashtable] $validating = @{
            Told     = $told
            Heard    = $heard
            Runtime  = $Runtime
            Document = $Document
            Wait     = $Wait
        }
        [string] $loaded = Test-XmipLanguageServerRuntime @validating

        [hashtable] $shutdown = @{ jsonrpc = '2.0'; id = 3; method = 'shutdown' }
        Write-XmipLspFrame -Stream $told -Message $shutdown
        $null = Read-XmipLspAnswer -Stream $heard -Id 3 -Wait $Wait
        Write-XmipLspFrame -Stream $told -Message @{ jsonrpc = '2.0'; method = 'exit' }
        [bool] $ended = $server.WaitForExit([int] $Wait.TotalMilliseconds)
        [string] $exit = if ($ended) {
            "exited $($server.ExitCode) when told to exit"
        }
        else {
            'did not exit when told to'
        }

        return "answered initialize in $took ms, $loaded, and $exit"
    }
    finally {
        if (-not $server.HasExited) {
            $server.Kill($true)
        }

        $server.Dispose()
    }
}


function Test-XmipLanguageServerRuntime {
    <#
        .SYNOPSIS
            Asks a started server to validate a document, xmip/validate, which
            loads the runtime library it was told the first time; returns
            "loaded <library> and validated <file> with it in <ms> ms: <the
            runtime's verdict>", or throws that it loaded none, or another.

        .PARAMETER Told
            The server's standard input.

        .PARAMETER Heard
            The server's standard output.

        .PARAMETER Runtime
            The runtime library it was told to load.

        .PARAMETER Document
            The configuration it is asked to validate.

        .PARAMETER Wait
            How long it is given to answer.
    #>
    [CmdletBinding()]
    [OutputType([string])]
    param(
        [Parameter(Mandatory)]
        [System.IO.Stream] $Told,

        [Parameter(Mandatory)]
        [System.IO.Stream] $Heard,

        [Parameter(Mandatory)]
        [string] $Runtime,

        [Parameter(Mandatory)]
        [string] $Document,

        [Parameter(Mandatory)]
        [timespan] $Wait
    )

    [string] $file = [System.IO.Path]::GetFileName($Document)
    [hashtable] $asked = @{
        jsonrpc = '2.0'; id = 2; method = 'xmip/validate'
        params  = @{ text = (Get-Content -Raw -LiteralPath $Document) }
    }
    [System.Diagnostics.Stopwatch] $clock = [System.Diagnostics.Stopwatch]::StartNew()
    Write-XmipLspFrame -Stream $Told -Message $asked
    [hashtable] $answer = Read-XmipLspAnswer -Stream $Heard -Id 2 -Wait $Wait
    [int] $took = [int] $clock.Elapsed.TotalMilliseconds

    if ($answer.ContainsKey('error')) {
        throw ("it did not load the runtime library $Runtime to validate $($file): " +
            "$($answer['error']['message'])")
    }

    [string] $from = [string] $answer['result']['runtime']

    if (-not (Test-XmipSamePath -Left $from -Right $Runtime)) {
        throw "it validated $file with the runtime library '$from', not $Runtime"
    }

    [string[]] $problems = @(
        "$($answer['result']['report'])" -split "`r?`n" |
            Where-Object { -not [string]::IsNullOrWhiteSpace($_) }
    )
    [string] $verdict = 'valid'

    if (-not $answer['result']['valid']) {
        $verdict = "$($problems.Count) problem(s), the first: $($problems | Select-Object -First 1)"
    }

    return "loaded $Runtime and validated $file with it in $took ms: $verdict"
}


function Write-XmipLspFrame {
    <#
        .SYNOPSIS
            Writes one Language Server Protocol message: Content-Length, the
            blank line, and the JSON-RPC body in UTF-8.

        .PARAMETER Stream
            Where it is written: a server's standard input.

        .PARAMETER Message
            The JSON-RPC message.
    #>
    [CmdletBinding()]
    [OutputType([void])]
    param(
        [Parameter(Mandatory)]
        [System.IO.Stream] $Stream,

        [Parameter(Mandatory)]
        [System.Collections.IDictionary] $Message
    )

    [byte[]] $body = [System.Text.Encoding]::UTF8.GetBytes(
        (ConvertTo-Json -InputObject $Message -Depth 8 -Compress))
    [byte[]] $head = [System.Text.Encoding]::ASCII.GetBytes(
        "Content-Length: $($body.Length)`r`n`r`n")

    $Stream.Write($head, 0, $head.Length)
    $Stream.Write($body, 0, $body.Length)
    $Stream.Flush()
}


function Read-XmipLspFrame {
    <#
        .SYNOPSIS
            Reads one Language Server Protocol message and returns its body;
            throws where none is framed, the stream ends, or -Wait passes.

        .PARAMETER Stream
            Where it is read: a server's standard output.

        .PARAMETER Wait
            How long the whole message may take.
    #>
    [CmdletBinding()]
    [OutputType([string])]
    param(
        [Parameter(Mandatory)]
        [System.IO.Stream] $Stream,

        [Parameter(Mandatory)]
        [timespan] $Wait
    )

    [System.Diagnostics.Stopwatch] $clock = [System.Diagnostics.Stopwatch]::StartNew()
    [System.IO.MemoryStream] $header = [System.IO.MemoryStream]::new()
    [byte[]] $byte = [byte[]]::new(1)
    [string] $ended = "`r`n`r`n"

    while (-not [System.Text.Encoding]::ASCII.GetString($header.ToArray()).EndsWith($ended)) {
        Read-XmipStreamFully -Stream $Stream -Buffer $byte -Clock $clock -Wait $Wait
        $header.WriteByte($byte[0])
    }

    [string] $said = [System.Text.Encoding]::ASCII.GetString($header.ToArray())

    if ($said -notmatch '(?im)^Content-Length:\s*(\d+)\s*$') {
        throw "it framed no Content-Length: $said"
    }

    [byte[]] $body = [byte[]]::new([int] $Matches[1])
    Read-XmipStreamFully -Stream $Stream -Buffer $body -Clock $clock -Wait $Wait

    return [System.Text.Encoding]::UTF8.GetString($body)
}


function Read-XmipLspAnswer {
    <#
        .SYNOPSIS
            Reads messages until the answer to one request, and returns it as
            a hashtable; what a server may send before it — a log message, a
            request of its own — is passed over. Throws where -Wait passes.

        .PARAMETER Stream
            Where it is read: a server's standard output.

        .PARAMETER Id
            The request's id.

        .PARAMETER Wait
            How long the answer may take, whatever comes before it.
    #>
    [CmdletBinding()]
    [OutputType([hashtable])]
    param(
        [Parameter(Mandatory)]
        [System.IO.Stream] $Stream,

        [Parameter(Mandatory)]
        [int] $Id,

        [Parameter(Mandatory)]
        [timespan] $Wait
    )

    [System.Diagnostics.Stopwatch] $clock = [System.Diagnostics.Stopwatch]::StartNew()

    while ($true) {
        [timespan] $left = $Wait - $clock.Elapsed

        if ($left -le [timespan]::Zero) {
            throw "it did not answer within $Wait."
        }

        [hashtable] $said = Read-XmipLspFrame -Stream $Stream -Wait $left |
            ConvertFrom-Json -AsHashtable
        [bool] $answers = $said.ContainsKey('id') -and $said['id'] -eq $Id

        # A request of the server's own carries an id and a method; an answer
        # carries no method.
        if ($answers -and -not $said.ContainsKey('method')) {
            return $said
        }
    }
}


function Read-XmipStreamFully {
    <#
        .SYNOPSIS
            Fills a buffer from a stream; throws where the stream ends first
            or the wait, measured on -Clock, passes.

        .PARAMETER Stream
            The stream.

        .PARAMETER Buffer
            What is filled, whole.

        .PARAMETER Clock
            Running since the wait began.

        .PARAMETER Wait
            How long the wait may take in all.
    #>
    [CmdletBinding()]
    [OutputType([void])]
    param(
        [Parameter(Mandatory)]
        [System.IO.Stream] $Stream,

        [Parameter(Mandatory)]
        [byte[]] $Buffer,

        [Parameter(Mandatory)]
        [System.Diagnostics.Stopwatch] $Clock,

        [Parameter(Mandatory)]
        [timespan] $Wait
    )

    [int] $filled = 0

    while ($filled -lt $Buffer.Length) {
        [int] $left = [int] ($Wait - $Clock.Elapsed).TotalMilliseconds
        $reading = $Stream.ReadAsync($Buffer, $filled, $Buffer.Length - $filled)

        if ($left -le 0 -or -not $reading.Wait($left)) {
            throw "it did not answer within $Wait."
        }

        if ($reading.Result -eq 0) {
            throw 'it closed its output before it answered.'
        }

        $filled += $reading.Result
    }
}
