#requires -PSEdition Core
#requires -Version 7.7.0

<#
.SYNOPSIS
    The start of a program the demo readiness check makes and ends itself:
    a language server (Test-XmipDemoExtension.ps1).

.DESCRIPTION
    A module file starts a process only behind a Start-* door (the owner,
    2026-09-12: nothing starts itself), and this is the check's. The server
    is audited as it starts, with its pid, as Start-XmipOperationWeb audits
    the host or the app it starts (ADR-0062), so a run that is killed
    mid-part still leaves a record of what it started. It is started by a
    person's Start-XmipTest -Suite Core.Demo alone, and the extension part
    ends it (ADR-0028, amendment 2026-11-10). The check starts the Desktop
    operations app as an operator does, through Start-XmipOperationWeb
    -Desktop (Start-XmipOperationDesktop.ps1; ADR-0028, amendment
    2026-12-05).

    Style: doc/governance/powershell-style.md
#>


function Start-XmipLanguageServer {
    <#
        .SYNOPSIS
            Starts a language server as an editor starts it, over stdio — its
            standard input and output redirected, no window — and returns
            the process at once. Whoever starts it ends it.

        .PARAMETER Path
            The server's executable.

        .PARAMETER Argument
            What the editor hands it on its command line: for xmip-lsp,
            --runtime and the runtime library it loads.
    #>
    [CmdletBinding(SupportsShouldProcess)]
    [OutputType([System.Diagnostics.Process])]
    param(
        [Parameter(Mandatory)]
        [string] $Path,

        [Parameter()]
        [AllowEmptyCollection()]
        [string[]] $Argument = @()
    )

    if (-not $PSCmdlet.ShouldProcess($Path, 'Start the language server over stdio')) {
        return
    }

    $start = [System.Diagnostics.ProcessStartInfo]::new($Path)

    foreach ($word in $Argument) {
        $start.ArgumentList.Add($word)
    }

    $start.UseShellExecute = $false
    $start.RedirectStandardInput = $true
    $start.RedirectStandardOutput = $true
    $start.CreateNoWindow = $true
    Initialize-XmipAudit
    Initialize-XmipRuntimeDirectory
    $server = [System.Diagnostics.Process]::Start($start)
    Write-XmipAudit -Action 'Start-XmipLanguageServer' -Phase Begin -Property @{
        Id       = $server.Id
        Program  = $Path
        Argument = $Argument -join ' '
    }

    return $server
}
