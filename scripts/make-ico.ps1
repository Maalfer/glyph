# Generates a multi-size .ico file from a PNG.
# Usage: powershell -ExecutionPolicy Bypass -File scripts/make-ico.ps1 <input.png> <output.ico>
param(
    [Parameter(Mandatory = $true)][string]$InputPng,
    [Parameter(Mandatory = $true)][string]$OutputIco
)

Add-Type -AssemblyName System.Drawing

$src = [System.Drawing.Image]::FromFile((Resolve-Path $InputPng))
try {
    $sizes = @(16, 24, 32, 48, 64, 128, 256)
    $entries = @()
    $images = @()
    $offset = 6 + (16 * $sizes.Count)

    foreach ($size in $sizes) {
        $bmp = New-Object System.Drawing.Bitmap($size, $size)
        try {
            $g = [System.Drawing.Graphics]::FromImage($bmp)
            try {
                $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
                $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
                $g.DrawImage($src, 0, 0, $size, $size)
            } finally {
                $g.Dispose()
            }
            $pngStream = New-Object System.IO.MemoryStream
            $bmp.Save($pngStream, [System.Drawing.Imaging.ImageFormat]::Png)
            $bytes = $pngStream.ToArray()
            $pngStream.Dispose()
            $images += , $bytes
            # width/height: 0 means 256 in the ICONDIR format
            $entries += [pscustomobject]@{
                Width  = if ($size -ge 256) { 0 } else { $size }
                Height = if ($size -ge 256) { 0 } else { $size }
                Size   = $bytes.Length
                Offset = $offset
            }
            $offset += $bytes.Length
        } finally {
            $bmp.Dispose()
        }
    }

    $ms = New-Object System.IO.MemoryStream
    $bw = New-Object System.IO.BinaryWriter($ms)
    try {
        $bw.Write([uint16]0)            # reserved
        $bw.Write([uint16]1)            # type: icon
        $bw.Write([uint16]$sizes.Count) # image count
        foreach ($e in $entries) {
            $bw.Write([byte]$e.Width)
            $bw.Write([byte]$e.Height)
            $bw.Write([byte]0)          # palette size
            $bw.Write([byte]0)          # reserved
            $bw.Write([uint16]1)        # color planes
            $bw.Write([uint16]32)       # bits per pixel
            $bw.Write([uint32]$e.Size)
            $bw.Write([uint32]$e.Offset)
        }
        foreach ($bytes in $images) {
            $bw.Write($bytes)
        }
        $bw.Flush()
        $outPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputIco)
        [System.IO.File]::WriteAllBytes($outPath, $ms.ToArray())
    } finally {
        $bw.Dispose()
        $ms.Dispose()
    }

    Write-Output "Written $OutputIco with $($sizes.Count) sizes"
} finally {
    $src.Dispose()
}
