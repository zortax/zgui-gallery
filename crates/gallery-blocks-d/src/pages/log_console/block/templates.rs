use super::line::Level;

/// One kind of message a source writes. Words in braces are filled in when a line is made:
/// `{ip}` a LAN address, `{ext}` an address outside, `{port}`, `{user}`, `{bad}` a guessed user
/// name, `{n}` a small number, `{id}` a container id, `{fp}` a key fingerprint, `{ms}`, `{nm}`
/// NetworkManager's own timestamp, `{unit}`, `{ctr}` a container name, `{folder}`, `{peer}`.
pub struct Template {
    pub source: u8,
    pub level: Level,
    pub weight: u16,
    /// Whether the template turns up in a burst: many lines of one source in a few milliseconds.
    pub burst: bool,
    pub text: &'static str,
    /// `MESSAGE_ID`, for the messages journald catalogues.
    pub message_id: Option<&'static str>,
}

const fn t(source: u8, level: Level, weight: u16, text: &'static str) -> Template {
    Template {
        source,
        level,
        weight,
        burst: false,
        text,
        message_id: None,
    }
}

const fn b(source: u8, level: Level, weight: u16, text: &'static str) -> Template {
    Template {
        burst: true,
        ..t(source, level, weight, text)
    }
}

const fn id(
    source: u8,
    level: Level,
    weight: u16,
    text: &'static str,
    message_id: &'static str,
) -> Template {
    Template {
        message_id: Some(message_id),
        ..t(source, level, weight, text)
    }
}

use Level::{Critical, Debug, Error, Info, Notice, Warning};

const SSHD: u8 = 0;
const NM: u8 = 1;
const KERNEL: u8 = 2;
const SHELL: u8 = 3;
const SYSTEMD: u8 = 4;
const DOCKER: u8 = 5;
const FIREFOX: u8 = 6;
const CODE: u8 = 7;
const SYNC: u8 = 8;

