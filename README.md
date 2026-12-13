<h1 align="center">Gns3 - Network Simulation and Emulation Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0891b2?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Gns3 - network simulator, virtual lab, device emulation, topology design, Cisco labs</i></p>

<p align="center"><img src="./assets/cover.png" alt="Gns3 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Windows Installer</h2>

<p align="center">
  <a href="https://joeborisov.github.io/gns3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Gns3
​
GNS3 is an open-source network simulation and emulation platform maintained by the GNS3 project. Network engineers and students use it to design topologies, run virtual routers and switches, and connect to real hardware, with a Windows client for local and remote labs.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Dual-core with VT-x/AMD-V | Quad-core with virtualization enabled |
| RAM | 4 GB | 16 GB or more for multi-device labs |
| Network | Standard Ethernet adapter | Gigabit adapter plus a second NIC for bridging |
| Storage | 5 GB free | 40 GB SSD for appliance images |
| Product-specific | GNS3 VM or local server backend | GNS3 VM in VMware Workstation or VirtualBox |

## Recipes
​
### Recipe 1: Create your first local project and topology

Build an empty workspace where devices will be placed.

1. Open GNS3 and click File > New blank project.
2. Name the project and set the local server as the server type.
3. Click OK, then drag a device from the Device panel onto the canvas.
4. Click the Apply button in the toolbar to save the topology.

**Gotcha:** Unsaved changes are lost if you close the project before clicking Apply.
​
### Recipe 2: Import an appliance template

Add a vendor device template so routers and switches appear in the device list.

1. Go to File > Import appliance.
2. Select the `.gns3a` appliance file from your downloads folder.
3. Choose Install the appliance on the local server when prompted.
4. Pick the appliance image file and click Finish.

**Gotcha:** The appliance image must match the template version or the device fails to boot.

### Recipe 3: Wire devices together and start the lab

Connect nodes with links and power on the topology.

1. Click the Link tool in the left toolbar.
2. Click a source node, pick an interface, then click the target node interface.
3. Repeat for each required connection.
4. Click the Start all devices button in the toolbar.
5. Open a console with a right-click on a node and select Console.

**Gotcha:** A red link dot means the interface is down or the endpoint device is stopped.

### Recipe 4: Configure a device console session

Open a terminal on a running device and verify connectivity.

1. Right-click the running node and choose Console.
2. Wait for the boot banner in the console window.
3. Assign an IP address to the interface from the device CLI.
4. Run ping between two nodes to confirm the link is active.

**Gotcha:** Console windows open in the app set under Edit > Preferences > Console settings, so a missing terminal blocks startup.

### Recipe 5: Save and export a project snapshot

Capture the full lab state so it can be restored or shared.
​
1. Click File > Save project to persist the running topology.
2. Click File > Export portable project.
3. Choose a destination folder and confirm the export.
4. Reimport later with File > Import portable project.

**Gotcha:** Portable exports can be large when appliance images are bundled, so check free disk space first.

### Recipe 6: Connect to a remote GNS3 server

Point the client at a server running on another machine.

1. Open Edit > Preferences > Server.
2. Add a new remote server with the host IP and port 3080.
3. Click Apply, then set the remote server as active in the project dialog.
4. Create a new project against that server and add a node.

**Gotcha:** The remote host firewall must allow TCP 3080 or the client shows a server connection error.

## FAQ

### How do I switch a project between the local server and the GNS3 VM?

Open the project dialog when creating a new workspace and pick the server entry you want. Existing projects stay bound to the server they were created on, so recreate the project to move it.

### Why does a device show a red icon after starting?

The red icon means the node failed to boot, usually because the appliance image path is wrong or the image version does not match the template. Check the device log under the node context menu.

### Can I connect GNS3 to physical hardware on my network?

Yes. Add a cloud node to the topology and bind it to a physical adapter, then link the cloud to a virtual device. The adapter must be dedicated to the lab or the host loses network access.

### Where are projects and images stored on Windows?

Projects default to the GNS3 projects folder under your user profile, and appliance images sit in the images directory configured in Preferences. Both paths can be changed in the General settings.

## Notes

GNS3 is an open-source project maintained by the GNS3 project and its contributors. Cisco, VMware, VirtualBox, and other product names are trademarks of their respective owners. This page is an independent guide and is not affiliated with or endorsed by those vendors.

<!-- m:7ecdabac7a -->
