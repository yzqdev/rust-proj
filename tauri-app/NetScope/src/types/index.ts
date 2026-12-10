export type HostStatus = 'up' | 'down' | 'unknown';
export type PortState = 'open' | 'closed' | 'filtered' | 'unknown';
export type ScanState = 'running' | 'paused' | 'completed' | 'cancelled' | 'failed';
export type ProbeMethod = 'icmp' | 'tcp' | 'arp' | 'udp' | 'combined';
export type RiskLevel = 'low' | 'medium' | 'high';
export type InterfaceKind = 'physical' | 'virtual' | 'vpn' | 'loopback' | 'unknown';

export interface ServiceInfo {
  name: string;
  version: string | null;
  banner: string | null;
  confidence: number;
  method: string;
}

export interface PortInfo {
  port: number;
  protocol: string;
  state: PortState;
  service: ServiceInfo | null;
  response_time_ms: number | null;
  checked_at: string;
}

export interface Device {
  id: string;
  ip: string;
  mac: string | null;
  mac_vendor: string | null;
  hostname: string | null;
  status: HostStatus;
  response_time_ms: number | null;
  ttl: number | null;
  ports: PortInfo[];
  os_guess: string | null;
  first_seen: string;
  last_seen: string;
  favorite: boolean;
  note: string | null;
  probe: 'confirmed' | 'unknown' | 'unsupported';
  detection_methods: string[];
}

export interface ScanConfig {
  name: string;
  target: string;
  method: ProbeMethod;
  timeout_ms: number;
  concurrency: number;
  resolve_hostname: boolean;
  resolve_mac: boolean;
  scan_ports: boolean;
  ports: number[];
  service_detection: boolean;
  rate_limit_ms: number;
  max_targets: number;
  risk_acknowledged: boolean;
}

export interface ScanStatistics {
  total: number;
  completed: number;
  up: number;
  down: number;
  open_ports: number;
  elapsed_ms: number;
  hosts_per_second: number;
}

export interface ScanSummary {
  id: string;
  name: string;
  target: string;
  state: ScanState;
  started_at: string;
  finished_at: string | null;
  duration_ms: number;
  total_hosts: number;
  online_hosts: number;
  open_ports: number;
  config_json: string;
  error: string | null;
}

export interface TargetPreview {
  count: number;
  first: string | null;
  last: string | null;
  risk: RiskLevel;
  warnings: string[];
}

export interface NetworkInterfaceInfo {
  name: string;
  description: string;
  mac: string | null;
  ipv4: string[];
  ipv6: string[];
  netmask: string | null;
  gateway: string | null;
  dns_servers: string[];
  kind: InterfaceKind;
  oper_status: 'up' | 'down' | 'unknown';
  speed_mbps: number | null;
  cidr: string | null;
}

export interface AppSettings {
  theme: 'light' | 'dark' | 'system';
  language: string;
  default_timeout_ms: number;
  default_concurrency: number;
  default_ports: number[];
  default_method: ProbeMethod;
  resolve_hostname: boolean;
  resolve_mac: boolean;
  service_detection: boolean;
  scan_ports: boolean;
  large_scan_threshold: number;
  public_range_warning: boolean;
  auto_save_history: boolean;
}

export interface ScanHistoryRecord {
  id: string;
  name: string;
  target: string;
  started_at: string;
  finished_at: string | null;
  duration_ms: number;
  total_hosts: number;
  online_hosts: number;
  open_ports: number;
  config_json: string;
  devices_json: string;
  created_at: string;
}

export interface ScanDiff {
  added: string[];
  removed: string[];
  changed: Array<{
    ip: string;
    changes: Record<string, { old: string | null; new: string | null }>;
  }>;
}

export interface ScanTemplate {
  id: string;
  name: string;
  description: string;
  config: ScanConfig;
  created_at: string;
}

export interface PortPreset {
  name: string;
  ports: number[];
}

export interface HostDiscoveredEvent {
  task_id: string;
  devices: Device[];
}

export interface StatisticsEvent {
  task_id: string;
  statistics: ScanStatistics;
}

export interface ScanStateEvent {
  task_id: string;
  state: ScanState;
  message: string | null;
}

export interface AppErrorPayload {
  code: string;
  message: string;
}
