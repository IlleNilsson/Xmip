#requires -PSEdition Core
#requires -Version 7.7.0

<#
.SYNOPSIS
    The web host started over the clusters an operator names: what
    Start-XmipOperationWeb does without -Desktop.

.DESCRIPTION
    Start-XmipOperationWeb gathers what it is told to read and decides what
    both hosts share — the clusters, whether they are a roll's — and hands
    the web host's own to this door: its address and TLS, the tester's
    subject, its build, its console kept under .local-work/web and its start
    audited with its pid (ADR-0062). Start-XmipOperationDesktop is the
    Desktop operations app's door beside it.

    Style: doc/governance/powershell-style.md
#>


function Start-XmipOperationWebHost {
    <#
        .SYNOPSIS
            Builds and starts the web host, detached, over the clusters named;
            returns the Xmip.Web object for it with -PassThru.

        .PARAMETER Url
            Where it binds, as Start-XmipOperationWeb resolved it.

        .PARAMETER Certificate
            The PEM certificate chain it presents, or empty for its document's.

        .PARAMETER PrivateKey
            The PEM private key of -Certificate, or empty.

        .PARAMETER TrustAnchor
            The PEM anchors a caller's certificate must reach, or empty.

        .PARAMETER Tester
            The person the System Tests' tester is, or empty.

        .PARAMETER Local
            The local endpoint of each node to follow, one cluster each.

        .PARAMETER Snapshot
            The full path of each snapshot to read, one cluster each.

        .PARAMETER Roll
            A snapshot is a System Tests roll's.

        .PARAMETER PassThru
            Return the Xmip.Web object for the host started.
    #>
    [CmdletBinding(SupportsShouldProcess)]
    [OutputType('Xmip.Web')]
    param(
        [Parameter(Mandatory)]
        [string] $Url,

        [Parameter()]
        [AllowEmptyString()]
        [string] $Certificate = '',

        [Parameter()]
        [AllowEmptyString()]
        [string] $PrivateKey = '',

        [Parameter()]
        [AllowEmptyString()]
        [string] $TrustAnchor = '',

        [Parameter()]
        [AllowEmptyString()]
        [string] $Tester = '',

        [Parameter()]
        [AllowEmptyCollection()]
        [string[]] $Local = @(),

        [Parameter()]
        [AllowEmptyCollection()]
        [string[]] $Snapshot = @(),

        [Parameter()]
        [switch] $Roll,

        [Parameter()]
        [switch] $PassThru
    )

    $layout = Get-XmipSystemTestLayout
    [string[]] $arguments = @("--Kestrel:Endpoints:Http:Url=$Url")

    # What the host presents and trusts, named here or left to its document
    # (ADR-0063 clause 1). Whether an address may be bound plain is the
    # host's to decide, by the one rule in Xmip.Surface; it refuses before
    # it listens and says why in its audit.
    foreach ($pair in @(
            @{ Key = 'Xmip:Certificate'; Path = $Certificate }
            @{ Key = 'Xmip:PrivateKey'; Path = $PrivateKey }
            @{ Key = 'Xmip:TrustAnchor'; Path = $TrustAnchor }
        )) {
        if ($pair.Path) {
            [string] $full = (Resolve-Path -LiteralPath $pair.Path).ProviderPath
            $arguments += "--$($pair.Key)=$full"
        }
    }

    # One surface per cluster, each of its own kind: every node's local
    # endpoint and every snapshot, the list winning over gui.toml's.
    $arguments += @(Get-XmipOperationWebClusterArgument -Local $Local -Snapshot $Snapshot)

    # Over a roll the host says it is a test's in its declaration (ADR-0053),
    # and is told the tester directory and the tester's subject.
    if ($Roll) {
        $arguments += '--Xmip:Purpose=test'
        $arguments += '--Xmip:Directory=tester'

        if ($Tester) {
            $arguments += "--Xmip:Tester=CN=$($Tester.Trim())"
        }
    }

    [string[]] $reads = @($Local) + @($Snapshot)
    [string] $over = ''

    if ($reads.Count -gt 0) {
        $over = " over $($reads -join ', ')"
    }

    if (-not $PSCmdlet.ShouldProcess("the Xmip web monitor at $Url", "Start$over")) {
        return
    }

    Assert-XmipOperationWebFree -Url $Url

    # Over a roll, https under the System Tests' authority, the host's
    # certificate issued anew, unless the call named its own.
    if ($Roll -and $Url.StartsWith('https:') -and -not $Certificate) {
        $kept = Initialize-XmipSystemTestAuthority -Folder $layout.Authority -Confirm:$false
        $arguments += "--Xmip:Certificate=$($kept.Certificate)"
        $arguments += "--Xmip:PrivateKey=$($kept.PrivateKey)"

        if (-not $TrustAnchor) {
            $arguments += "--Xmip:TrustAnchor=$($kept.TrustAnchor)"
        }
    }

    Build-XmipOperationWeb -Root $layout.Root

    $launch = @{
        FilePath         = $layout.Web
        ArgumentList     = $arguments
        WorkingDirectory = Split-Path -Parent $layout.Web
        PassThru         = $true
    }

    # The host's own output is kept beside its run, as a roll's is: a host
    # that dies at start says why in a file, not on a console nobody kept
    # (ADR-0062, the failure that prompted it). Named for the start time,
    # since Start-Process wants the file named before the pid exists.
    [string] $area = (Get-XmipEstateLayout -Root $layout.Root).Web
    Initialize-XmipAudit
    Initialize-XmipRuntimeDirectory
    $null = New-Item -ItemType Directory -Path $area -Force
    [string] $stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
    $launch.RedirectStandardOutput = Join-Path -Path $area -ChildPath "web-$stamp.log"
    $launch.RedirectStandardError = Join-Path -Path $area -ChildPath "web-$stamp.err"

    $process = Start-XmipHiddenProcess -Launch $launch
    Write-Verbose "web monitor starting at $Url as pid $($process.Id)"
    Write-XmipAudit -Action 'Start-XmipOperationWeb' -Phase Begin -Property @{
        Id       = $process.Id
        Url      = $Url
        Local    = $Local -join ', '
        Snapshot = $Snapshot -join ', '
        Log      = $launch.RedirectStandardOutput
    }

    if ($PassThru) {
        return ConvertTo-XmipOperationWeb -Process $process
    }
}
