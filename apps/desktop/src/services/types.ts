export type ServiceMode =
  | "adb"
  | "fastboot"
  | "download"
  | "edl"
  | "brom"
  | "preloader"
  | "dfu"
  | "recovery"
  | "mtp"
  | "diagnostic"
  | "unknown";

export type JobStatus =
  | "queued"
  | "running"
  | "succeeded"
  | "failed"
  | "cancelled";

export interface Chipset {
  vendor?: string;
}

export interface DeviceMatch {
  vendor_id: string;
  vendor_name: string;
  profile_id: string;
  profile_name: string;
  platform: string | null;
  chipset: string | null;
  modes: ServiceMode[];
  confidence: number;
  note: string | null;
}

export interface ProbeMatch {
  protocol: string;
  mode: ServiceMode;
  confidence: number;
  evidence: string;
}

export interface DeviceSummary {
  id: string;
  location: string;
  label: string;
  manufacturer: string | null;
  product: string | null;
  vendor_id: number;
  product_id: number;
  serial: string | null;
  modes: ServiceMode[];
  profile: DeviceMatch | null;
  protocols: ProbeMatch[];
  interface_count: number;
}

export interface EndpointDescriptor {
  address: number;
  direction: "in" | "out";
  transfer_type: "control" | "isochronous" | "bulk" | "interrupt";
  max_packet_size: number;
  interval: number;
}

export interface InterfaceDescriptor {
  number: number;
  class_code: number;
  subclass_code: number;
  protocol_code: number;
  endpoints: EndpointDescriptor[];
}

export interface DeviceDetails {
  device: DeviceSummary;
  interfaces: InterfaceDescriptor[];
}

export interface RawUsbDevice {
  id: string;
  location: string;
  label: string;
  manufacturer: string | null;
  product: string | null;
  vendor_id: number;
  product_id: number;
  interface_count: number;
  compatible: boolean;
}

export interface ProtocolInfo {
  id: string;
  name: string;
  description: string;
  support: string;
  validation: string;
  capabilities: string[];
  limitations: string[];
}

export interface AdbStatus {
  version: number | null;
  error: string | null;
}

export interface DbStats {
  vendors: number;
  profiles: number;
  usb_rules: number;
}

export interface SystemReport {
  version: string;
  os: string;
  arch: string;
  usb_devices: number | null;
  usb_error: string | null;
  adb: AdbStatus;
  db: DbStats;
  db_errors: number;
  config_dir: string;
  config_writable: boolean;
}

export interface AdbDevice {
  serial: string;
  state: string;
  product: string | null;
  model: string | null;
  device: string | null;
  transport_id: string | null;
}

export interface DashboardData {
  system: SystemReport;
  devices: DeviceSummary[];
  adb_devices: AdbDevice[];
  protocols: ProtocolInfo[];
}

export interface FlashPlan {
  partition: string;
  image: string;
  size: number;
  sha256: string | null;
}

export interface PreparedFlash {
  token: string;
  plan: FlashPlan;
  device: DeviceSummary;
  warnings: string[];
}

export interface PreparedErase {
  token: string;
  partition: string;
  device: DeviceSummary;
  warnings: string[];
}

export interface FirmwareInfo {
  path: string;
  size: number;
  kind: string;
  sha256?: string;
}

export interface VerifyResult {
  valid: boolean;
  expected: string;
  actual: string;
}

export interface ToolStatus {
  adb_path: string | null;
  adb_version: string | null;
  error: string | null;
}

export interface JobView {
  id: string;
  kind: string;
  title: string;
  device: string;
  status: JobStatus;
  progress: number | null;
  phase: string | null;
  message: string | null;
  logs: string[];
  error: string | null;
  result: unknown;
  created_at: number;
  started_at: number | null;
  finished_at: number | null;
  cancellable: boolean;
}
