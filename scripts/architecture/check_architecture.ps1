param(
    [string]$RepositoryRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
)

function Test-CargoPolicy {
    param(
        [Parameter(Mandatory)]$Metadata,
        [Parameter(Mandatory)]$Policy
    )

    $errors = [System.Collections.Generic.List[string]]::new()
    $members = @($Metadata.workspace_members)
    $packages = @($Metadata.packages | Where-Object { $members -contains $_.id })
    $actualNames = @($packages | ForEach-Object { $_.name } | Sort-Object -Unique)
    $expectedNames = @($Policy.workspace.package_names | Sort-Object -Unique)
    if (Compare-Object $expectedNames $actualNames) {
        $errors.Add("Workspace packages must be: $($expectedNames -join ', '); found: $($actualNames -join ', ')")
    }

    foreach ($package in $packages) {
        if ($Policy.workspace.package_names -notcontains $package.name) {
            if (-not $Policy.workspace.allow_unlisted_packages) {
                $errors.Add("Unapproved workspace package: $($package.name)")
            }
            continue
        }
        $allowed = @($Policy.workspace.allowed_direct_dependencies)
        $actualDependencies = @($package.dependencies | ForEach-Object { $_.name } | Sort-Object -Unique)
        $unexpected = @($actualDependencies | Where-Object { $allowed -notcontains $_ })
        foreach ($dependency in $unexpected) {
            $errors.Add("Package '$($package.name)' declares unapproved direct dependency '$dependency'")
        }
    }
    return ,$errors.ToArray()
}

function Test-ImportBoundary {
    param(
        [Parameter(Mandatory)][string]$SourceText,
        [Parameter(Mandatory)][string[]]$ForbiddenPrefixes
    )

    $errors = [System.Collections.Generic.List[string]]::new()
    $lineNumber = 0
    foreach ($line in ($SourceText -split "`r?`n")) {
        $lineNumber++
        if ($line -match '^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+') {
            foreach ($prefix in $ForbiddenPrefixes) {
                if ($line.Contains($prefix)) {
                    $errors.Add("Forbidden import prefix '$prefix' on source line $lineNumber")
                }
            }
        }
    }
    return ,$errors.ToArray()
}

function Invoke-ArchitectureCheck {
    param([Parameter(Mandatory)][string]$Root)

    $baselinePath = Join-Path $Root 'docs/architecture/ARCHITECTURE_BASELINE.json'
    if (-not (Test-Path -LiteralPath $baselinePath)) {
        return @("Missing architecture baseline: $baselinePath")
    }

    try {
        $policy = Get-Content -LiteralPath $baselinePath -Raw | ConvertFrom-Json -ErrorAction Stop
    }
    catch {
        return @("Architecture baseline is invalid JSON: $($_.Exception.Message)")
    }

    $errors = [System.Collections.Generic.List[string]]::new()
    $manifest = Join-Path $Root 'Cargo.toml'
    $metadataOutput = & cargo metadata --no-deps --format-version 1 --manifest-path $manifest 2>&1
    if ($LASTEXITCODE -ne 0) {
        $errors.Add("cargo metadata failed: $($metadataOutput -join ' ')")
        return ,$errors.ToArray()
    }
    try {
        $metadata = ($metadataOutput -join "`n") | ConvertFrom-Json -ErrorAction Stop
    }
    catch {
        $errors.Add("cargo metadata returned invalid JSON: $($_.Exception.Message)")
        return ,$errors.ToArray()
    }

    foreach ($errorMessage in (Test-CargoPolicy -Metadata $metadata -Policy $policy)) {
        $errors.Add($errorMessage)
    }

    foreach ($relativePath in $policy.required_documentation) {
        if (-not (Test-Path -LiteralPath (Join-Path $Root $relativePath) -PathType Leaf)) {
            $errors.Add("Missing required architecture document: $relativePath")
        }
    }
    foreach ($relativePath in $policy.required_module_instructions) {
        if (-not (Test-Path -LiteralPath (Join-Path $Root $relativePath) -PathType Leaf)) {
            $errors.Add("Missing required module instructions: $relativePath")
        }
    }
    foreach ($owner in $policy.module_ownership) {
        if (-not (Test-Path -LiteralPath (Join-Path $Root $owner.path))) {
            $errors.Add("Missing owned module path '$($owner.path)' for '$($owner.name)'")
        }
    }
    foreach ($check in $policy.dependency_policy.source_boundary_checks) {
        $sourcePath = Join-Path $Root $check.path
        if (-not (Test-Path -LiteralPath $sourcePath)) {
            $errors.Add("Missing source boundary path: $($check.path)")
            continue
        }
        $sources = if ((Get-Item -LiteralPath $sourcePath).PSIsContainer) {
            @(Get-ChildItem -LiteralPath $sourcePath -Filter '*.rs' -File -Recurse)
        } else {
            @((Get-Item -LiteralPath $sourcePath))
        }
        foreach ($source in $sources) {
            foreach ($errorMessage in (Test-ImportBoundary -SourceText (Get-Content -LiteralPath $source.FullName -Raw) -ForbiddenPrefixes $check.forbidden_import_prefixes)) {
                $errors.Add("$($source.FullName): $errorMessage")
            }
        }
    }
    return ,$errors.ToArray()
}

if ($MyInvocation.InvocationName -ne '.') {
    $errors = Invoke-ArchitectureCheck -Root $RepositoryRoot
    if ($errors.Count -gt 0) {
        $errors | ForEach-Object { Write-Error $_ }
        exit 1
    }
    Write-Output 'Architecture validation passed.'
}
