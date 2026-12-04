# Packages: what puts a node on a machine

What an end user installs to get Xmip started (ADR-0015, amendment
2026-10-13). Each package carries three programs, `xmip-service`, the
runtime library and `xmip`, the command line, all built from a site by
`Build-XmipService -Site <name>` (`deploy/site`), puts `xmip` on `PATH`
where it has an installer (below), and runs one command once they are on
disk:

```text
xmip-service --configuration <layout>/config/cluster.xmip \
  --node <node> --cluster <cluster> --install
```

That command — written once, in `xmip-service` (`.src/service/install.rs`)
— lays the node out (`bin`, `config`, `modules`, `data`, `logs`; clause 10),
writes a starter cluster `cluster.xmip` where there is none (one node,
offline; its local operate endpoint, `xmip-<node>`, always starts and needs
no line), slices the
node's `node.xmip` from it, writes the command line's `cli.toml` beside
`xmip` where there is none, makes `data/audit`, and registers the Xmip
Service `xmip-<node>` the way `registration.rs` defines it, to start with
the machine, and starts it. Removal runs
`xmip-service --configuration <layout>/config/node.xmip --uninstall`,
which stops the service, waits for the drain and removes it; configuration,
`cli.toml`, data, audit and logs stay (ADR-0040). No package keeps its own
copy of the layout, the starter, `cli.toml` or the registration.

| folder | package | status |
| --- | --- | --- |
| `windows/` | MSI per architecture (x64, arm64), WiX Toolset 7, and its winget manifest | **written, not built**: WiX 7 refuses to build until its EULA is accepted (below) |
| `linux/` | `.deb` and `.rpm` from one nfpm definition, systemd | the `.rpm` built on Linux x86-64 and installed on AlmaLinux 10.2 by the environment templates (2026-11-11); the `.deb` built by the same definition, installed nowhere yet |
| `macos/` | `.pkg` (pkgbuild and productbuild), launchd | **written, not built** |
| `archive/` | the portable archive, zip | built and run on Windows x64; tar.gz for Linux and macOS not built |

The macOS definition is complete as written and has never been built or
installed; nothing here claims it works. A Linux package is built on Linux,
where `Build-XmipService -Package rpm` or `deb` runs nfpm; the CI and the
landing build Windows alone.

**Build from a site whose node starts on its own.** A one-machine node is
its own embedded Storage node and needs SQLite, which only the `storage`
role brings; every one-machine example site carries it (the owner,
2026-10-20: a one-machine node carries the Storage role), and
`personal-computer` also links the `location` policy, so a file dropped in
is received and sent on. The owner decides which site an end user's
package is built from (ADR-0015, amendment 2026-10-13).

## Sites

Nobody builds "all of Xmip". `Build-XmipService` builds `xmip-service` for
a **site**: one deployment's choice of what it runs on and what it does. A
site is a small TOML file under `deploy/site/`, and it names three things:

- one **target**, what the program runs on: `device`, `edge`, `computer`,
  `server` or `hosted`;
- the node **roles** it serves: `receiving`, `processing`, `sending`,
  `executing` (all three in one process), `operational`, `monitoring`,
  `development` or `storage`;
- the **technologies** chosen, by repository name, such as
  `xmip-core-transport-file`.

This is `deploy/site/personal-computer.xmip`, its comments left out:

```toml
description = "A person's computer: files and mail, one node of its own."

target = "computer"

roles = ["executing", "monitoring", "storage"]

technologies = [
  "xmip-core-transport-file",
  "xmip-core-transport-ftp",
  "xmip-core-transport-http",
  "xmip-core-transport-sftp",
  "xmip-core-transport-smtp",
  "xmip-core-transport-imap",
  "xmip-core-authorize-location",
  "xmip-core-route-content",
  "xmip-core-path-edi",
]
```

`xmip-core-authorize-location` is the `location` policy, which admits at
each Location the node starts what its configuration says; without a
policy nothing is permitted. The other example sites are `b2b-exchange`,
`factory-gateway`, `field-sensor` and `hospital-interface`. What a target
and a role bring is under `deploy/profile/`.

`Build-XmipService -Site personal-computer -WhatIf` answers the plan and
builds nothing: the site, its target, roles and technologies, the cargo
features they make and the cargo command. `Unlinked` names a technology the
site chose that `xmip-service` has no feature for yet: said, not refused.
`-CargoArgument '--release'` builds it optimized. A site of your own is a
file anywhere; give its path instead of a name:

