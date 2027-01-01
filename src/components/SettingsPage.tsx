import React, { useState } from "react";
import {
  Check,
  FolderInput,
  FolderOpen,
  Globe,
  HardDrive,
  Info,
  Palette,
  RefreshCw,
} from "lucide-react";
import { AppSettings, ThemeMode } from "../types/kitbox";
import { api } from "../lib/api";

interface SettingsPageProps {
  settings: AppSettings;
  onSave: (s: AppSettings) => Promise<void>;
  onImportTuba: (dir: string, lockImported: boolean) => Promise<void>;
  onNotify: (msg: string) => void;
}

export const SettingsPage: React.FC<SettingsPageProps> = ({
  settings,
  onSave,
  onImportTuba,
  onNotify,
}) => {
  const [draft, setDraft] = useState<AppSettings>(settings);
  const [tubaPath, setTubaPath] = useState("");
  const [lockImported, setLockImported] = useState(false);
  const [saving, setSaving] = useState(false);
  const [importing, setImporting] = useState(false);

  const handleSave = async () => {
    setSaving(true);
    try {
      await onSave({
        ...draft,
        proxy_url: draft.proxy_url?.trim() || null,
        github_mirror: draft.github_mirror?.trim() || null,
      });
      onNotify("设置已保存");
    } finally {
      setSaving(false);
    }
  };

  const pickToolsDir = async () => {
    const dir = await api.pickFolder("选择工具存放根目录");
    if (dir) setDraft((d) => ({ ...d, tools_dir: dir }));
  };

  const pickTubaDir = async () => {
    const dir = await api.pickFolder("选择已解压的图吧工具箱根目录");
    if (dir) setTubaPath(dir);
  };

  const runTubaImport = async () => {
    if (!tubaPath.trim()) return;
    setImporting(true);
    try {
      await onImportTuba(tubaPath.trim(), lockImported);
    } finally {
      setImporting(false);
    }
  };

  return (
    <div className="page-enter max-w-[820px] mx-auto flex flex-col gap-4 pb-8">
      <div>
        <h1 className="text-[20px] font-semibold tracking-tight m-0">设置与更新源</h1>
        <p className="text-[12.5px] mt-0.5 mb-0" style={{ color: "var(--text-secondary)" }}>
          启动器与工具目录完全解耦，所有工具均独立滚动更新并保留个人配置。
        </p>
      </div>

      {/* Tools Storage */}
      <SettingCard icon={<HardDrive size={17} />} title="工具存放目录" desc="所有独立下载或导入的便携工具均存放在此目录内（Windows 默认便携存放于程序同级 KitBoxData）">
        <div className="flex gap-2">
          <input
            className="fluent-input flex-1 font-mono text-[12.5px]"
            value={draft.tools_dir}
            onChange={(e) => setDraft({ ...draft, tools_dir: e.target.value })}
          />
          <button onClick={pickToolsDir} className="fluent-btn shrink-0">
            修改目录
          </button>
          <button onClick={() => api.openToolsRoot()} className="fluent-btn shrink-0" title="在资源管理器中打开">
            <FolderOpen size={14} />
          </button>
        </div>
      </SettingCard>

      {/* Network & GitHub Mirror */}
      <SettingCard icon={<Globe size={17} />} title="网络代理与 GitHub 加速" desc="更新检查直连 Scoop Extras 清单与 GitHub Release，不触发匿名 API 限流。如网络受限可配置代理或镜像前缀。">
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          <div>
            <label className="block text-[11.5px] font-medium mb-1" style={{ color: "var(--text-secondary)" }}>
              HTTP / SOCKS5 代理（留空则直连 / 跟随系统）
            </label>
            <input
              className="fluent-input font-mono text-[12.5px]"
              value={draft.proxy_url ?? ""}
              onChange={(e) => setDraft({ ...draft, proxy_url: e.target.value })}
              placeholder="例如 http://127.0.0.1:7897"
            />
          </div>
          <div>
            <label className="block text-[11.5px] font-medium mb-1" style={{ color: "var(--text-secondary)" }}>
              GitHub 镜像前缀（可选）
            </label>
            <input
              className="fluent-input font-mono text-[12.5px]"
              value={draft.github_mirror ?? ""}
              onChange={(e) => setDraft({ ...draft, github_mirror: e.target.value })}
              placeholder="例如 https://ghfast.top/"
            />
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-2 mt-2">
          <span className="text-[11.5px]" style={{ color: "var(--text-tertiary)" }}>快速填入镜像：</span>
          {["https://ghfast.top/", "https://gh-proxy.com/"].map((m) => (
            <button
              key={m}
              type="button"
              onClick={() => setDraft({ ...draft, github_mirror: m })}
              className="fluent-btn !py-0.5 !px-2 !text-[11.5px]"
            >
              {m}
            </button>
          ))}
          {draft.github_mirror && (
            <button
              type="button"
              onClick={() => setDraft({ ...draft, github_mirror: "" })}
              className="fluent-btn fluent-btn-subtle !py-0.5 !px-2 !text-[11.5px]"
            >
              清除镜像
            </button>
          )}
        </div>
      </SettingCard>

      {/* Appearance & Startup */}
      <SettingCard icon={<Palette size={17} />} title="外观与启动行为" desc="跟随 Windows 11 主题风格，可选在打开时自动后台检查全部工具的新版本。">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-1.5">
            {(
              [
                { id: "system", label: "跟随系统" },
                { id: "light", label: "浅色" },
                { id: "dark", label: "深色" },
              ] as { id: ThemeMode; label: string }[]
            ).map((opt) => (
              <button
                key={opt.id}
                type="button"
                onClick={() => setDraft({ ...draft, theme: opt.id })}
                className={`fluent-btn !py-1 !px-3 !text-[12.5px] ${
                  draft.theme === opt.id ? "fluent-btn-accent" : ""
                }`}
              >
                {opt.label}
              </button>
            ))}
          </div>

          <label className="flex items-center gap-2 text-[12.5px] cursor-pointer">
            <input
              type="checkbox"
              checked={draft.check_updates_on_startup}
              onChange={(e) =>
                setDraft({ ...draft, check_updates_on_startup: e.target.checked })
              }
            />
            <span>启动时自动检查上游更新</span>
          </label>
        </div>
      </SettingCard>

      <div className="flex justify-end">
        <button onClick={handleSave} disabled={saving} className="fluent-btn fluent-btn-accent !px-5">
          {saving ? <RefreshCw size={14} className="animate-spin" /> : <Check size={14} />}
          <span>{saving ? "保存中..." : "保存以上设置"}</span>
        </button>
      </div>

      {/* Batch Seed from Existing Tuba Toolbox */}
      <SettingCard
        icon={<FolderInput size={17} />}
        title="从原版图吧工具箱一键导入本地工具"
        desc="如果你电脑上已经解压了旧版图吧工具箱，可以直接挑选其根目录，一键把清单中的 14 款工具迁入 KitBox（后续依然可对任意工具单独滚动更新）。"
      >
        <div className="flex gap-2">
          <input
            className="fluent-input flex-1 font-mono text-[12.5px]"
            value={tubaPath}
            onChange={(e) => setTubaPath(e.target.value)}
            placeholder="例如 D:\图吧工具箱202701"
          />
          <button onClick={pickTubaDir} className="fluent-btn shrink-0">
            选择目录
          </button>
          <button
            onClick={runTubaImport}
            disabled={importing || !tubaPath.trim()}
            className="fluent-btn fluent-btn-accent shrink-0"
          >
            {importing ? "导入中..." : "开始导入"}
          </button>
        </div>
        <label className="flex items-center gap-2 text-[12px] mt-2 cursor-pointer" style={{ color: "var(--text-secondary)" }}>
          <input
            type="checkbox"
            checked={lockImported}
            onChange={(e) => setLockImported(e.target.checked)}
          />
          <span>导入的工具默认锁定版本（跳过一键更新，需要时再手动解锁升级）</span>
        </label>
      </SettingCard>

      {/* About */}
      <div className="fluent-card p-4 flex items-center justify-between text-[12.5px]" style={{ color: "var(--text-secondary)" }}>
        <div className="flex items-center gap-2.5">
          <Info size={16} style={{ color: "var(--accent)" }} />
          <span>
            <strong style={{ color: "var(--text-primary)" }}>KitBox v0.1.0</strong> · 基于 Tauri 2 + Rust 构建 · 极简专属滚动更新工具箱
          </span>
        </div>
        <span className="tabular-nums text-[11.5px]" style={{ color: "var(--text-tertiary)" }}>
          14 款精选工具
        </span>
      </div>
    </div>
  );
};

const SettingCard: React.FC<{
  icon: React.ReactNode;
  title: string;
  desc: string;
  children: React.ReactNode;
}> = ({ icon, title, desc, children }) => (
  <section className="fluent-card p-4 flex flex-col gap-3">
    <div className="flex items-start gap-3">
      <div
        className="w-8 h-8 rounded-lg flex items-center justify-center shrink-0 mt-0.5"
        style={{ background: "var(--accent-soft)", color: "var(--accent)" }}
      >
        {icon}
      </div>
      <div>
        <h2 className="text-[14px] font-semibold m-0">{title}</h2>
        <p className="text-[12px] mt-0.5 mb-0 leading-relaxed" style={{ color: "var(--text-secondary)" }}>
          {desc}
        </p>
      </div>
    </div>
    <div className="pl-11">{children}</div>
  </section>
);