// One template per line reads as the table it is, so formatting leaves these two alone.
#[rustfmt::skip]
pub const TEMPLATES: &[Template] = &[
    t(SSHD, Info, 6, "Accepted publickey for {user} from {ip} port {port} ssh2: ED25519 SHA256:{fp}"),
    t(SSHD, Info, 6, "pam_unix(sshd:session): session opened for user {user}(uid=1000) by {user}(uid=0)"),
    t(SSHD, Info, 6, "pam_unix(sshd:session): session closed for user {user}"),
    t(SSHD, Info, 5, "Received disconnect from {ip} port {port}:11: disconnected by user"),
    t(SSHD, Debug, 8, "debug1: Connection from {ip} port {port} on 10.0.4.2 port 22 rdomain \"\""),
    b(SSHD, Warning, 5, "Invalid user {bad} from {ext} port {port}"),
    b(SSHD, Info, 5, "Connection closed by invalid user {bad} {ext} port {port} [preauth]"),
    b(SSHD, Error, 2, "error: maximum authentication attempts exceeded for invalid user {bad} from {ext} port {port} ssh2 [preauth]"),
    b(SSHD, Notice, 2, "Disconnecting invalid user {bad} {ext} port {port}: Too many authentication failures [preauth]"),
    t(NM, Info, 8, "<info>  [{nm}] dhcp4 (wlp2s0): state changed new lease, address=10.0.4.2"),
    t(NM, Info, 4, "<info>  [{nm}] manager: NetworkManager state is now CONNECTED_GLOBAL"),
    t(NM, Notice, 3, "<info>  [{nm}] policy: set 'Orbit-5G' (wlp2s0) as default for IPv4 routing and DNS"),
    t(NM, Debug, 10, "<debug> [{nm}] platform: (wlp2s0) signal: link changed: 3: wlp2s0 <UP,LOWER_UP> mtu 1500"),
    t(NM, Debug, 6, "<debug> [{nm}] dns-mgr: update-dns: updating resolv.conf (systemd-resolved)"),
    b(NM, Info, 6, "<info>  [{nm}] device (wlp2s0): supplicant interface state: completed -> 4way_handshake"),
    b(NM, Info, 6, "<info>  [{nm}] device (wlp2s0): supplicant interface state: 4way_handshake -> completed"),
    b(NM, Warning, 3, "<warn>  [{nm}] dhcp4 (wlp2s0): request timed out"),
    t(NM, Info, 2, "<info>  [{nm}] device (wlp2s0): roamed to BSSID 3C:84:6A:1F:22:9E (Orbit-5G), signal 71%"),
    t(KERNEL, Info, 8, "wlp2s0: authenticate with 3c:84:6a:1f:22:9e (local address=f4:a4:75:0c:8e:21)"),
    t(KERNEL, Info, 8, "wlp2s0: associated"),
    b(KERNEL, Info, 4, "usb 3-2: new high-speed USB device number {n} using xhci_hcd"),
    b(KERNEL, Info, 4, "usb 3-2: New USB device found, idVendor=05ac, idProduct=12a8, bcdDevice=12.03"),
    b(KERNEL, Info, 3, "usb 3-2: Product: iPhone, Manufacturer: Apple Inc."),
    t(KERNEL, Debug, 6, "[UFW BLOCK] IN=wlp2s0 OUT= SRC={ext} DST=10.0.4.2 LEN=60 TOS=0x00 PROTO=TCP SPT={port} DPT=23"),
    t(KERNEL, Warning, 3, "nvme0n1: I/O {n} QID 3 timeout, completion polled"),
    t(KERNEL, Notice, 3, "audit: type=1400 apparmor=\"DENIED\" operation=\"open\" profile=\"snap.spotify\" name=\"/proc/{n}/maps\""),
    t(KERNEL, Error, 1, "amdgpu 0000:c4:00.0: amdgpu: [gfxhub] page fault (src_id:0 ring:24 vmid:3 pasid:32771)"),
    t(KERNEL, Warning, 2, "CPU3: Core temperature above threshold, cpu clock throttled (total events = {n})"),
    t(KERNEL, Critical, 1, "mce: [Hardware Error]: Machine check events logged"),
    b(SHELL, Warning, 6, "JS ERROR: TypeError: this._indicator is null — _sync@resource:///org/gnome/shell/ui/status/network.js:1874:9"),
    b(SHELL, Warning, 4, "Window manager warning: Overwriting existing binding of keysym 31 with keysym 31 (keycode a)."),
    t(SHELL, Debug, 10, "Gjs: [dash-to-dock@micxgx.gmail.com] refreshing app icons ({n} running)"),
    t(SHELL, Info, 3, "Registering session with GDM"),
    t(SHELL, Info, 4, "libinput error: event7 - PIXA3854:00 093A:0274 Touchpad: kernel bug: Touch jump detected and discarded."),
    t(SHELL, Error, 2, "Failed to set CRTC gamma: drmModeCrtcSetGamma on CRTC 81 failed: Permission denied"),
    t(SHELL, Warning, 3, "meta_window_set_stack_position_no_sync: assertion 'window->stack_position >= 0' failed"),
    t(SHELL, Debug, 6, "Gjs: [ding@rastersoft.com] desktop icons: rescanning ~/Desktop ({n} items)"),
    id(SYSTEMD, Info, 6, "Started session-{n}.scope - Session {n} of User {user}.", "39f53479d3a045ac8e11786248231fbf"),
    id(SYSTEMD, Info, 5, "Starting {unit}...", "7d4958e842da4a758f6c1cdc7b36dcc5"),
    id(SYSTEMD, Info, 5, "Finished {unit}.", "39f53479d3a045ac8e11786248231fbf"),
    t(SYSTEMD, Notice, 5, "{unit}: Deactivated successfully."),
    t(SYSTEMD, Debug, 10, "systemd-journald.service: Got notification message from PID 412 (WATCHDOG=1)"),
    t(SYSTEMD, Debug, 6, "user@1000.service: Child {port} belongs to user@1000.service."),
    t(SYSTEMD, Warning, 2, "systemd-timesyncd.service: Watchdog timeout (limit 3min)!"),
    id(SYSTEMD, Error, 1, "docker-cleanup.service: Main process exited, code=exited, status=1/FAILURE", "98e322203f7a4ed290d09fe03c09fe15"),
    id(SYSTEMD, Info, 3, "Reached target timers.target - Timer Units.", "39f53479d3a045ac8e11786248231fbf"),
    t(DOCKER, Info, 8, "level=info msg=\"ignoring event\" container={id} module=libcontainerd namespace=moby topic=/tasks/delete"),
    t(DOCKER, Debug, 10, "level=debug msg=\"Calling HEAD /_ping\""),
    t(DOCKER, Debug, 6, "level=debug msg=\"Calling GET /v1.47/containers/json?all=1\""),
    b(DOCKER, Info, 5, "level=info msg=\"Container {ctr} health status changed\" status=healthy duration={ms}ms"),
    b(DOCKER, Warning, 4, "level=warning msg=\"cleaning up after shim disconnected\" id={id} namespace=moby"),
    b(DOCKER, Info, 4, "level=info msg=\"shim disconnected\" id={id} namespace=moby"),
    t(DOCKER, Error, 2, "level=error msg=\"Handler for POST /v1.47/containers/{ctr}/start returned error: Bind for 0.0.0.0:5432 failed: port is already allocated\""),
    t(FIREFOX, Warning, 5, "[Parent 4412, Main Thread] WARNING: Failed to create DBus proxy for org.a11y.Bus: Timeout was reached"),
    t(FIREFOX, Debug, 8, "console.log: Sync: Engine tabs finished sync in {ms} ms"),
    t(FIREFOX, Error, 2, "[GFX1-]: Failed to lock new back buffer."),
    t(FIREFOX, Info, 4, "[Child {port}, MediaDecoderStateMachine #1] WARNING: Decoder=7f2c3a10 Decode error: NS_ERROR_DOM_MEDIA_FATAL_ERR"),
    t(CODE, Info, 6, "[main 2026-10-17] update#setState idle"),
    t(CODE, Warning, 3, "[main] Extension host (LocalProcess pid: {port}) is unresponsive."),
    t(CODE, Debug, 8, "[renderer] rust-analyzer: indexing ~/Projects/orbit ({n} of 412 crates)"),
    t(CODE, Error, 1, "[main] [UtilityProcess id: 3, type: fileWatcher, pid: {port}]: crashed with code 15 and reason 'killed'"),
    t(SYNC, Info, 6, "INFO: Completed initial scan of sendreceive folder \"{folder}\" ({n} files)"),
    t(SYNC, Info, 5, "INFO: Device {peer} client is \"syncthing v1.29.2\" named \"orbit-nas\" at tcp://10.0.4.9:22000"),
    t(SYNC, Debug, 6, "DEBUG: Folder \"{folder}\": pulled {n} items, {ms} KiB"),
    t(SYNC, Warning, 2, "WARNING: Failed to exchange Hello messages with {peer} at {ext}:22000: i/o timeout"),
];

