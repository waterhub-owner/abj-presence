param(
    [string]$OutputDirectory = (Join-Path $PSScriptRoot '..\src-tauri\icons')
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$resolved = [System.IO.Path]::GetFullPath($OutputDirectory)
New-Item -ItemType Directory -Force -Path $resolved | Out-Null

function New-RoundedRectanglePath {
    param([float]$X, [float]$Y, [float]$Width, [float]$Height, [float]$Radius)
    $path = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $diameter = $Radius * 2
    $path.AddArc($X, $Y, $diameter, $diameter, 180, 90)
    $path.AddArc($X + $Width - $diameter, $Y, $diameter, $diameter, 270, 90)
    $path.AddArc($X + $Width - $diameter, $Y + $Height - $diameter, $diameter, $diameter, 0, 90)
    $path.AddArc($X, $Y + $Height - $diameter, $diameter, $diameter, 90, 90)
    $path.CloseFigure()
    return $path
}

function New-AbjBitmap {
    param([int]$Size)
    $bitmap = [System.Drawing.Bitmap]::new($Size, $Size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $graphics.Clear([System.Drawing.Color]::Transparent)

    $padding = [float]($Size * 0.035)
    $radius = [float]($Size * 0.22)
    $backgroundPath = New-RoundedRectanglePath -X $padding -Y $padding -Width ($Size - 2 * $padding) -Height ($Size - 2 * $padding) -Radius $radius
    $backgroundBrush = [System.Drawing.Drawing2D.LinearGradientBrush]::new(
        [System.Drawing.PointF]::new(0, 0),
        [System.Drawing.PointF]::new($Size, $Size),
        [System.Drawing.Color]::FromArgb(255, 12, 5, 24),
        [System.Drawing.Color]::FromArgb(255, 38, 10, 55)
    )
    $graphics.FillPath($backgroundBrush, $backgroundPath)

    $glowPen = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(80, 255, 79, 216), [float]([Math]::Max(1, $Size * 0.012)))
    $glowPen.Alignment = [System.Drawing.Drawing2D.PenAlignment]::Inset
    $graphics.DrawPath($glowPen, $backgroundPath)
    $innerPen = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(160, 255, 126, 233), [float]([Math]::Max(1, $Size * 0.006)))
    $innerPen.Alignment = [System.Drawing.Drawing2D.PenAlignment]::Inset
    $graphics.DrawPath($innerPen, $backgroundPath)

    $aOuter = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $aOuter.AddPolygon([System.Drawing.PointF[]]@(
        [System.Drawing.PointF]::new([float]($Size * 0.27), [float]($Size * 0.77)),
        [System.Drawing.PointF]::new([float]($Size * 0.44), [float]($Size * 0.25)),
        [System.Drawing.PointF]::new([float]($Size * 0.56), [float]($Size * 0.25)),
        [System.Drawing.PointF]::new([float]($Size * 0.73), [float]($Size * 0.77)),
        [System.Drawing.PointF]::new([float]($Size * 0.625), [float]($Size * 0.77)),
        [System.Drawing.PointF]::new([float]($Size * 0.50), [float]($Size * 0.38)),
        [System.Drawing.PointF]::new([float]($Size * 0.375), [float]($Size * 0.77))
    ))
    $gradient = [System.Drawing.Drawing2D.LinearGradientBrush]::new(
        [System.Drawing.PointF]::new([float]($Size * 0.27), [float]($Size * 0.25)),
        [System.Drawing.PointF]::new([float]($Size * 0.73), [float]($Size * 0.77)),
        [System.Drawing.Color]::FromArgb(255, 255, 139, 235),
        [System.Drawing.Color]::FromArgb(255, 102, 72, 255)
    )
    $graphics.FillPath($gradient, $aOuter)

    $aHole = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $aHole.AddPolygon([System.Drawing.PointF[]]@(
        [System.Drawing.PointF]::new([float]($Size * 0.50), [float]($Size * 0.315)),
        [System.Drawing.PointF]::new([float]($Size * 0.555), [float]($Size * 0.52)),
        [System.Drawing.PointF]::new([float]($Size * 0.445), [float]($Size * 0.52))
    ))
    $holeBrush = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(255, 24, 8, 38))
    $graphics.FillPath($holeBrush, $aHole)

    $barPath = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $barPath.AddRectangle([System.Drawing.RectangleF]::new(
        [float]($Size * 0.395), [float]($Size * 0.56),
        [float]($Size * 0.21), [float]($Size * 0.062)
    ))
    $graphics.FillPath($gradient, $barPath)

    $linePen = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(230, 60, 231, 255), [float]([Math]::Max(1, $Size * 0.025)))
    $linePen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $linePen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $graphics.DrawLine($linePen, [float]($Size * 0.29), [float]($Size * 0.815), [float]($Size * 0.71), [float]($Size * 0.815))

    $gradient.Dispose()
    $holeBrush.Dispose()
    $linePen.Dispose()
    $aOuter.Dispose()
    $aHole.Dispose()
    $barPath.Dispose()
    return $bitmap
}

function Save-Png {
    param([System.Drawing.Bitmap]$Bitmap, [string]$Path)
    $stream = [System.IO.File]::Open($Path, [System.IO.FileMode]::Create)
    try {
        $Bitmap.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
    } finally {
        $stream.Dispose()
    }
}

$sizes = @(16, 24, 32, 48, 64, 128, 256, 512)
$pngData = @{}
foreach ($size in $sizes) {
    $bitmap = New-AbjBitmap -Size $size
    $stream = [System.IO.MemoryStream]::new()
    $bitmap.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngData[$size] = $stream.ToArray()
    $stream.Dispose()
    $bitmap.Dispose()
}

Save-Png -Bitmap (New-AbjBitmap -Size 32) -Path (Join-Path $resolved '32x32.png')
Save-Png -Bitmap (New-AbjBitmap -Size 128) -Path (Join-Path $resolved '128x128.png')
Save-Png -Bitmap (New-AbjBitmap -Size 256) -Path (Join-Path $resolved '128x128@2x.png')
Save-Png -Bitmap (New-AbjBitmap -Size 512) -Path (Join-Path $resolved 'icon.png')

$icoSizes = @(16, 32, 48, 64, 128, 256)
$headerSize = 6 + (16 * $icoSizes.Count)
$offset = $headerSize
$stream = [System.IO.MemoryStream]::new()
$writer = [System.IO.BinaryWriter]::new($stream)
try {
    $writer.Write([uint16]0)
    $writer.Write([uint16]1)
    $writer.Write([uint16]$icoSizes.Count)
    foreach ($size in $icoSizes) {
        $data = $pngData[$size]
        $dimension = if ($size -ge 256) { 0 } else { $size }
        $writer.Write([byte]$dimension)
        $writer.Write([byte]$dimension)
        $writer.Write([byte]0)
        $writer.Write([byte]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]32)
        $writer.Write([uint32]$data.Length)
        $writer.Write([uint32]$offset)
        $offset += $data.Length
    }
    foreach ($size in $icoSizes) {
        $writer.Write($pngData[$size])
    }
    $writer.Flush()
    [System.IO.File]::WriteAllBytes((Join-Path $resolved 'icon.ico'), $stream.ToArray())
} finally {
    $writer.Dispose()
    $stream.Dispose()
}

Write-Output "ABJ icons generated in $resolved"
