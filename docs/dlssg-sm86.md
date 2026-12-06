# DLSS frame generation on RTX 20 and RTX 30

larp's DLSS frame generation goes through NVIDIA Streamline. NVIDIA's
Streamline refuses DLSS-G on anything older than RTX 40: the plugin is
dropped at `slInit` and `slIsFeatureSupported(kFeatureDLSS_G)` answers
`eFeatureNotSupported`.

[dlssg_for_sm86](https://github.com/sdli1995/dlssg_for_sm86) makes the same
DLSS-G 310.9.16 runtime work on SM75 (RTX 20) and SM86 (RTX 30). It does
three things inside the process:

- it rewrites `NvAPI_GPU_GetArchInfo` for the game and Streamline (Turing is
  reported as Blackwell, Ampere as Ada), so Streamline keeps `sl.dlss_g`;
- it redirects the load of `nvngx_dlssg.dll` to the bundled 310.9.16
  runtime in `dlssg_sm86\runtime`;
- it supplies SM75/SM86 kernels through `dlssg_sm86\backend\sm86_backend.dll`.

larp needs no source change for this. `larp.exe` imports `dxgi.dll`, so the
proxy `dxgi.dll` in `bin` is loaded by the Windows loader before larp makes
its D3D12 device and before Streamline is initialized. The proxy is the
integration point.

## Requirements

- An RTX 20 or RTX 30 card.
- NVIDIA driver R580 or newer (tested with 616.56).
- Windows 10/11 x64.
- **Hardware-accelerated GPU scheduling on, then a reboot.** Streamline
  refuses DLSS-G with `eFeatureNotSupportedHWSchedulingDisabled` while HAGS
  is off. The setting is `HwSchMode = 2` under
  `HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers`; Windows shows it
  under Settings > System > Display > Graphics > Change default graphics
  settings.
- Single-player only.

## Install

Build or unpack a larp package, then run the installer from the repository:

```powershell
powershell -ExecutionPolicy Bypass -File tools\install-dlssg-sm86.ps1 `
    -BinDir .\sm86-build\bin -EnableHags
```

It downloads release 0.4.3, checks its SHA-256, and copies into `bin`:

- `dxgi.dll` from the release's `alternatives\dxgi.dll` (the release's
  `version.dll` is not used: larp does not import `version.dll`, so it would
  never load);
- `dlssg_sm86.ini`;
- `dlssg_sm86\backend`, `dlssg_sm86\kernels`, `dlssg_sm86\runtime`.

Pass `-Zip <path>` to use an already downloaded
`dlssg-release-0.4.3-x64.zip`, and `-Full` to copy the optional
`sr`/`rr`/`xefg` folders as well (not needed by larp; the INI keeps those
features off).

Only one proxy DLL may sit beside `larp.exe`. In particular, do not also
put `version.dll`, `winmm.dll`, `dbghelp.dll`, `dinput8.dll` or `d3d12.dll`
there for this mod.

## Verify

Raise the mod's log to information level by setting `Level=2` in the
`[Logging]` section of `bin\dlssg_sm86.ini`. Each run then writes
`bin\dlssg_sm86\logs\dlssg_sm86.log`, which should contain:

- `log_session` with `exe` = `...\bin\larp.exe`;
- `arch_spoof_applied` for `sl.interposer.dll` and `sl.common.dll`;
- `backend_installed`, `runtime_redirect`, `install` with
  `executed_on_sm75_hardware: true`;
- `fg_gate_environment` with `"hags":{"enabled":true}`.

In `logs\play.log`, Streamline should be set up rather than skipped. In the
game, F10's frame generation should offer DLSS 2x/3x/4x; set the frame
generator to DLSS (the settings file key is `frame_generator = dlss`).
`fg_gate_hags_disabled` in the mod log means HAGS is still off: enable it
and reboot.

## Notes

- The mod and its setup are MIT-licensed; the bundled NVIDIA runtime and
  kernel pack are not. See the release's `LICENSE.md` and
  `THIRD_PARTY_NOTICES.txt`.
- On this Windows build the DXGI proxy does not export
  `DXGIDisableVBlankVirtualization`; the mod logs
  `proxy_forward_incomplete` and continues. larp does not call it.
- To uninstall: delete `bin\dxgi.dll`, `bin\dlssg_sm86.ini` and
  `bin\dlssg_sm86\`.
