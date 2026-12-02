#requires -PSEdition Core
#requires -Version 7.7.0

<#
    The estate is one Cargo workspace with one lock, the root's (ADR-0016,
    amendment 2026-11-20). Until 2026-12-02 the root's .gitignore kept it out
    of Git and the root's workflow resolved a lock of its own at every run,
    so a clone and a runner built versions no landing had verified. Now a
    landing that verifies moves it to the latest release of every dependency
    and commits it with the root, and every cargo step of a root workflow
    builds it with --locked (ADR-0016, amendment 2026-12-02; open problem
    246). A module keeps none: it builds only in the workspace.
#>

BeforeAll {
    . (Join-Path $PSScriptRoot 'Initialize-XmipTest.ps1')

    # A cargo command and its subcommand, wherever a workflow's line runs one.
    [string] $script:Cargo = '(?<![\w-])cargo\s+(?<command>[a-z][\w-]*)'
}

Describe 'The workspace''s Cargo.lock is Git''s' {
    It 'is tracked at the root' {
        [string[]] $tracked = @(git -C $script:Root ls-files -- Cargo.lock)

        $tracked | Should -Be @('Cargo.lock') -Because 'the landing commits it with the root'
    }

    It 'is ignored by no ignore file of the root' {
        # Exit 1: no rule names it, whether or not Git holds it already.
        git -C $script:Root check-ignore --no-index --quiet -- Cargo.lock

        $LASTEXITCODE | Should -Be 1 -Because 'an ignored lock lands in no commit'
    }
}

Describe 'Every root workflow builds the committed lock' {
    It 'passes --locked to every cargo command that resolves, and to every site build' {
        [string] $folder = Join-Path -Path $script:Root -ChildPath '.github/workflows'
        [string[]] $unlocked = @()
        [int] $runs = 0

        foreach ($workflow in @(Get-ChildItem -LiteralPath $folder -Filter '*.yml')) {
            [string[]] $line = @(Get-Content -LiteralPath $workflow.FullName)

            for ([int] $index = 0; $index -lt $line.Count; $index++) {
                [string] $text = $line[$index].Trim()

                if ($text.StartsWith('#')) {
                    continue
                }

                # cargo fmt resolves nothing and takes no --locked.
                [bool] $cargo = $text -match $script:Cargo -and $Matches.command -ne 'fmt'
                [bool] $site = $text -match '\bBuild-XmipService\b'

                if (-not ($cargo -or $site)) {
                    continue
                }

                $runs++

                if ($text -notmatch '(^|\s|'')--locked(\s|''|$)') {
                    $unlocked += "$($workflow.Name):$($index + 1): $text"
                }
            }
        }

        $runs | Should -BeGreaterThan 0 -Because 'the root''s workflow builds the workspace'
        $unlocked | Should -BeNullOrEmpty -Because 'CI builds the lock the landing committed'
    }
}
