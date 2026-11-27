param(
    [Parameter(Position = 0)]
    [ValidateSet("help", "doctor", "dev", "run", "check", "test", "build", "package", "clean", "start")]
    [string]$Command = "help",

    [string]$Target = "windows",
    [string]$Nsh,
    [string]$Entry,
    [string]$Out,
    [string]$Name,
    [string]$Id,
    [string]$AppVersion,
    [int]$BuildNumber,
    [string]$Icon,
    [switch]$Run,
    [string[]]$Extra
)

$ErrorActionPreference = 'Stop'

# Locate the project root from either the project directory or its scripts/ subdirectory.
$projectDir = $PSScriptRoot
while ($projectDir -and -not ((Test-Path (Join-Path $projectDir 'nsh.json')) -and (Test-Path (Join-Path $projectDir 'App.tsx')))) {
    $parent = Split-Path -Parent $projectDir
    if ($parent -eq $projectDir) { break }
    $projectDir = $parent
}
if (-not $projectDir -or -not (Test-Path (Join-Path $projectDir 'nsh.json'))) {
    Write-Error "无法确定项目根目录：请把脚本放在 todo-nsh 项目内或其 scripts 子目录"
    exit 1
}

if (-not $Entry) { $Entry = Join-Path $projectDir 'App.tsx' }
if (-not $Nsh) { $Nsh = $env:NSH_CLI }
if (-not $Nsh) {
    $cmd = Get-Command nsh -ErrorAction SilentlyContinue
    if ($cmd) { $Nsh = $cmd.Source }
}
if (-not $Nsh) {
    $Nsh = 'F:/rust-proj/rust-workspace/.ai-workspace/extracted/nsh-v0.7.2/nsh/bin/nsh.exe'
}
if ($Nsh -notmatch '[/\\]' -and -not (Test-Path $Nsh)) {
    $cmd = Get-Command $Nsh -ErrorAction SilentlyContinue
    if ($cmd) { $Nsh = $cmd.Source }
}
if (-not (Test-Path $Nsh)) {
    Write-Error "找不到 nsh CLI: $Nsh；可通过 -Nsh、环境变量 NSH_CLI 指定路径"
    exit 1
}

function Invoke-Nsh {
    param([string[]]$Arguments)
    Write-Host "> $Nsh $($Arguments -join ' ')" -ForegroundColor Cyan
    & $Nsh @Arguments
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

function Remove-SafePath {
    param([string]$Path)
    $full = [IO.Path]::GetFullPath((Join-Path $projectDir $Path))
    $rootFull = [IO.Path]::GetFullPath($projectDir).TrimEnd('\') + '\'
    if (-not $full.StartsWith($rootFull, [StringComparison]::OrdinalIgnoreCase)) {
        Write-Error "拒绝删除项目目录外的路径: $full"
        exit 1
    }
    if (Test-Path $full) {
        Write-Host "删除: $full" -ForegroundColor Yellow
        Remove-Item -Recurse -Force $full
    } else {
        Write-Host "跳过不存在的目录: $full"
    }
}

function Show-Help {
    @'
Todo NSH 命令脚本 (PowerShell 7)

用法:
  pwsh scripts/nsh-tool.ps1 <command> [options]

命令:
  help      显示帮助
  doctor    显示项目、PowerShell 与 nsh CLI 状态
  dev|run   启动开发模式，热更新
  check     类型检查
  test      运行 UI 测试
  build     构建发布 bundle，默认 .nsh/build
  package   打包应用，默认 target=windows
  clean     删除 .nsh/build 与 .nsh/out
  start     启动已打包的 Windows 可执行文件

常用参数:
  -Target windows|web|android|ios|macos|linux
  -Nsh <path>          覆盖 nsh CLI 路径（也可用环境变量 NSH_CLI）
  -Entry <path>        入口文件，默认 App.tsx
  -Out <path>          输出目录
  -Name <name>         打包显示名称
  -Id <id>             打包 app id
  -AppVersion <ver>    打包版本
  -BuildNumber <n>     打包 build number
  -Icon <png>          打包图标
  -Run                 打包后运行
  -Extra <args>        透传给 nsh 的附加参数

示例:
  pwsh scripts/nsh-tool.ps1 dev
  pwsh scripts/nsh-tool.ps1 test
  pwsh scripts/nsh-tool.ps1 build -Out .nsh/build
  pwsh scripts/nsh-tool.ps1 package -Target windows
  pwsh scripts/nsh-tool.ps1 package -Target web -Out .nsh/out/web
  pwsh scripts/nsh-tool.ps1 start -Target windows
  pwsh scripts/nsh-tool.ps1 clean
'@ | Write-Host
}

switch ($Command) {
    'help' { Show-Help }

    'doctor' {
        Write-Host "项目目录: $projectDir"
        Write-Host "入口文件: $Entry ($(if (Test-Path $Entry) { '存在' } else { '缺失' }))"
        Write-Host "PowerShell: $($PSVersionTable.PSVersion)"
        Write-Host "平台: $([Runtime.InteropServices.RuntimeInformation]::OSDescription) $([Runtime.InteropServices.RuntimeInformation]::OSArchitecture)"
        Write-Host "nsh CLI: $Nsh"
        $version = & $Nsh --version 2>&1 | Out-String
        if ($LASTEXITCODE -ne 0) { Write-Error "nsh --version 失败: $version"; exit 1 }
        Write-Host "nsh 版本: $($version.Trim())"
    }

    'dev' { Invoke-Nsh @('run', $Entry) }
    'run' { Invoke-Nsh @('run', $Entry) }

    'check' { Invoke-Nsh @('check', $projectDir) }

    'test' { Invoke-Nsh @('test', $projectDir) }

    'build' {
        $buildOut = if ($Out) { $Out } else { '.nsh/build' }
        $args = @('build', $Entry, '--release', '--out', [IO.Path]::GetFullPath((Join-Path $projectDir $buildOut)))
        if ($Extra) { $args += $Extra }
        Invoke-Nsh $args
    }

    'package' {
        $packageOut = if ($Out) { $Out } else { Join-Path '.nsh/out' $Target }
        $args = @('package', $Entry, '--target', $Target, '--out', [IO.Path]::GetFullPath((Join-Path $projectDir $packageOut)))
        if ($Name) { $args += @('--name', $Name) }
        if ($Id) { $args += @('--id', $Id) }
        if ($AppVersion) { $args += @('--app-version', $AppVersion) }
        if ($BuildNumber) { $args += @('--build', [string]$BuildNumber) }
        if ($Icon) { $args += @('--icon', [IO.Path]::GetFullPath((Join-Path $projectDir $Icon))) }
        if ($Run) { $args += '--run' }
        if ($Extra) { $args += $Extra }
        Invoke-Nsh $args
    }

    'clean' {
        if ($Out) {
            Remove-SafePath $Out
        } else {
            Remove-SafePath '.nsh/build'
            Remove-SafePath '.nsh/out'
        }
    }

    'start' {
        if ($Target -ne 'windows') {
            Write-Error "start 当前仅支持 Windows；其他 target 请手动启动产物"
            exit 1
        }
        $exe = if ($Out) { $Out } else { Join-Path $projectDir '.nsh/out/Todo NSH/Todo NSH.exe' }
        if (-not (Test-Path $exe)) { Write-Error "找不到可执行文件: $exe"; exit 1 }
        Write-Host "启动: $exe"
        Start-Process -FilePath $exe
    }
}
