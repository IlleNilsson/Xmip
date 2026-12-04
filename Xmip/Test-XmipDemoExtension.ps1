#requires -PSEdition Core
#requires -Version 7.7.0

<#
.SYNOPSIS
    The demo readiness check's extension part: the VS Code extension's VSIX,
    its language server, xmip-lsp, and the runtime library the server loads,
    xmip-core-operate's, built, and the server answering an initialize
    request and validating the Reference Environment through that library
    over stdio.

.DESCRIPTION
    The VSIX is Build-XmipService -Extension VsCode's. The server is built as
    the extension's README builds it, cargo in the extension's own crate,
    by the one build a roll's binaries are built by (Invoke-XmipCargoBuild,
    in the estate's one workspace, every estate crate its working tree), and
    found where cargo says it wrote it, so CARGO_TARGET_DIR moves it and nothing
    here guesses. The runtime library is built from this tree as the estate's
    tooling builds it (Build-XmipRuntimeLibrary -Fresh), where cargo builds,
    the path the extension's xmip.runtime.library setting names. Then the
    server is started as the extension starts it, told that library
    (Start-XmipLanguageServer, audited), asked what the Language Server
    Protocol asks first, and asked to validate the Reference Environment,
    the file the demo opens, which loads the library; it answers with its
    capabilities and then with the library that answered, and is shut down
    and told to exit as an editor does (Test-XmipLanguageServer; ADR-0028,
    amendments 2026-11-10 and 2026-12-05).

    Style: doc/governance/powershell-style.md
#>


function Test-XmipDemoExtension {
    <#
        .SYNOPSIS
            Builds the VS Code extension, its language server and the runtime
            library the server loads, and asks the server to initialize and
            to validate the Reference Environment through that library;
            returns what it found in words, or throws why not.

        .PARAMETER Run
            The run, from New-XmipDemoState. Nothing of this part outlives
            it, so nothing is launched into it.
    #>
    [CmdletBinding()]
    [OutputType([string])]
    param(
        [Parameter(Mandatory)]
        [System.Collections.IDictionary] $Run
    )

    $built = Build-XmipService -Extension VsCode -ErrorAction Stop | Select-Object -Last 1

    if ($null -eq $built -or -not (Test-Path -LiteralPath $built.Path -PathType Leaf)) {
        throw 'Build-XmipService -Extension VsCode wrote no VSIX.'
    }

    $layout = Get-XmipSystemTestLayout
    [string] $server = Build-XmipDemoServer
    [string] $library = Build-XmipRuntimeLibrary -Root $layout.Root -Fresh

    if (-not (Test-Path -LiteralPath $library -PathType Leaf)) {
        throw "xmip-core-operate's runtime library built, and is not at $library."
    }

    [hashtable] $asking = @{
        Path     = $server
        Runtime  = $library
        Document = $layout.Configuration
    }
    [string] $answered = Test-XmipLanguageServer @asking

    return "the VSIX is $($built.Path); xmip-lsp, $server, $answered"
}


function Build-XmipDemoServer {
    <#
        .SYNOPSIS
            Builds xmip-lsp and returns the executable cargo wrote; throws
            with cargo's first error.
    #>
    [CmdletBinding()]
    [OutputType([string])]
    param()

    [hashtable] $building = @{
        Directory = (Get-XmipSystemTestLayout).Extension
        Argument  = @('--bin', 'xmip-lsp', '--message-format=json-render-diagnostics')
    }
    [pscustomobject] $built = Invoke-XmipCargoBuild @building

    if (-not $built.Passed) {
        [string] $first = @($built.Said | Where-Object { $_ -match '^error' }) +
            @($built.Said) | Select-Object -First 1

        throw "xmip-lsp did not build: $first"
    }

    [string] $server = Get-XmipCargoExecutable -Said $built.Said -Name 'xmip-lsp'

    if ($server -eq '' -or -not (Test-Path -LiteralPath $server -PathType Leaf)) {
        throw "xmip-lsp built, and cargo names no executable of it that is there ('$server')."
    }

    return $server
}


function Get-XmipCargoExecutable {
    <#
        .SYNOPSIS
            The executable cargo says it wrote for a binary target, from what
            cargo --message-format=json said; empty where it said none. Pure.

        .PARAMETER Said
            cargo's lines.

        .PARAMETER Name
            The binary target's name.
    #>
    [CmdletBinding()]
    [OutputType([string])]
    param(
        [Parameter(Mandatory)]
        [AllowEmptyCollection()]
        [string[]] $Said,

        [Parameter(Mandatory)]
        [string] $Name
    )

    [string] $found = ''

    foreach ($line in @($Said | Where-Object { $_ -match '^\{"reason":"compiler-artifact"' })) {
        [hashtable] $artifact = $line | ConvertFrom-Json -AsHashtable

        if ($artifact['target']['name'] -eq $Name -and $artifact['executable']) {
            $found = [string] $artifact['executable']
        }
    }

    return $found
}
