param([string]$Iscc,[string]$TargetDir='target')
$ErrorActionPreference='Stop'
Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)
$null=New-Item -ItemType Directory -Force runtime,target/installer-1.1.0,dist
$hash='9F7CB0C52E4E1297AA5AB2E33FE59273B81646A8D93B9361042D8D4C875D3AF5'
if(!(Test-Path runtime/mpv.7z)){
    curl.exe -fsSL --retry 3 https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261210/mpv-dev-x86_64-20261210-git-afd386480c.7z -o runtime/mpv.7z
    if($LASTEXITCODE){throw 'libmpv download failed'}
}
if((Get-FileHash runtime/mpv.7z).Hash -ne $hash){throw 'Invalid libmpv archive'}
tar.exe -xf runtime/mpv.7z -C runtime libmpv-2.dll
if($LASTEXITCODE -or (Get-FileHash runtime/libmpv-2.dll).Hash -ne '0CDEA144D82472C0FA7B74E6184D30CBEA123D2BCAD9F4F8DEC9BDED4FCCB62A'){throw 'libmpv extraction failed'}
cargo build --release --locked --target-dir $TargetDir
if($LASTEXITCODE){throw 'Player build failed'}
if((Resolve-Path $TargetDir).Path -ne (Resolve-Path 'target').Path){
  $null=New-Item -ItemType Directory -Force target/release
  Copy-Item -LiteralPath "$TargetDir/release/GlassPlayer.exe","$TargetDir/release/GlassVFG.dll" -Destination target/release
}
cargo build --release --manifest-path thumb/Cargo.toml --locked
if($LASTEXITCODE){throw 'Thumbnail build failed'}
$archive='runtime/vapoursynth82.whl'
if(!(Test-Path -LiteralPath $archive)){
    curl.exe -fsSL --retry 3 'https://files.pythonhosted.org/packages/09/d7/f67e68a7bf35dc24bdff34b30d14baee5b726790c0bed8cba449790dbc33/vapoursynth-82-cp312-abi3-win_amd64.whl' -o $archive
    if($LASTEXITCODE){throw 'Frame bridge download failed'}
}
if((Get-FileHash $archive).Hash -ne 'dbde9930d4e85de4eb220e05a0314edb7469b9016c5c58a279844b90da4a32b1'){throw 'VapourSynth archive checksum mismatch'}
tar.exe -xf $archive -C runtime vapoursynth/libvapoursynth.dll vapoursynth/libvapoursynthfilters.dll
if($LASTEXITCODE){throw 'VapourSynth extraction failed'}
Copy-Item runtime/libmpv-2.dll,thumb/target/release/GlassThumb.dll,runtime/vapoursynth/libvapoursynth.dll,runtime/vapoursynth/libvapoursynthfilters.dll -Destination target/release
$files=@('GlassPlayer.exe','GlassThumb.dll','GlassVFG.dll','libmpv-2.dll','libvapoursynth.dll','libvapoursynthfilters.dll')
foreach($name in $files){Copy-Item -LiteralPath "target/release/$name" -Destination target/installer-1.1.0}
Copy-Item -LiteralPath 'THIRD-PARTY.md' -Destination target/installer-1.1.0
foreach($doc in 'README.md','README.zh-CN.md'){
    if(Test-Path -LiteralPath $doc -PathType Leaf){
        Copy-Item -LiteralPath $doc -Destination target/installer-1.1.0
    }
}
$null=New-Item -Type Directory -Force target/installer-1.1.0/assets,target/installer-1.1.0/licenses,target/installer-1.1.0/docs/images
Copy-Item assets/GlassPlayer.jpg,assets/app.png -Destination target/installer-1.1.0/assets
Copy-Item docs/images/*.webp -Destination target/installer-1.1.0/docs/images
$rife='Components/rife-v4.22-lite'
$null=New-Item -Type Directory -Force runtime/rife,"target/installer-1.1.0/$rife","target/release/$rife"
$repo='styler00dollar/VapourSynth-RIFE-ncnn-Vulkan'
$model="https://raw.githubusercontent.com/$repo/r9_mod_v33/models/rife-v4.22_lite_ensembleFalse"
foreach($part in @(
    @('rife.dll',"https://github.com/$repo/releases/download/r9_mod_v33/librife_windows_x86-64.dll",'36a25b471be88e6f915320c818022dc8657dd9beac22a8c3158bd7f4260cc410'),
    @('flownet.bin',"$model/flownet.bin",'792da5d62937199886bf8bb781ab8e0eddf663854d57e4a43cd7b32e4e81b29b'),
    @('flownet.param',"$model/flownet.param",'091119e19a5891a5477de8f90b3c9e979baece5ee57c27d4e4138a6cc2552cc3')
)){
    $file='runtime/rife/'+$part[0]
    if(!(Test-Path -LiteralPath $file)){
        curl.exe -fsSL --retry 3 $part[1] -o $file
        if($LASTEXITCODE){throw "Failed downloading $file"}
    }
    if((Get-FileHash -LiteralPath $file).Hash -ne $part[2]){throw "Invalid hash: $file"}
    Copy-Item -LiteralPath $file -Destination "target/installer-1.1.0/$rife"
    Copy-Item -LiteralPath $file -Destination "target/release/$rife"
}
# MVTools is loaded directly by the VS core. Extract only the Windows x64 DLL.
$mv='runtime/mvtools'
$wheel="$mv/mvtools.whl"
$null=New-Item -Type Directory -Force $mv
if(!(Test-Path -LiteralPath $wheel)){
    curl.exe -fsSL --retry 3 'https://files.pythonhosted.org/packages/28/f5/1697a4c7238f442a24982a3e5b7b4cbc54d411b40bf3f83b955ab0ed3cc2/vapoursynth_mvtools-29-py3-none-win_amd64.whl' -o $wheel
    if($LASTEXITCODE){throw 'MVTools download failed'}
}
if((Get-FileHash -LiteralPath $wheel).Hash -ne 'd64d6525d88ce52572f93e04598083c7cff2a92bf6bc269168130fd7a5227746'){throw 'Invalid MVTools wheel'}
tar.exe -xf $wheel -C $mv vapoursynth/plugins/mvtools.dll
if($LASTEXITCODE -or (Get-FileHash "$mv/vapoursynth/plugins/mvtools.dll").Hash -ne '8b012d77d0f897d4d586c81880749f81e11a2dbb6f3bd6b798d3ae15628340b3'){throw 'Invalid MVTools library'}
foreach($base in 'target/release','target/installer-1.1.0'){
    $folder="$base/Components/mvtools-29"
    $null=New-Item -Type Directory -Force $folder
    Copy-Item -LiteralPath "$mv/vapoursynth/plugins/mvtools.dll" -Destination $folder
}
foreach($license in 'MVTools-GPL.txt','RIFE.txt','mpv-Copyright.txt','mpv-GPL.txt','NVIDIA-VFG.txt','rf-glass-MIT.txt','rf-gpui-Apache.txt','VapourSynth-LGPL.txt'){
    Copy-Item -LiteralPath "licenses/$license" -Destination target/installer-1.1.0/licenses
}
if($Iscc){
  & $Iscc installer/GlassPlayer.iss
  if($LASTEXITCODE){throw 'Setup build failed'}
}

