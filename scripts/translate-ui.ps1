param(
    [string]$SourceRoot = (Join-Path $PSScriptRoot '..\src')
)

$ErrorActionPreference = 'Stop'
$i18nPath = Join-Path $SourceRoot 'lib\i18n.svelte.ts'
if (-not (Test-Path $i18nPath)) {
    throw "The i18n catalogue was not found at $i18nPath"
}

$catalog = [System.IO.File]::ReadAllText((Resolve-Path $i18nPath).Path)
$keys = New-Object System.Collections.Generic.HashSet[string]
foreach ($match in [regex]::Matches($catalog, '(?m)^\s*(?:"((?:[^"\\]|\\.)+)"|([A-Za-z_][A-Za-z0-9_.]*))\s*:')) {
    if ($match.Groups[1].Success) {
        $key = ConvertFrom-Json ('"' + $match.Groups[1].Value + '"')
    } else {
        $key = $match.Groups[2].Value
    }
    [void]$keys.Add((($key -replace '\s+', ' ').Trim()))
}

function Quote-Js([string]$value) {
    return ConvertTo-Json -InputObject $value -Compress
}

$attributeNames = 'label|placeholder|title|aria-label|alt'
$totalFiles = 0
$totalReplacements = 0

foreach ($file in Get-ChildItem $SourceRoot -Recurse -File -Filter '*.svelte') {
    $content = [System.IO.File]::ReadAllText($file.FullName)
    $scriptEnd = $content.IndexOf('</script>')
    if ($scriptEnd -lt 0) { continue }
    $script = $content.Substring(0, $scriptEnd + 9)
    $markup = $content.Substring($scriptEnd + 9)
    $replacements = 0

    $markup = [regex]::Replace($markup, '>([^<>{}]+)<', {
            param($match)
            $raw = $match.Groups[1].Value
            if ($raw -notmatch '^(\s*)(.*?)(\s*)$') { return $match.Value }
            $leading = $matches[1]
            $text = (($matches[2] -replace '\s+', ' ').Trim())
            $trailing = $matches[3]
            if (-not $text -or -not $keys.Contains($text)) { return $match.Value }
            $script:replacements++
            return '>' + $leading + '{t(' + (Quote-Js $text) + ')}' + $trailing + '<'
        })

    $markup = [regex]::Replace($markup, "(?<=[\s])($attributeNames)=""([^""{}]+)""", {
            param($match)
            $name = $match.Groups[1].Value
            $text = $match.Groups[2].Value.Trim()
            if (-not $text -or -not $keys.Contains($text)) { return $match.Value }
            $script:replacements++
            return $name + '={t(' + (Quote-Js $text) + ')}'
        })

    if ($replacements -gt 0) {
        $importLine = "  import { t } from '../lib/i18n.svelte';`r`n"
        if ($file.DirectoryName -eq (Join-Path (Resolve-Path $SourceRoot).Path 'components') -or
            $file.DirectoryName -eq (Join-Path (Resolve-Path $SourceRoot).Path 'views')) {
            $importLine = "  import { t } from '../lib/i18n.svelte';`r`n"
        } elseif ($file.DirectoryName -eq (Resolve-Path $SourceRoot).Path) {
            $importLine = "  import { t } from './lib/i18n.svelte';`r`n"
        }
        if ($script -notmatch 'i18n\.svelte') {
            $script = $script -replace '(<script lang="ts">\r?\n)', ('$1' + $importLine)
        }
        [System.IO.File]::WriteAllText($file.FullName, $script + $markup, (New-Object System.Text.UTF8Encoding($false)))
        $totalFiles++
        $totalReplacements += $replacements
        Write-Output ("{0}: {1} strings" -f $file.Name, $replacements)
    }
}

Write-Output "Translated $totalReplacements strings in $totalFiles files"
