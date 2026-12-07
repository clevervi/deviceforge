import { invoke } from "@tauri-apps/api/core";
import type {
  AdbDevice,
  DashboardData,
  DeviceDetails,
  DeviceSummary,
  FirmwareInfo,
  JobView,
  PreparedErase,
  PreparedFlash,
  ProtocolInfo,
  RawUsbDevice,
  SystemReport,
  ToolStatus,
  VerifyResult,
} from "./types";

export const api = {
  getDashboard: () => invoke<DashboardData>("get_dashboard"),
  scanDevices: () => invoke<DeviceSummary[]>("scan_devices"),
  scanAllUsb: () => invoke<RawUsbDevice[]>("scan_all_usb"),
  getDeviceDetails: (id: string) =>
    invoke<DeviceDetails>("get_device_details", { id }),
  listProtocols: () => invoke<ProtocolInfo[]>("list_protocols"),
  getDoctor: () => invoke<SystemReport>("get_doctor"),
  inspectFirmware: (path: string) =>
    invoke<FirmwareInfo>("inspect_firmware", { path }),
  verifyFirmware: (path: string, sha256: string) =>
    invoke<VerifyResult>("verify_firmware", { path, sha256 }),
  exportEvidence: (path: string) =>
    invoke<string>("export_evidence", { path }),
  getTools: () => invoke<ToolStatus>("get_tools"),
  startAdbServer: () => invoke<string>("start_adb_server"),
  listAdbDevices: () => invoke<AdbDevice[]>("list_adb_devices"),
  adbConnect: (address: string) =>
    invoke<string>("adb_connect", { address }),
  adbDisconnect: (address: string) =>
    invoke<void>("adb_disconnect", { address }),
  prepareFlash: (deviceId: string, partition: string, image: string) =>
    invoke<PreparedFlash>("prepare_flash", { deviceId, partition, image }),
  executeFlash: (token: string) =>
    invoke<string>("execute_flash", { token }),
  prepareErase: (deviceId: string, partition: string) =>
    invoke<PreparedErase>("prepare_erase", { deviceId, partition }),
  executeErase: (token: string) =>
    invoke<string>("execute_erase", { token }),
  startFastbootGetvar: (serial: string | null, variable: string) =>
    invoke<string>("start_fastboot_getvar", { serial, variable }),
  startFastbootReboot: (serial: string | null, target: string | null) =>
    invoke<string>("start_fastboot_reboot", { serial, target }),
  startAdbInfo: (serial: string) =>
    invoke<string>("start_adb_info", { serial }),
  startAdbShell: (serial: string, command: string) =>
    invoke<string>("start_adb_shell", { serial, command }),
  startAdbPush: (serial: string, local: string, remote: string) =>
    invoke<string>("start_adb_push", { serial, local, remote }),
  startAdbPull: (serial: string, remote: string, local: string) =>
    invoke<string>("start_adb_pull", { serial, remote, local }),
  startAdbReboot: (serial: string, target: string | null) =>
    invoke<string>("start_adb_reboot", { serial, target }),
  startMtkHandshake: (serial: string | null) =>
    invoke<string>("start_mtk_handshake", { serial }),
  startEdlHello: (serial: string | null) =>
    invoke<string>("start_edl_hello", { serial }),
  listJobs: () => invoke<JobView[]>("list_jobs"),
  cancelJob: (id: string) => invoke<boolean>("cancel_job", { id }),
  getAppVersion: () => invoke<string>("get_app_version"),
};