/// What the kernel and systemd say in the first seconds of the boot, in order.
#[rustfmt::skip]
pub const BOOT: &[(u8, Level, &str)] = &[
    (KERNEL, Notice, "Linux version 6.17.2-arch1-1 (linux@archlinux) (gcc (GCC) 15.2.1 20250813, GNU ld (GNU Binutils) 2.45.0) #1 SMP PREEMPT_DYNAMIC Sun, 12 Oct 2026 09:14:33 +0000"),
    (KERNEL, Info, "Command line: initrd=\\initramfs-linux.img root=UUID=5e1f0c3a-9b7d-4e2a-8f61-d2c4b3a9e017 rw quiet splash"),
    (KERNEL, Info, "DMI: Framework Laptop 13 (AMD Ryzen 7040Series)/FRANMDCP07, BIOS 03.05 03/29/2024"),
    (KERNEL, Info, "x86/split lock detection: #DB: warning about user-space split_locks"),
    (KERNEL, Info, "Memory: 31906452K/32945508K available (18432K kernel code, 2210K rwdata)"),
    (KERNEL, Info, "smpboot: CPU0: AMD Ryzen 7 7840U w/ Radeon 780M Graphics (family: 0x19, model: 0x74)"),
    (KERNEL, Info, "ACPI: Added _OSI(Linux-Dell-Video)"),
    (KERNEL, Info, "pci 0000:c4:00.0: [1002:15bf] type 00 class 0x030000 PCIe Legacy Endpoint"),
    (KERNEL, Info, "nvme nvme0: 16/0/0 default/read/poll queues"),
    (KERNEL, Info, " nvme0n1: p1 p2 p3"),
    (KERNEL, Warning, "ACPI BIOS Error (bug): Could not resolve symbol [\\_SB.PCI0.GPP7.UP00.DP40], AE_NOT_FOUND (20250404/dswload2-162)"),
    (KERNEL, Info, "EXT4-fs (nvme0n1p2): mounted filesystem 5e1f0c3a-9b7d-4e2a-8f61-d2c4b3a9e017 r/w with ordered data mode."),
    (SYSTEMD, Info, "systemd 258.1-1-arch running in system mode (+PAM +AUDIT -SELINUX +APPARMOR +IMA +SMACK +SECCOMP +GCRYPT)"),
    (SYSTEMD, Info, "Detected architecture x86-64."),
    (SYSTEMD, Info, "Hostname set to <orbit-ws>."),
    (KERNEL, Info, "amdgpu 0000:c4:00.0: amdgpu: SMU is initialized successfully!"),
    (KERNEL, Info, "[drm] Initialized amdgpu 3.64.0 for 0000:c4:00.0 on minor 1"),
    (SYSTEMD, Info, "Started systemd-journald.service - Journal Service."),
    (SYSTEMD, Info, "Mounted tmp.mount - Temporary Directory /tmp."),
    (KERNEL, Info, "mt7921e 0000:01:00.0: ASIC revision: 79220010"),
    (KERNEL, Warning, "Bluetooth: hci0: Failed to read codec capabilities (-56)"),
    (SYSTEMD, Info, "Reached target sysinit.target - System Initialization."),
    (SYSTEMD, Info, "Starting NetworkManager.service - Network Manager..."),
    (NM, Info, "<info>  [1792217564.2201] NetworkManager (version 1.54.1-1) is starting... (boot:3f2a9c41-d07e-4b8c-9a5e-61d2b8f0c7a4)"),
    (NM, Info, "<info>  [1792217564.2209] Read config: /etc/NetworkManager/NetworkManager.conf"),
    (SYSTEMD, Info, "Started NetworkManager.service - Network Manager."),
    (SYSTEMD, Info, "Started sshd.service - OpenSSH Daemon."),
    (SSHD, Info, "Server listening on 0.0.0.0 port 22."),
    (SSHD, Info, "Server listening on :: port 22."),
    (SYSTEMD, Info, "Starting docker.service - Docker Application Container Engine..."),
    (DOCKER, Info, "level=info msg=\"Starting up\""),
    (DOCKER, Info, "level=info msg=\"Loading containers: start.\""),
    (DOCKER, Info, "level=info msg=\"Loading containers: done.\""),
    (DOCKER, Info, "level=info msg=\"Docker daemon\" commit=8a4b0c2 containerd-snapshotter=false storage-driver=overlay2 version=28.5.1"),
    (SYSTEMD, Info, "Started docker.service - Docker Application Container Engine."),
    (NM, Info, "<info>  [1792217566.9133] device (wlp2s0): Activation: successful, device activated."),
    (SYSTEMD, Info, "Reached target graphical.target - Graphical Interface."),
    (SHELL, Info, "Running GNOME Shell (using mutter 49.1) as a Wayland display server"),
    (SHELL, Info, "Using public X11 display :0, (using :1 for managed services)"),
    (SHELL, Warning, "Failed to open file /etc/xdg/autostart/orbit-tray.desktop: No such file or directory"),
    (SYNC, Info, "INFO: syncthing v1.29.2 \"Gold Grasshopper\" (go1.25.1 linux-amd64) builder@archlinux"),
    (SYNC, Info, "INFO: My ID: 7K3QW2D-HZ6Q2DR-PNTV6CU-RHVT6KA-JJ3BC2K-N4F5OQB-7DFFA3D-QQ7TPAR"),
];
