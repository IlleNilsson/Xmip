#requires -PSEdition Core
#requires -Version 7.7.0

<#
.SYNOPSIS
    Where a Rust file's tests begin: the first attribute that compiles only
    in a test build.

.DESCRIPTION
    One reading for every gate that tells a file's production code from its
    tests (rust-style.md section 2). Until 2026-12-04 the line count and the
    timing gate each read `#[cfg(test)]` alone, each with its own pattern,
    and a test module gated as `#[cfg(all(test, feature = "tls"))]` was
    counted as production: ibm-mq's protection.rs, 213 lines of code, was
    gated as 471.

    Style: doc/governance/powershell-style.md
#>

# A line that opens a `#[cfg(...)]` attribute: what Find-XmipRustTestLine
# reads further, every other line passed over at the cost of one match.
[string] $script:XmipRustCfg = '^\s*#\[cfg\('


function Find-XmipRustTestLine {
    <#
        .SYNOPSIS
            Where in a Rust file's lines the next attribute that compiles
            only in a test build is: its index, or the line count where there
            is none.

        .DESCRIPTION
            The one reading of a Rust file's test boundary, which every gate
            that tells a file's production code from its tests calls: through
            Get-XmipSourceFile's `Code` (the style, bounded wait, clock and
            foundation gates), or directly (the timing gate).
            `#[cfg(test)]` holds only in a test build, and so does
            `#[cfg(all(test, ...))]`; `#[cfg(any(test, ...))]` and
            `#[cfg(not(test))]` hold outside tests too and stay production.

        .PARAMETER Line
            The file's lines.

        .PARAMETER From
            The index to look from.
    #>
    [CmdletBinding()]
    [OutputType([int])]
    param(
        [Parameter(Mandatory = $true)]
        [AllowEmptyCollection()]
        [AllowEmptyString()]
        [string[]] $Line,

        [Parameter(Mandatory = $false)]
        [int] $From = 0
    )

    for ([int] $index = $From; $index -lt $Line.Count; $index++) {
        if ($Line[$index] -match $script:XmipRustCfg -and
            (Test-XmipRustTestOnly -Predicate (Get-XmipRustCfgPredicate -Text $Line[$index]))) {
            return $index
        }
    }

    return $Line.Count
}


function Get-XmipRustCfgPredicate {
    <#
        .SYNOPSIS
            The predicate inside a line's `#[cfg(...)]`, up to the bracket
            that closes it; empty where the line does not close it.

        .PARAMETER Text
            A line that matches $script:XmipRustCfg.
    #>
    [CmdletBinding()]
    [OutputType([string])]
    param(
        [Parameter(Mandatory = $true)]
        [string] $Text
    )

    [string] $rest = $Text -replace $script:XmipRustCfg, ''
    [int] $depth = 0

    for ([int] $at = 0; $at -lt $rest.Length; $at++) {
        if ($rest[$at] -eq '(') {
            $depth++
        } elseif ($rest[$at] -eq ')') {
            if ($depth -eq 0) {
                return $rest.Substring(0, $at)
            }

            $depth--
        }
    }

    return ''
}


function Test-XmipRustTestOnly {
    <#
        .SYNOPSIS
            Whether a cfg predicate holds only in a test build: `test`, or an
            `all(...)` one of whose own arguments holds only in one.

        .PARAMETER Predicate
            The predicate, as `#[cfg(...)]` holds it.
    #>
    [CmdletBinding()]
    [OutputType([bool])]
    param(
        [Parameter(Mandatory = $true)]
        [AllowEmptyString()]
        [string] $Predicate
    )

    [string] $said = $Predicate.Trim()

    if ($said -eq 'test') {
        return $true
    }

    if ($said -notmatch '^all\s*\((.*)\)$') {
        return $false
    }

    [string] $list = $Matches[1]
    [int] $depth = 0
    [int] $start = 0

    for ([int] $at = 0; $at -le $list.Length; $at++) {
        if ($at -eq $list.Length -or ($depth -eq 0 -and $list[$at] -eq ',')) {
            if (Test-XmipRustTestOnly -Predicate $list.Substring($start, $at - $start)) {
                return $true
            }

            $start = $at + 1
        } elseif ($list[$at] -eq '(') {
            $depth++
        } elseif ($list[$at] -eq ')') {
            $depth--
        }
    }

    return $false
}
