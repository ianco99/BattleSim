param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("Create", "Start", "Stop", "Status")]
    [string] $Action
)

$ErrorActionPreference = "Stop"

[string] $projectFolder = Resolve-Path (Join-Path $PSScriptRoot "..\..")
[string] $programFolder = Join-Path $projectFolder ".local\pgsql\bin"
[string] $dataFolder = Join-Path $projectFolder ".local\postgres-data"
[string] $logFile = Join-Path $projectFolder ".local\postgres.log"
[string] $userName = "battlesim"
[string] $developmentPassword = "battlesim-development"
[string] $port = "5433"
[string[]] $databaseNames = @("battlesim", "battlesim_test")

function Start-Database {
    & "$programFolder\pg_ctl.exe" start --wait --pgdata $dataFolder --log $logFile --options "-p $port -h 127.0.0.1"
}

function New-Database {
    if (Test-Path $dataFolder) {
        Write-Output "The database already exists in $dataFolder"
        return
    }

    [string] $passwordFile = New-TemporaryFile
    Set-Content -Path $passwordFile -Value $developmentPassword -Encoding ascii
    & "$programFolder\initdb.exe" --pgdata $dataFolder --username $userName --pwfile $passwordFile --auth scram-sha-256 --encoding UTF8 --locale C
    Remove-Item $passwordFile

    Start-Database
    $env:PGPASSWORD = $developmentPassword
    foreach ($databaseName in $databaseNames) {
        & "$programFolder\createdb.exe" --host 127.0.0.1 --port $port --username $userName $databaseName
    }
}

switch ($Action) {
    "Create" { New-Database }
    "Start" { Start-Database }
    "Stop" { & "$programFolder\pg_ctl.exe" stop --wait --pgdata $dataFolder }
    "Status" { & "$programFolder\pg_ctl.exe" status --pgdata $dataFolder }
}
