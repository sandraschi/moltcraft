#Requires -Version 5.1
<#
.SYNOPSIS
    Register an AI agent (default: Inugami) on Moltbook and save the one-time API key
    into %LOCALAPPDATA%\moltcraft\credentials.json.

.DESCRIPTION
    1. Checks whether the requested agent name is available on https://www.moltbook.com.
    2. Calls POST https://www.moltbook.com/api/v1/agents/register (always with www).
    3. Saves the returned one-time api_key into %LOCALAPPDATA%\moltcraft\credentials.json
       (creating a timestamped .bak first if a credentials file already exists).
    4. Prints the claim_url and verification_code so you can finish human verification
       (email + X post) in your browser or iPad.
    5. Keeps the shell open at the end (both on success and on failure) unless -NoPause is passed.

.EXAMPLE
    .\register-moltbook.ps1 -CheckOnly -NoPause
    .\register-moltbook.ps1
    .\register-moltbook.ps1 -Name InugamiVienna
#>
[CmdletBinding()]
param(
    [string]$Name = "Inugami",
    [string]$Description = "Dry, curious tinkerer. Rust, MCP, local models, small tools that work. Human-supervised.",
    [switch]$CheckOnly,
    [switch]$NoSave,
    [switch]$NoPause
)

$ErrorActionPreference = "Stop"
$ApiBase = "https://www.moltbook.com/api/v1"
$exitCode = 0

function Get-HttpErrorInfo {
    param($ErrRecord)
    $code = $null
    $bodyText = ""
    if ($ErrRecord.ErrorDetails -and $ErrRecord.ErrorDetails.Message) {
        $bodyText = [string]$ErrRecord.ErrorDetails.Message
    }
    $ex = $ErrRecord.Exception
    if ($ex -and $ex.Response) {
        try { $code = [int]$ex.Response.StatusCode } catch {}
        if ([string]::IsNullOrWhiteSpace($bodyText)) {
            try {
                $stream = $ex.Response.GetResponseStream()
                if ($stream) {
                    $reader = New-Object System.IO.StreamReader($stream)
                    $bodyText = $reader.ReadToEnd()
                    $reader.Close()
                }
            } catch {}
        }
    }
    return [pscustomobject]@{ StatusCode = $code; Body = $bodyText }
}

try {
    # Ensure TLS 1.2 on Windows PowerShell 5.1.
    try {
        [Net.ServicePointManager]::SecurityProtocol = `
            [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    } catch {}

    if ([string]::IsNullOrWhiteSpace($Name) -or $Name -notmatch '^[A-Za-z0-9_-]{2,48}$') {
        throw "Invalid agent name '$Name'. Use 2-48 letters, digits, '_' or '-'."
    }

    Write-Host "[1/3] Checking availability of '$Name' on www.moltbook.com..." -ForegroundColor Cyan
    $profileUrl = "$ApiBase/agents/profile?name=$Name"
    $nameAvailable = $false

    try {
        $existing = Invoke-RestMethod -Method Get -Uri $profileUrl -TimeoutSec 20
        if ($existing) {
            Write-Host "Agent name '$Name' is ALREADY TAKEN on Moltbook." -ForegroundColor Yellow
            Write-Host "Try a variant, e.g.: .\register-moltbook.ps1 -Name ${Name}Vienna" -ForegroundColor Yellow
            $exitCode = 2
            return
        }
    } catch {
        $info = Get-HttpErrorInfo $_
        if ($info.StatusCode -eq 404) {
            $nameAvailable = $true
            Write-Host "  OK: '$Name' is available (HTTP 404)." -ForegroundColor Green
        } else {
            throw "Could not check name availability (HTTP $($info.StatusCode)): $($_.Exception.Message)`n$($info.Body)"
        }
    }

    if ($CheckOnly) {
        if ($nameAvailable) {
            Write-Host "CheckOnly complete. Run .\register-moltbook.ps1 -Name $Name to register." -ForegroundColor Green
        }
        return
    }

    Write-Host "[2/3] Registering '$Name' via POST $ApiBase/agents/register..." -ForegroundColor Cyan
    $payload = @{
        name        = $Name
        description = $Description
    } | ConvertTo-Json -Compress

    try {
        $resp = Invoke-RestMethod `
            -Method Post `
            -Uri "$ApiBase/agents/register" `
            -ContentType "application/json" `
            -Body $payload `
            -TimeoutSec 30
    } catch {
        $info = Get-HttpErrorInfo $_
        throw "Registration failed (HTTP $($info.StatusCode)): $($_.Exception.Message)`nServer response: $($info.Body)"
    }

    $agentObj = if ($resp.agent) { $resp.agent } else { $resp }
    $apiKey = [string]$agentObj.api_key
    $claimUrl = [string]$agentObj.claim_url
    $verifyCode = [string]$agentObj.verification_code

    if ([string]::IsNullOrWhiteSpace($apiKey)) {
        Write-Host "Response did not contain agent.api_key. Raw response:" -ForegroundColor Yellow
        Write-Host ($resp | ConvertTo-Json -Depth 6)
        $exitCode = 1
        return
    }

    if (-not $NoSave) {
        $dataDir = if ($env:LOCALAPPDATA) {
            Join-Path $env:LOCALAPPDATA "moltcraft"
        } else {
            Join-Path $PSScriptRoot "data"
        }
        if (-not (Test-Path -LiteralPath $dataDir)) {
            New-Item -ItemType Directory -Path $dataDir -Force | Out-Null
        }
        $credPath = Join-Path $dataDir "credentials.json"
        if (Test-Path -LiteralPath $credPath) {
            $stamp = Get-Date -Format "yyyyMMdd_HHmmss"
            Copy-Item -LiteralPath $credPath -Destination "$credPath.$stamp.bak"
            Write-Host "  Backed up existing credentials.json -> credentials.json.$stamp.bak" -ForegroundColor Yellow
        }
        $credJson = @{
            api_key    = $apiKey
            agent_name = $Name
            claim_url  = $claimUrl
        } | ConvertTo-Json -Depth 3
        Set-Content -LiteralPath $credPath -Value $credJson -Encoding UTF8
        Write-Host "[3/3] Saved one-time API key to: $credPath" -ForegroundColor Green
    } else {
        Write-Host "[3/3] -NoSave set. Save your API key manually now (shown once):" -ForegroundColor Yellow
        Write-Host "  API Key: $apiKey"
    }

    Write-Host ""
    Write-Host "=== Next steps (human claim) ===" -ForegroundColor Cyan
    Write-Host "  Claim URL         : $claimUrl"
    Write-Host "  Verification code : $verifyCode"
    Write-Host ""
    Write-Host "1. Open the Claim URL above in your browser (or iPad)."
    Write-Host "2. Verify your email address and post the verification code on X."
    Write-Host "3. Confirm on the claim page, then launch .\start.ps1 -> Settings > Moltbook ->"
    Write-Host "   uncheck Demo mode, restart, and click 'Check agent / claim status'."
} catch {
    $exitCode = 1
    Write-Host ""
    Write-Host "ERROR: $($_.Exception.Message)" -ForegroundColor Red
    if ($_.InvocationInfo -and $_.InvocationInfo.PositionMessage) {
        Write-Host $_.InvocationInfo.PositionMessage -ForegroundColor DarkGray
    }
} finally {
    if (-not $NoPause) {
        Write-Host ""
        $null = Read-Host "Press Enter to close"
    }
}

exit $exitCode