```powershell
New-Item -ItemType Directory -Force -Path .local-work/site
Copy-Item -Path deploy/site/personal-computer.xmip `
    -Destination .local-work/site/my-computer.xmip
Build-XmipService -Site ./.local-work/site/my-computer.xmip -WhatIf
```

The build sets what is possible; the node's configuration picks from it
when the node starts. A technology the site does not name is not in the
program, and a Location that asks for it is refused when the node starts. A
role or a technology the target cannot have is refused before anything is
built, and the refusal says why. The program lands in `target/debug/` at
the root of the estate (`target/release/` with `--release`), or under
`CARGO_TARGET_DIR` where it is set.

## The command line

`xmip`, the Rust command line (`module/core/operation/cli`), is built by
`-Package` beside `xmip-service`, with the same cargo arguments, into the
same target directory, since every crate is a member of the estate's one
workspace, and goes in every package (ADR-0015, amendments 2026-11-19 and
2026-11-20):

| package | `xmip` is | on `PATH` as |
| --- | --- | --- |
| MSI | `Program Files\Xmip\bin\xmip.exe` | that folder, added to the machine's `PATH` while Xmip is installed |
| `.deb`, `.rpm` | `/opt/xmip/bin/xmip` | `/usr/bin/xmip`, a link the package owns |
| macOS `.pkg` | `/opt/xmip/bin/xmip` | `/usr/local/bin/xmip`, a link `postinstall` makes |
| archive | `xmip/bin/xmip.exe` | not at all: add `bin` to `PATH` yourself, or name the program |

Which node it reads is said in `cli.toml` beside it. A package ships none:
the one a developer's build copies beside the executable follows the
System Tests, so `New-XmipPackage` stages the three programs alone, and
`xmip-service --install` writes the installed node's, `Surface = "local"`
at the node's local endpoint, where there is none, and keeps it on removal.
Until one is there, `--local xmip-<node>` on the line names the node.

## Windows

```powershell
Build-XmipService -Site personal-computer -CargoArgument '--release' -Package msi, archive
```

Makes, under `.local-work/package/<version>/`:
`xmip-<version>-<site>-x64.msi`, `winget/<version>/` (the manifest, three
files, schema 1.28.0, generated from the MSI) and
`xmip-<version>-<site>-windows-x64.zip`. `--target aarch64-pc-windows-msvc`
in `-CargoArgument` makes the arm64 MSI.

- **WiX 7 needs its EULA accepted.** WiX Toolset 7 (NuGet
  `WixToolset.Sdk` 7.0.1) is under the Open Source Maintenance Fee, and it
  builds nothing until its EULA is accepted once per user and machine.
  That is the owner's decision; until it is made, `-Package msi` is
  REFUSED, naming the command that accepts it.
- **Install**: `msiexec /i <msi>` from an elevated prompt, optionally with
  `XMIP_NODE=<node> XMIP_CLUSTER=<cluster>`; each is the computer's name
  otherwise, and the cluster is used where the machine's `cluster.xmip` names
  none. Binaries go to `Program Files\Xmip\bin`, which goes on the
  machine's `PATH`, the rest of the layout to `ProgramData\Xmip`. The
  service runs as LocalSystem, the platform default,
  unless `XMIP_ACCOUNT="NT SERVICE\xmip-<node>"` names its own virtual
  account, which is given what the node reads and writes (`xmip-service
  --install --account`); which account a node should run as is the
  environment templates' draft of 2026-10-21, for the owner to decide
  (ADR-0015, amendments 2026-10-13 and 2026-10-21).
- **Remove**: Apps in Settings, or `msiexec /x <msi>`.

## Linux

On a Linux machine with nfpm 2.48 on `PATH` (`prerequisite.toml`), cargo,
libclang and a C++ compiler, the build directory on the Linux filesystem:

```text
Build-XmipService -Site personal-computer -CargoArgument '--release' -Package rpm
```

Makes `xmip-<version>-<site>-linux-x64.rpm` under
`.local-work/package/<version>/`, `-Package deb` the `.deb`: nfpm runs in
`deploy/package/linux` with `XMIP_BINARY_DIRECTORY`, `XMIP_VERSION` and
`XMIP_ARCH` (`amd64`, or `arm64` with `--target aarch64-unknown-linux-gnu`)
set to the staged build (`New-XmipLinuxPackage`). On 2026-11-11 the `.rpm`
was built in the WSL AlmaLinux guest, the systemd branches of
`xmip-service --install` compiled for the first time with no change, and
installed by both environment templates on AlmaLinux 10.2. The layout
is `/opt/xmip`; the unit is `/etc/systemd/system/xmip-<node>.service`, and
its `RuntimeDirectory=xmip/xmip-<node>` makes `/run/xmip/xmip-<node>` for
the node's account and `/run/xmip` above it root's, where the node's local
endpoint is, `/run/xmip/xmip-<node>/xmip-<node>.sock`: the folder is named as
the endpoint the node's configuration names at install, `xmip-<node>`
unless its `[operate] local` names another (ADR-0014, amendment
2026-11-15).
`postinstall.sh` runs `--install`, `preremove.sh` runs `--uninstall` on
removal only, never on an upgrade; the package owns its three files under
`/opt/xmip/bin` and the link `/usr/bin/xmip`. `XMIP_NODE`, `XMIP_CLUSTER` and
`XMIP_ACCOUNT` in the installer's environment say the node, the cluster and
the account its unit runs as, `User=` (root unless said), as the MSI's
properties do; the macOS `postinstall` takes the same three.

## macOS (written, not built)

Stage the three programs under `<staging>/opt/xmip/bin`, then:

```text
pkgbuild --root <staging> --identifier io.github.xmip-io.xmip \
  --version <version> --scripts deploy/package/macos/scripts \
  --install-location / xmip-node.pkg
