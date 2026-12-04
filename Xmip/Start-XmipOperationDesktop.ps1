#requires -PSEdition Core
#requires -Version 7.7.0

<#
.SYNOPSIS
    The Desktop operations app started over the clusters an operator names:
    what Start-XmipOperationWeb -Desktop does, and the demo readiness
    check's desktop part through it.

.DESCRIPTION
    The app takes nothing on its command line and reads gui.toml beside its
    executable (MauiProgram.Desktop.cs), so the start writes that deployed
    copy, never the source the build deploys it from: every key the
    source's, and in its [Xmip] table the clusters named, one surface each,
    as the web host is told them (Get-XmipOperationCluster); over a System
    Tests roll, Directory = "tester", the fake directory the web host is
    told there too, which allows the user the app runs as every role
    (ADR-0009, amendments 2026-09-14 and 2026-10-06; ADR-0028, amendment
    2026-12-05). A start over nothing writes the source's own. The copy
    stays as written until the next start, and the demo readiness check's
    stop part gives it back as the build deploys it. The app is the Windows
    build alone, as every build is for now (ADR-0014, amendment 2026-11-02).

    Style: doc/governance/powershell-style.md
#>


# The Desktop operations app's one framework while builds are Windows only.
[string] $script:XmipOperationDesktopFramework = 'net11.0-windows10.0.19041.0'


function Start-XmipOperationDesktop {
    <#
        .SYNOPSIS
            Builds the Desktop operations app, writes its deployed gui.toml to
            read the clusters named, starts it in its own folder and returns
            at once, its start audited with its pid (ADR-0062). REFUSED off
            Windows.

        .PARAMETER Local
            The local endpoint of each node to follow, one cluster each.

        .PARAMETER Snapshot
            The full path of each snapshot to read, one cluster each.

        .PARAMETER Roll
            A snapshot is a System Tests roll's: the app is told the System
            Tests' tester directory.

        .PARAMETER PassThru
            Return the Xmip.Desktop object for the app started.
    #>
    [CmdletBinding(SupportsShouldProcess)]
    [OutputType('Xmip.Desktop')]
    param(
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

    if (-not $IsWindows) {
        throw ('REFUSED. The Desktop operations app is built for Windows alone, as every ' +
            'build is for now; this machine is not Windows.')
    }

    [string[]] $reads = @($Local) + @($Snapshot)
    [string] $over = 'over its own gui.toml'

    if ($reads.Count -gt 0) {
        $over = "over $($reads -join ', ')"
    }

    if (-not $PSCmdlet.ShouldProcess('the Desktop operations app', "Build and start $over")) {
        return
    }

    $layout = Get-XmipSystemTestLayout
    [string] $program = Build-XmipOperationDesktop -Project $layout.Desktop
    [string] $folder = Split-Path -Path $program -Parent
    [hashtable] $document = @{
        Source   = Join-Path -Path $layout.Desktop -ChildPath 'gui.toml'
        Deployed = Join-Path -Path $folder -ChildPath 'gui.toml'
        Local    = $Local
        Snapshot = $Snapshot
        Roll     = $Roll
    }
    Set-XmipOperationDesktopDocument @document -Confirm:$false

    Initialize-XmipAudit
    Initialize-XmipRuntimeDirectory
    $process = Start-Process -FilePath $program -WorkingDirectory $folder -PassThru
    Write-XmipAudit -Action 'Start-XmipOperationWeb' -Phase Begin -Property @{
        Id       = $process.Id
        Program  = $program
        Document = $document.Deployed
        Local    = $Local -join ', '
        Snapshot = $Snapshot -join ', '
    }
    Write-Verbose "the Desktop operations app starting as pid $($process.Id), $over"

    if (-not $PassThru) {
        return
    }

    return [PSCustomObject]@{
        PSTypeName = 'Xmip.Desktop'
        Id         = $process.Id
        Program    = $program
        Document   = $document.Deployed
        Source     = $document.Source
        Directory  = $(if ($Roll) { 'tester' } else { '' })
        Local      = @($Local)
        Snapshot   = @($Snapshot)
        StartTime  = $process.StartTime
        Process    = $process
    }
}


function Build-XmipOperationDesktop {
    <#
        .SYNOPSIS
            Builds the Desktop operations app and returns the program the
            build wrote; throws with the build's first error.

        .DESCRIPTION
            dotnet build -t:Build -getProperty:TargetPath says where the build
            put the app once it has built, so the start names no output folder
            of its own; the program is that assembly's executable beside it.
            The target is named because -getProperty without one evaluates
            the project and builds nothing (found 2026-12-04: a fresh clone's
            Core.Demo had no app to start).

        .PARAMETER Project
            The app's project folder.
    #>
    [CmdletBinding()]
    [OutputType([string])]
    param(
        [Parameter(Mandatory)]
        [string] $Project
    )

    [string[]] $building = @(
        'build', $Project, '-f', $script:XmipOperationDesktopFramework, '--nologo'
        '-t:Build', '-getProperty:TargetPath'
    )
    [pscustomobject] $built = Invoke-XmipTool -Tool dotnet -Argument $building -Output Keep
    [string[]] $said = @($built.Said | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })

    if (-not $built.Passed) {
        [string] $first = @($said | Where-Object { $_ -match '\berror\b' }) +
            @($said) | Select-Object -First 1

        throw "the Desktop operations app did not build: $first"
    }

    [string] $target = Select-XmipBuiltTarget -Said $said
    [string] $program = ''

    if ($target -ne '') {
        $program = [System.IO.Path]::ChangeExtension($target, '.exe')
    }

    if ($target -eq '' -or -not (Test-Path -LiteralPath $program -PathType Leaf)) {
        throw ("the Desktop operations app built, and dotnet named no program that is " +
            "there ('$program'); it said: $($said -join ' | ')")
    }

    return $program
}


