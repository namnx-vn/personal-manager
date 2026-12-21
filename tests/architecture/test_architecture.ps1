$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot '..\..\scripts\architecture\check_architecture.ps1')

$root = Resolve-Path (Join-Path $PSScriptRoot '..\..')
$policy = Get-Content (Join-Path $root 'docs/architecture/ARCHITECTURE_BASELINE.json') -Raw | ConvertFrom-Json
$fixtures = Join-Path $PSScriptRoot 'fixtures'

$validMetadata = Get-Content (Join-Path $fixtures 'valid-metadata.json') -Raw | ConvertFrom-Json
$validErrors = Test-CargoPolicy -Metadata $validMetadata -Policy $policy
if ($validErrors.Count -ne 0) {
    throw "Valid dependency fixture was rejected: $($validErrors -join '; ')"
}

$invalidMetadata = Get-Content (Join-Path $fixtures 'invalid-dependency-metadata.json') -Raw | ConvertFrom-Json
$invalidErrors = Test-CargoPolicy -Metadata $invalidMetadata -Policy $policy
if ($invalidErrors.Count -eq 0) {
    throw 'Invalid dependency fixture was accepted.'
}

$validSource = Get-Content (Join-Path $fixtures 'valid-domain-imports.rs') -Raw
$validSourceErrors = Test-ImportBoundary -SourceText $validSource -ForbiddenPrefixes @('crate::', 'eframe::')
if ($validSourceErrors.Count -ne 0) {
    throw "Valid source fixture was rejected: $($validSourceErrors -join '; ')"
}

$invalidSource = Get-Content (Join-Path $fixtures 'invalid-domain-imports.rs') -Raw
$invalidSourceErrors = Test-ImportBoundary -SourceText $invalidSource -ForbiddenPrefixes @('crate::', 'eframe::')
if ($invalidSourceErrors.Count -eq 0) {
    throw 'Invalid source fixture was accepted.'
}

Write-Output 'Architecture validator fixtures passed (positive and negative).'
