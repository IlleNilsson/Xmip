# Getting started with Xmip

From nothing to an Xmip node on your own computer that carries a file from
one folder to another while you watch it in a Web Browser tab. Once
PowerShell 7 is installed, every command runs in an Xmip PowerShell Console
at the root of your clone, the same on Windows, Linux and macOS.

## What Xmip is

Xmip is a messaging and integration platform in Rust, in the place of
BizTalk and MuleSoft: it receives data, keeps it safe, processes it and
delivers it, on your premises and offline. Its words are defined in
[terminology.md](terminology.md). There is no release yet: you build it.

## What you need

PowerShell 7.7.0 or later, not Windows PowerShell 5.1, and Git. On Linux,
register Microsoft's package repository first:

```sh
winget install --id Microsoft.PowerShell --exact     # Windows
winget install --id Git.Git --exact                  # Windows
sudo apt-get install --yes powershell git            # Debian, Ubuntu
sudo dnf install --assumeyes powershell git          # Fedora, RHEL, AlmaLinux
brew install --cask powershell                       # macOS
brew install git                                     # macOS
```

The estate's own command installs the rest, Rust and the .NET SDK among it.

## Get the code

Start `pwsh`, clone Xmip with all its modules and load the estate's module:

```powershell
git config --global core.longpaths true                  # Windows, once
git clone --recursive https://github.com/xmip-io/Xmip.git
Set-Location -Path Xmip
Import-Module -Name ./Xmip/Xmip.psd1
Install-XmipModule
Install-XmipPrerequisite -Role developer
Install-XmipPrerequisite -Role developer -Install
```

`Install-XmipModule` links the module into your module path, so later
sessions need only `Import-Module -Name Xmip`. `Install-XmipPrerequisite`
says what is missing; with `-Install` it installs it and compiles RocksDB,
the runtime's store, twenty minutes or more the first time. It never
elevates: it says `NEEDS ELEVATION` or `MANUAL` and prints what to run.

## Build the Xmip Service

`xmip-service` is the one program that runs a node, built for a site: what a
deployment runs on and does. `personal-computer` is one computer that
handles files and keeps its own storage. See the plan, then build; the
program lands in `target/debug`:

```powershell
Build-XmipService -Site personal-computer -WhatIf
Build-XmipService -Site personal-computer
```

## Write a cluster file

A cluster is configured in one file, `cluster.xmip`. This one has a node,
`first`, and an Xmip Application, `FileCopy`, that sends every file dropped
in one folder to another. `.local-work` is ignored by Git.

```powershell
New-Item -ItemType Directory -Force `
    -Path .local-work/node/config, .local-work/node/in, .local-work/node/out
Set-Content -Path .local-work/node/config/cluster.xmip -Value @'
[service]
name = "xmip"
cluster_name = "learning"

[[xmip_applications]]
name = "FileCopy"

[[xmip_applications.receive_ports]]
name = "In"

[[xmip_applications.receive_locations]]
name = "Drop"
receive_port = "In"
depth = "light"

[[xmip_applications.send_ports]]
name = "Out"

[[xmip_applications.subscriptions]]
id = "every-dropped-file"
destination = { send-port = "Out" }
filter = "xmip.transport.mechanism = 'circumstance'"

[nodes.first]
roles = "executing, storage"

[[nodes.first.applications]]
name = "FileCopy"

[[nodes.first.applications.receive_locations]]
name = "Drop"
node = "first"
address = ".local-work/node/in"
[nodes.first.applications.receive_locations.accept]
mechanism = ["circumstance"]
transport = "claimed"

[[nodes.first.applications.send_ports]]
name = "Out"
node = "first"
address = ".local-work/node/out"
'@
```

`[[xmip_applications]]` is the design; `[nodes.first]` binds it to the node,
which receives, processes and sends in one process (`executing`) and keeps
Xmip Storage (`storage`). A dropped file presents no identity, so `Drop`
accepts `circumstance`: whoever may write in the folder.
[cluster-configuration.md](../module/platform/configure/doc/cluster-configuration.md)
describes every key.

## Start the node

A node reads only its slice, `node.xmip`: its part of the cluster's file,
signed by the cluster's authority. On Linux and macOS, first name a folder
for the node's local endpoint. Then slice and start:

```powershell
if ($IsLinux) { $env:XMIP_RUNTIME_DIRECTORY = "$env:XDG_RUNTIME_DIR/xmip" }
if ($IsMacOS) { $env:XMIP_RUNTIME_DIRECTORY = "$env:TMPDIR/xmip" }
./target/debug/xmip-service --configuration .local-work/node/config/cluster.xmip `
    --node first --authority .local-work/node/config/authority `
    --slice > .local-work/node/config/node.xmip
./target/debug/xmip-service --configuration .local-work/node/config/node.xmip --console
```

`--authority` keeps the authority beside the node's configuration, where the
node checks the signature, and `>` writes the slice byte for byte. The node
says `accepts work` when it is ready and runs until Ctrl+C.

## Drop a file

From a second Xmip PowerShell Console at the root of the clone, write a file
beside the folder and move it in, as a producer does:

```powershell
Set-Content -Path .local-work/node/order.edi -Value 'ISA*00*first-order*'
Move-Item -Path .local-work/node/order.edi -Destination .local-work/node/in/
Get-Content -Path .local-work/node/out/order.edi
```

It arrives in `out` whole, under its name: within milliseconds on Windows,
within a second on Linux and macOS. On its way it was received, accepted,
kept in Xmip Storage as a Message, picked up by the Subscription and sent by
the Send Port `Out`, each step audited.

## Watch it in the web view

The node publishes what it says of itself in its data folder four times a
second. Start the web view over it; it builds itself first:

```powershell
Start-XmipOperationWeb -Snapshot .local-work/node/data/snapshot.xmip
```

Open <http://127.0.0.1:5087> in a Web Browser tab and drop another file. The
Monitor view follows receive, process and send; Configuration shows the
cluster's tree, and Topology how it communicates. Every part has a mood,
Fine, Paused, Working, Stressed, Exhausted or Done, and a part above one
that needs attention is Holding and names the cause beneath it.

## Stop it

```powershell
Stop-XmipOperationWeb
```

Then press Ctrl+C where the node runs. Nothing in Xmip starts on its own. To
change the node, edit `cluster.xmip`, slice again and start it again.

## Where next

- [The README](../README.md): Xmip per reader; *Rehearsal* runs the System
  Tests, walked through in [their README](../test/core/system-test/README.md).
- [Cluster](../module/platform/configure/doc/cluster-configuration.md) and
  [node](../module/platform/configure/doc/node-configuration.md)
  configuration: every section, transport and setting.
- [Packages](../deploy/package/README.md), sites among them, and
  [environments](../deploy/dsc/README.md) on virtual machines or containers.
- The surfaces: [command line](../module/core/operation/cli/README.md),
  [PowerShell](../module/core/operation/powershell/README.md),
  [desktop and web](../module/core/operation/gui/README.md),
  [VS Code](../module/core/operation/gui/vscode/README.md).
- [The cluster's certificate authority](../module/core/capability/provision/internal-ca/README.md)
  and [the standard units](../module/core/capability/unit/README.md).
- [Decisions](decision/README.md), [architecture](architecture/) and
  [CONTRIBUTING.md](../CONTRIBUTING.md), before you change anything.
