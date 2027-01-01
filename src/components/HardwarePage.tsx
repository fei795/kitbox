import React, { useState } from "react";
import {
  Check,
  Copy,
  Cpu,
  HardDrive,
  Laptop,
  MemoryStick,
  Monitor,
  Network,
  RefreshCw,
  Server,
} from "lucide-react";
import { HardwareSnapshot } from "../types/kitbox";
import { api } from "../lib/api";

interface HardwarePageProps {
  snapshot: HardwareSnapshot | null;
  loading: boolean;
  onRefresh: () => void;
  onNotify: (msg: string) => void;
}

export const HardwarePage: React.FC<HardwarePageProps> = ({
  snapshot,
  loading,
  onRefresh,
  onNotify,
}) => {
  const [copied, setCopied] = useState(false);

  const handleCopy = async () => {
    if (!snapshot) return;
    try {
      const text = await api.formatHardwareSpec(snapshot);
      await navigator.clipboard.writeText(text);
      setCopied(true);
      onNotify("硬件配置清单已复制到剪贴板");
      setTimeout(() => setCopied(false), 1800);
    } catch {
      onNotify("复制失败，请检查剪贴板权限");
    }
  };

  if (!snapshot) {
    return (
      <div className="h-full flex flex-col items-center justify-center gap-3">
        <RefreshCw size={22} className="animate-spin" style={{ color: "var(--accent)" }} />
        <p className="text-[13.5px]" style={{ color: "var(--text-secondary)" }}>
          正在一次性读取本机静态硬件配置清单...
        </p>
      </div>
    );
  }

  return (
    <div className="page-enter max-w-[1060px] mx-auto flex flex-col gap-4 pb-6">
      {/* Hero Banner */}
      <div className="fluent-card p-4 flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-3.5">
          <div
            className="w-11 h-11 rounded-xl flex items-center justify-center shrink-0"
            style={{
              background: "var(--accent-soft)",
              color: "var(--accent)",
            }}
          >
            <Laptop size={22} />
          </div>
          <div>
            <div className="flex items-center gap-2.5 flex-wrap">
              <h1 className="text-[18px] font-semibold tracking-tight m-0 selectable">
                {snapshot.hostname}
              </h1>
              <span
                className="text-[11px] px-2 py-0.5 rounded-full font-medium"
                style={{ background: "var(--layer-subtle)", color: "var(--text-secondary)" }}
              >
                {snapshot.os.arch}
              </span>
              <span
                className="text-[11px] px-2 py-0.5 rounded-full font-medium"
                style={{ background: "var(--success-soft)", color: "var(--success)" }}
              >
                静态快照 · 零后台轮询
              </span>
            </div>
            <p className="text-[12.5px] mt-1 mb-0 selectable" style={{ color: "var(--text-secondary)" }}>
              {snapshot.os.name} {snapshot.os.version} ({snapshot.os.build}) · 已运行 {snapshot.os.uptime}
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={onRefresh}
            disabled={loading}
            className="fluent-btn"
            title="重新读取静态硬件信息"
          >
            <RefreshCw size={14} className={loading ? "animate-spin" : ""} />
            <span>刷新</span>
          </button>
          <button onClick={handleCopy} className="fluent-btn fluent-btn-accent">
            {copied ? <Check size={14} /> : <Copy size={14} />}
            <span>{copied ? "已复制" : "复制配置单"}</span>
          </button>
        </div>
      </div>

      {/* Main Spec Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-3.5">
        {/* CPU */}
        <SpecCard icon={<Cpu size={17} />} title="处理器" badge={`${snapshot.cpu.cores}C / ${snapshot.cpu.threads}T`}>
          <div className="text-[14.5px] font-semibold selectable">{snapshot.cpu.name}</div>
          <div className="grid grid-cols-2 gap-2 mt-2.5 text-[12px]">
            <SpecKV label="厂商" value={snapshot.cpu.manufacturer || "未知"} />
            <SpecKV label="基准 / 频率" value={snapshot.cpu.base_clock} />
          </div>
        </SpecCard>

        {/* Motherboard */}
        <SpecCard icon={<Server size={17} />} title="主板与 BIOS" badge={snapshot.motherboard.bios_version}>
          <div className="text-[14.5px] font-semibold selectable">
            {snapshot.motherboard.manufacturer} {snapshot.motherboard.product}
          </div>
          <div className="grid grid-cols-2 gap-2 mt-2.5 text-[12px]">
            <SpecKV label="BIOS 版本" value={snapshot.motherboard.bios_version} />
            <SpecKV label="BIOS 日期" value={snapshot.motherboard.bios_date || "—"} />
          </div>
        </SpecCard>

        {/* Memory */}
        <SpecCard icon={<MemoryStick size={17} />} title="内存配置" badge={`${snapshot.memory.total_gb} GB`}>
          {snapshot.memory.modules.length === 0 ? (
            <div className="text-[13px]" style={{ color: "var(--text-secondary)" }}>
              总计 {snapshot.memory.total_gb} GB
            </div>
          ) : (
            <div className="flex flex-col gap-1.5">
              {snapshot.memory.modules.map((m, idx) => (
                <div
                  key={idx}
                  className="flex items-center justify-between text-[12.5px] px-2.5 py-1.5 rounded-md selectable"
                  style={{ background: "var(--layer-subtle)" }}
                >
                  <div className="min-w-0">
                    <span className="font-medium">{m.manufacturer || "物理内存"}</span>
                    {m.memory_type && !m.manufacturer?.includes(m.memory_type) && (
                      <span
                        className="ml-1.5 text-[10.5px] px-1.5 py-0.5 rounded"
                        style={{ background: "var(--layer-card)", color: "var(--text-secondary)" }}
                      >
                        {m.memory_type}
                      </span>
                    )}
                    <span className="ml-1.5 text-[11.5px]" style={{ color: "var(--text-tertiary)" }}>
                      {m.slot}
                      {m.part_number ? ` · ${m.part_number}` : ""}
                    </span>
                  </div>
                  <div className="shrink-0 font-medium tabular-nums ml-2">
                    {m.capacity_gb} GB
                    {m.speed_mhz ? (
                      <span className="ml-1.5 text-[11.5px]" style={{ color: "var(--accent)" }}>
                        {m.speed_mhz} MHz
                      </span>
                    ) : null}
                  </div>
                </div>
              ))}
            </div>
          )}
        </SpecCard>

        {/* GPUs */}
        <SpecCard icon={<Monitor size={17} />} title="显卡" badge={`${snapshot.gpus.length} 块`}>
          {snapshot.gpus.length === 0 ? (
            <div className="text-[13px]" style={{ color: "var(--text-secondary)" }}>未检测到独立显卡</div>
          ) : (
            <div className="flex flex-col gap-2">
              {snapshot.gpus.map((g, i) => (
                <div
                  key={i}
                  className="px-2.5 py-2 rounded-md selectable"
                  style={{ background: "var(--layer-subtle)" }}
                >
                  <div className="text-[13.5px] font-semibold">{g.name}</div>
                  <div className="flex items-center gap-3 mt-1 text-[11.5px]" style={{ color: "var(--text-secondary)" }}>
                    <span>显存：{g.vram}</span>
                    <span>驱动：{g.driver_version}</span>
                  </div>
                </div>
              ))}
            </div>
          )}
        </SpecCard>

        {/* Disks */}
        <SpecCard icon={<HardDrive size={17} />} title="存储硬盘" badge={`${snapshot.disks.length} 块`}>
          {snapshot.disks.length === 0 ? (
            <div className="text-[13px]" style={{ color: "var(--text-secondary)" }}>未检测到磁盘</div>
          ) : (
            <div className="flex flex-col gap-1.5">
              {snapshot.disks.map((d, i) => (
                <div
                  key={i}
                  className="flex items-center justify-between text-[12.5px] px-2.5 py-1.5 rounded-md selectable"
                  style={{ background: "var(--layer-subtle)" }}
                >
                  <div className="min-w-0 truncate font-medium">{d.model}</div>
                  <div className="shrink-0 flex items-center gap-2 ml-2 tabular-nums">
                    <span
                      className="text-[10.5px] px-1.5 py-0.5 rounded"
                      style={{ background: "var(--layer-card)", color: "var(--text-secondary)" }}
                    >
                      {d.interface_type || d.media_type}
                    </span>
                    <span className="font-semibold">{d.size_gb} GB</span>
                  </div>
                </div>
              ))}
            </div>
          )}
        </SpecCard>

        {/* Displays & Network */}
        <SpecCard icon={<Network size={17} />} title="显示器与网络">
          <div className="flex flex-col gap-2 text-[12.5px]">
            {snapshot.monitors.map((m, i) => (
              <div
                key={`mon-${i}`}
                className="flex items-center justify-between px-2.5 py-1.5 rounded-md selectable"
                style={{ background: "var(--layer-subtle)" }}
              >
                <span className="truncate font-medium">{m.name}</span>
                <span className="shrink-0 tabular-nums ml-2" style={{ color: "var(--text-secondary)" }}>
                  {m.resolution} · {m.refresh_rate}
                </span>
              </div>
            ))}
            {snapshot.network.slice(0, 3).map((n, i) => (
              <div
                key={`net-${i}`}
                className="flex items-center justify-between px-2.5 py-1.5 rounded-md selectable"
                style={{ background: "var(--layer-subtle)" }}
              >
                <span className="truncate" style={{ color: "var(--text-secondary)" }}>{n.name}</span>
                <span className="shrink-0 tabular-nums ml-2 font-mono text-[11.5px]">{n.ipv4}</span>
              </div>
            ))}
            {snapshot.monitors.length === 0 && snapshot.network.length === 0 && (
              <div style={{ color: "var(--text-tertiary)" }}>暂无连接设备信息</div>
            )}
          </div>
        </SpecCard>
      </div>

      <div className="text-right text-[11.5px] tabular-nums" style={{ color: "var(--text-tertiary)" }}>
        采集时间：{snapshot.collected_at}
      </div>
    </div>
  );
};

const SpecCard: React.FC<{
  icon: React.ReactNode;
  title: string;
  badge?: string;
  children: React.ReactNode;
}> = ({ icon, title, badge, children }) => (
  <section className="fluent-card p-4 flex flex-col">
    <div className="flex items-center justify-between mb-3">
      <div className="flex items-center gap-2 text-[13px] font-semibold" style={{ color: "var(--text-secondary)" }}>
        <span style={{ color: "var(--accent)" }}>{icon}</span>
        <span>{title}</span>
      </div>
      {badge && (
        <span
          className="text-[11px] font-medium tabular-nums px-2 py-0.5 rounded-full"
          style={{ background: "var(--layer-subtle)", color: "var(--text-secondary)" }}
        >
          {badge}
        </span>
      )}
    </div>
    {children}
  </section>
);

const SpecKV: React.FC<{ label: string; value: string }> = ({ label, value }) => (
  <div className="px-2.5 py-1.5 rounded-md" style={{ background: "var(--layer-subtle)" }}>
    <div className="text-[11px]" style={{ color: "var(--text-tertiary)" }}>{label}</div>
    <div className="text-[12.5px] font-medium mt-0.5 truncate selectable">{value}</div>
  </div>
);
