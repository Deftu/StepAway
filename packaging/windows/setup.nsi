; A self-extractor without any pages. The app installs itself, so this only unpacks it, runs it with
; --setup and passes its exit code on.
;
; cargo-packager fills in the values in braces.

Unicode true
SetCompressor /SOLID lzma
ManifestDPIAware true

!include FileFunc.nsh
!define EXE "{{main_binary_name}}.exe"

Name "{{product_name}}"
OutFile "{{out_file}}"
Icon "{{installer_icon}}"
RequestExecutionLevel user
SilentInstall silent

VIProductVersion "{{version_with_build}}"
VIAddVersionKey "ProductName" "{{product_name}}"
VIAddVersionKey "CompanyName" "{{manufacturer}}"
VIAddVersionKey "FileDescription" "{{product_name}} Setup"
VIAddVersionKey "LegalCopyright" "{{copyright}}"
VIAddVersionKey "FileVersion" "{{version}}"
VIAddVersionKey "ProductVersion" "{{version}}"

Section
    InitPluginsDir
    SetOutPath $PLUGINSDIR
    ClearErrors
    File "/oname=${EXE}" "{{unescape_dollar_sign main_binary_path}}"
    IfErrors failed

    ; Windows cannot delete a folder that a running process works in.
    SetOutPath $TEMP

    ${GetParameters} $0
    ClearErrors
    ExecWait '"$PLUGINSDIR\${EXE}" --setup $0' $1
    IfErrors failed
    SetErrorLevel $1
    Return

    failed:
        SetErrorLevel 2
        ${GetParameters} $0
        ClearErrors
        ${GetOptions} $0 "/S" $1
        IfErrors 0 done
        MessageBox MB_OK|MB_ICONEXCLAMATION "Couldn't unpack {{product_name}}. Check that your drive has space and try again."
    done:
SectionEnd