productbuild --distribution deploy/package/macos/distribution.xml \
  --package-path <folder of xmip-node.pkg> xmip-<version>.pkg
```

The layout is `/opt/xmip`; the daemon is
`/Library/LaunchDaemons/xmip-<node>.plist`, and beside it
`xmip-<node>.run.plist` makes `/var/run/xmip/xmip-<node>` for the node's
account, and `/var/run/xmip` above it root's, at every boot, since macOS
empties `/var/run` as it starts; the node's local endpoint is
`/var/run/xmip/xmip-<node>/xmip-<node>.sock`. macOS has no removal for a
package: `sudo /opt/xmip/bin/xmip-service --configuration
/opt/xmip/config/node.xmip --uninstall` removes the daemon and keeps
everything else, and `sudo rm /usr/local/bin/xmip` the command line's
link. A `.pkg` people can open is signed with a Developer ID Installer
certificate and notarized, which needs the owner's Apple Developer Program
membership.

## The phone app

`Build-XmipService -Remote Android -Package apk -Address <host:port>` makes
`.local-work/package/<version>/xmip-operations-<version>-android.apk`:
the operator app for an Android phone, `Xmip.Operations` published for
`net11.0-android` with the runtime's two Android libraries, signed with the
Android SDK's debug key for side-loading, never for a store (ADR-0014,
amendment 2026-10-22). `adb install -r <apk>` puts it on a phone with USB
debugging on.

The desktop host is the phone app too (ADR-0014, amendment 2026-10-14): on
Android it follows one node over its operate listener and observes it.
`-Address` names that node, `host:port` of its operate listener: for DS1
on the virtual machines `Deploy-XmipEnvironment` made, the address the
deploy gave it, which `deployed.toml` in the environment's private state
says (`../dsc/README.md`), the one below an example; on a network the phone
reaches, over the Wi-Fi of a host that routes to it or a VPN:

```powershell
Build-XmipService -Remote Android -Package apk -Address 10.77.0.53:7401
adb install -r .local-work/package/0.1.1/xmip-operations-0.1.1-android.apk
```

The build needs the maui-android workload, the Android SDK and NDK and
Microsoft's OpenJDK 21, each optional in `prerequisite.toml`, which says how
to install each; none needs Node.js. Instead of `adb`, copy the file to the
phone and open it there, allowing installs from that source. On the phone
the app reads the node it follows from the document shipped inside it, the
one `-Address` wrote, and makes its key in the Android Keystore on its
Certificate page; the cluster's authority signs the request it shares
(ADR-0034, amendment 2026-10-15). The keeper has not run on a phone yet:
the first phone that runs it proves it (ADR-0014, amendment 2026-10-22).

## The archive

`archive/README.md` is the archive's own README, for a person who wants no
installer: the same `--install` and `--uninstall`, or a node in a terminal
without registering anything.
