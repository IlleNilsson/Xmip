#requires -PSEdition Core
#requires -Version 7.7.0

<#
.SYNOPSIS
    Regenerating the estate's generated documents at the start of a landing,
    and the workspace's Cargo.lock where the landing verifies.

.DESCRIPTION
    The estate map and the decision index are views of the tree (ADR-0060,
    ADR-0020 clause 5), and test/ byte-compares each with what its generator
    produces. The map was regenerated when the landing pinned, after test/ had
    already run against the tree, so a landing whose sources changed a line
    count failed EstateMap.Test.ps1 and stopped; four landings did on
    2026-10-13. Regenerated before verification starts, the committed map is
    true of the tree being landed, and the pin commits it with the rest.

    The workspace's Cargo.lock is committed with the root, and a landing
    moves it to the latest release of every dependency before it verifies,
    so every check builds the lock the pin commits (ADR-0016, amendment
    2026-12-02).

    Style: doc/governance/powershell-style.md
#>


function Update-XmipGeneratedDocument {
    <#
        .SYNOPSIS
            Regenerates doc/architecture/estate-map.md and doc/decision/README.md
            from the working tree, and with -Lock moves the workspace's
            Cargo.lock to the latest releases, before a landing reads what
            changed.

        .DESCRIPTION
            Called once, by Publish-XmipChange, before it reads the estate, so
            both the landing and the -Pin repair path commit a map true of
            what they pin, and a landing that verifies commits the lock it
            verified. A document or a lock that will not generate warns rather
            than stopping the landing: test/ then says what is wrong with a
            document, and the checks build the lock as it is, which is what
            the pin commits.

        .PARAMETER RepositoryRoot
            The Xmip working tree.

        .PARAMETER Lock
            Also run `cargo update` in the workspace, so its Cargo.lock holds
            the latest release of every dependency, the floor (CONTRIBUTING,
            *While Xmip is designed, everything is the latest release*). A
            landing that verifies asks it; -Pin and -NoVerify do not, since
            each would commit a lock nothing built.
    #>
    [CmdletBinding(SupportsShouldProcess)]
    [OutputType([void])]
    param(
        [Parameter(Mandatory)]
        [string] $RepositoryRoot,

        [Parameter()]
        [switch] $Lock
    )

    try {
        New-XmipEstateMap -Root $RepositoryRoot -Save | Out-Null
    }
    catch {
        Write-Warning "The estate map was not regenerated: $($_.Exception.Message)"
    }

    [string] $decision = Join-Path -Path $RepositoryRoot -ChildPath 'doc/decision'

    try {
        New-XmipDecisionIndex -DecisionRoot $decision -Save | Out-Null
    }
    catch {
        Write-Warning "The decision index was not regenerated: $($_.Exception.Message)"
    }

    [string] $manifest = Join-Path -Path $RepositoryRoot -ChildPath 'Cargo.toml'

    if (-not $Lock -or -not $PSCmdlet.ShouldProcess($manifest, 'cargo update')) {
        return
    }

    Write-Host 'Moving the workspace''s Cargo.lock to the latest releases...' -ForegroundColor Cyan
    [hashtable] $update = @{
        Tool     = 'cargo'
        Argument = @('update', '--manifest-path', $manifest)
        Prefix   = '     cargo| '
    }

    if (-not (Invoke-XmipTool @update).Passed) {
        Write-Warning ('The workspace''s Cargo.lock was not updated; the landing verifies ' +
            'and commits it as it is.')
    }
}
