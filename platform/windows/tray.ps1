param([int]$DaemonId)
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
$parent = Get-Process -Id $DaemonId -ErrorAction Stop
$base = 'http://127.0.0.1:7810'
$key = (Get-Content -Raw -Encoding UTF8 "$PSScriptRoot/state.json" | ConvertFrom-Json).admin
$client = New-Object Net.WebClient
$client.Headers['Authorization'] = "Bearer $key"
$tray = New-Object Windows.Forms.NotifyIcon
$tray.Icon = [Drawing.SystemIcons]::Application
$tray.Text = 'videoManager - running (double click to manage)'
$tray.add_DoubleClick({ Start-Process "$base/#$key" })
$tray.Visible = $true
$form = New-Object Windows.Forms.Form
$form.Text = 'videoManager'
$form.TopMost = $true
$form.ClientSize = New-Object Drawing.Size(640,360)
$form.BackColor = 'Black'
$form.BackgroundImageLayout = 'Zoom'
$form.ControlBox = $false
$form.add_FormClosing({$_.Cancel = $true; $form.Hide()})
$timer = New-Object Windows.Forms.Timer
$timer.Interval = 80
$timer.add_Tick({
 if ($parent.HasExited) { [Windows.Forms.Application]::ExitThread(); return }
 try {
  $s = $client.DownloadString("$base/state") | ConvertFrom-Json
  $tray.Text = 'videoManager - running (double click to manage)'
  $id = $s.overlay
  if (!$id -or !$s.devices.$id.live) { $form.Hide(); return }
  $stream = [IO.MemoryStream]::new($client.DownloadData("$base/frame/$id"))
  try {
   $image = [Drawing.Image]::FromStream($stream)
   try { $bitmap = [Drawing.Bitmap]::new($image) } finally { $image.Dispose() }
  } finally { $stream.Dispose() }
  $old = $form.BackgroundImage
  $form.BackgroundImage = $bitmap
  if ($old) { $old.Dispose() }
  $form.Opacity = $s.opacity / 100.0
  if (!$form.Visible) { $form.Show() }
 } catch { $form.Hide(); $tray.Text = 'videoManager - connection error' }
})
$timer.Start()
try { [Windows.Forms.Application]::Run() } finally { $tray.Dispose(); $form.Dispose(); $client.Dispose() }
