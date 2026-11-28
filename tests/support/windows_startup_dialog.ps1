param([string]$Executable, [string]$Configuration)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

# Shell launch gives a GUI image the same standard handles as a desktop launch.
$start = [Diagnostics.ProcessStartInfo]::new()
$start.FileName = $Executable
$start.Arguments = '--config "' + $Configuration + '"'
$start.UseShellExecute = $true
$process = [Diagnostics.Process]::Start($start)
try {
    $root = [System.Windows.Automation.AutomationElement]::RootElement
    $ownedProcess = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $process.Id)
    $expectedTitle = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, 'Rusty Jenkins Tray')
    $ownedDialog = [System.Windows.Automation.AndCondition]::new(
        [System.Windows.Automation.Condition[]]@($ownedProcess, $expectedTitle))
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        if ($process.HasExited) { throw 'Fixture launcher exited before showing the dialog.' }
        $dialog = $root.FindFirst([System.Windows.Automation.TreeScope]::Children, $ownedDialog)
        if ($null -ne $dialog) { break }
        Start-Sleep -Milliseconds 100
    } while ($clock.ElapsedMilliseconds -lt 10000)
    if ($null -eq $dialog) { throw 'Fixture startup dialog timed out.' }

    $message = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, 'Unable to read configuration.')
    $text = $dialog.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $message)
    if ($null -eq $text) { throw 'The dialog did not show the fixed configuration error.' }

    if (-not $process.CloseMainWindow()) { throw 'Could not dismiss the fixture dialog.' }
    if (-not $process.WaitForExit(10000)) { throw 'The fixture launcher did not exit after dismissal.' }
    if ($process.ExitCode -ne 1) { throw 'The fixture launcher did not return startup failure.' }
} finally {
    if (-not $process.HasExited) {
        $process.Kill()
        if (-not $process.WaitForExit(5000)) { throw 'Could not reap the fixture launcher.' }
    }
    $process.Dispose()
}
