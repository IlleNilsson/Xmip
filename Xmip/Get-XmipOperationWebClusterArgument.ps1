#requires -Version 7.7.0

Set-StrictMode -Version Latest

function Get-XmipOperationWebClusterArgument {
    <#
        .SYNOPSIS
            How a web host is told which clusters to read: one surface per
            cluster, each of its own kind. Pure.

        .DESCRIPTION
            Microsoft.Extensions.Configuration reads --Xmip:Clusters:0:Surface
            with --Xmip:Clusters:0:Local, or with --Xmip:Clusters:0:Snapshot, as
            the list Xmip.Surface's SurfaceChoice.OpenAll opens: one surface per
            cluster, in the order Get-XmipOperationCluster gives them. The list
            wins over the surface the host's own gui.toml names (the design
            approved 2026-11-12, section 3.4). Get-XmipOperationWeb reads it
            back from the host's command line.

        .PARAMETER Local
            The local endpoint of each node to follow, one cluster each. A node
            that gathers its cluster's view answers for the whole cluster.

        .PARAMETER Snapshot
            The full path of each snapshot to read, one cluster each.
    #>
    [CmdletBinding()]
    [OutputType([string[]])]
    param(
        [Parameter()]
        [AllowEmptyCollection()]
        [string[]] $Local = @(),

        [Parameter()]
        [AllowEmptyCollection()]
        [string[]] $Snapshot = @()
    )

    [object[]] $clusters = @(Get-XmipOperationCluster -Local $Local -Snapshot $Snapshot)

    for ([int] $at = 0; $at -lt $clusters.Count; $at++) {
        foreach ($key in @($clusters[$at].Keys)) {
            "--Xmip:Clusters:${at}:$key=$($clusters[$at][$key])"
        }
    }
}

function Get-XmipOperationCluster {
    <#
        .SYNOPSIS
            The clusters an operator host is told to read, one surface each,
            in the order it opens them: each node's local endpoint, then each
            snapshot. Pure.

        .DESCRIPTION
            Each is a table of the [Xmip] Clusters list the web host's and the
            Desktop's gui.toml both take (SurfaceChoice.OpenAll): Surface,
            then Local or Snapshot. The web host is handed them as arguments
            (Get-XmipOperationWebClusterArgument), the Desktop operations app
            in its deployed gui.toml (Set-XmipOperationDesktopDocument), so
            the two hosts over one call read the same clusters.

        .PARAMETER Local
            The local endpoint of each node to follow, one cluster each.

        .PARAMETER Snapshot
            The path of each snapshot to read, one cluster each.
    #>
    [CmdletBinding()]
    [OutputType([System.Collections.Specialized.OrderedDictionary])]
    param(
        [Parameter()]
        [AllowEmptyCollection()]
        [string[]] $Local = @(),

        [Parameter()]
        [AllowEmptyCollection()]
        [string[]] $Snapshot = @()
    )

    foreach ($endpoint in $Local) {
        [ordered]@{ Surface = 'local'; Local = $endpoint }
    }

    foreach ($path in $Snapshot) {
        [ordered]@{ Surface = 'snapshot'; Snapshot = $path }
    }
}

function Test-XmipOperationRoll {
    <#
        .SYNOPSIS
            Whether an operator host over these snapshots follows a System
            Tests roll: one of them is under the System Tests' area. Such a
            host is a test's and is told the System Tests' fake directory,
            the web host and the Desktop operations app alike (ADR-0009,
            amendments 2026-09-14 and 2026-10-06; ADR-0028, amendment
            2026-12-05).

        .PARAMETER Snapshot
            The full path of each snapshot the host reads.
    #>
    [CmdletBinding()]
    [OutputType([bool])]
    param(
        [Parameter()]
        [AllowEmptyCollection()]
        [string[]] $Snapshot = @()
    )

    [string] $area = [System.IO.Path]::GetFullPath((Get-XmipSystemTestLayout).Area)
    $under = [System.StringComparison]::OrdinalIgnoreCase

    return @($Snapshot | Where-Object { $_.StartsWith($area, $under) }).Count -gt 0
}