function Select-XmipBuiltTarget {
    <#
        .SYNOPSIS
            The assembly dotnet build -t:Build -getProperty:TargetPath named, from
            every line it said: the last that is a whole, rooted path to a
            .dll that is there; empty where none is.

        .DESCRIPTION
            Invoke-XmipTool keeps standard error in the same lines, so a
            warning or a notice — MSBuild's, or the SDK's about workloads —
            may come before or after the value and is never taken for it.

        .PARAMETER Said
            dotnet's lines.
    #>
    [CmdletBinding()]
    [OutputType([string])]
    param(
        [Parameter(Mandatory)]
        [AllowEmptyCollection()]
        [string[]] $Said
    )

    [string[]] $paths = @(
        $Said | ForEach-Object { "$_".Trim() } | Where-Object {
            $_.EndsWith('.dll', [System.StringComparison]::OrdinalIgnoreCase) -and
                [System.IO.Path]::IsPathFullyQualified($_) -and
                (Test-Path -LiteralPath $_ -PathType Leaf)
        }
    )

    return $(if ($paths.Count -gt 0) { $paths[-1] } else { '' })
}


function Set-XmipOperationDesktopDocument {
    <#
        .SYNOPSIS
            Writes the app's deployed gui.toml from the source the build
            deploys it from: every key the source's, and in its [Xmip] table
            the clusters named as Clusters, one surface each, which the app
            opens before the source's Surface, and Directory = "tester" over
            a roll. Over nothing it is the source's own. REFUSED where the
            two paths are one file.

        .PARAMETER Source
            The gui.toml the build deploys.

        .PARAMETER Deployed
            The copy beside the app's executable, which the app reads.

        .PARAMETER Local
            The local endpoint of each node to follow, one cluster each.

        .PARAMETER Snapshot
            Each snapshot to read, one cluster each; written by its full path.

        .PARAMETER Roll
            A snapshot is a System Tests roll's.
    #>
    [CmdletBinding(SupportsShouldProcess)]
    [OutputType([void])]
    param(
        [Parameter(Mandatory)]
        [string] $Source,

        [Parameter(Mandatory)]
        [string] $Deployed,

        [Parameter()]
        [AllowEmptyCollection()]
        [string[]] $Local = @(),

        [Parameter()]
        [AllowEmptyCollection()]
        [string[]] $Snapshot = @(),

        [Parameter()]
        [switch] $Roll
    )

    if (Test-XmipSamePath -Left $Source -Right $Deployed) {
        throw ("REFUSED. $Deployed is the source gui.toml; the start writes the deployed " +
            'copy beside the program, never the source.')
    }

    # Copied key by key, whichever shape PSToml returned (Read-XmipToml).
    $document = ConvertTo-XmipTomlTable -Node (Read-XmipToml -Path $Source)

    if ($document['Xmip'] -isnot [System.Collections.IDictionary]) {
        $document['Xmip'] = [ordered]@{}
    }

    # The key before the list of tables, so no writer can take it for the
    # last table's.
    if ($Roll) {
        $document['Xmip']['Directory'] = 'tester'
    }

    [string[]] $full = @($Snapshot | ForEach-Object { [System.IO.Path]::GetFullPath($_) })
    [object[]] $clusters = @(Get-XmipOperationCluster -Local $Local -Snapshot $full)

    if ($clusters.Count -gt 0) {
        $document['Xmip']['Clusters'] = $clusters
    }

    if ($PSCmdlet.ShouldProcess($Deployed, "Write from $Source")) {
        Write-XmipToml -Path $Deployed -Value $document
    }
}
