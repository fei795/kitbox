import React, { useState } from "react";
import { FolderOpen, X } from "lucide-react";
import { CATEGORY_META, CustomToolInput, ToolCategory, ToolView } from "../types/kitbox";
import { api } from "../lib/api";

interface AddCustomModalProps {
  open: boolean;
  onClose: () => void;
  onSubmit: (input: CustomToolInput) => Promise<void>;
}

export const AddCustomToolModal: React.FC<AddCustomModalProps> = ({
  open,
  onClose,
  onSubmit,
}) => {
  const [name, setName] = useState("");
  const [subtitle, setSubtitle] = useState("");
  const [category, setCategory] = useState<ToolCategory>("other");
  const [executablePath, setExecutablePath] = useState("");
  const [defaultAdmin, setDefaultAdmin] = useState(false);
  const [saving, setSaving] = useState(false);

  if (!open) return null;

  const pickExe = async () => {
    const p = await api.pickExecutable("选择工具可执行文件 (.exe)");
    if (p) {
      setExecutablePath(p);
      if (!name) {
        const base = p.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, "") || "";
        setName(base);
      }
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !executablePath.trim()) return;
    setSaving(true);
    try {
      await onSubmit({
        name: name.trim(),
        subtitle: subtitle.trim() || "本地自定义便携工具",
        category,
        executable_path: executablePath.trim(),
        default_admin: defaultAdmin,
      });
      setName("");
      setSubtitle("");
      setExecutablePath("");
      onClose();
    } finally {
      setSaving(false);
    }
  };

  return (
    <ModalShell title="添加自定义工具" onClose={onClose}>
      <form onSubmit={handleSubmit} className="flex flex-col gap-3.5">
        <div>
          <label className="block text-[12px] font-medium mb-1" style={{ color: "var(--text-secondary)" }}>
            主程序路径 (.exe / .bat)
          </label>
          <div className="flex gap-2">
            <input
              className="fluent-input flex-1"
              value={executablePath}
              onChange={(e) => setExecutablePath(e.target.value)}
              placeholder="例如 D:\Tools\MyApp\app.exe"
              required
            />
            <button type="button" onClick={pickExe} className="fluent-btn shrink-0">
              <FolderOpen size={14} />
              <span>浏览</span>
            </button>
          </div>
        </div>

        <div className="grid grid-cols-2 gap-3">
          <div>
            <label className="block text-[12px] font-medium mb-1" style={{ color: "var(--text-secondary)" }}>
              工具名称
            </label>
            <input
              className="fluent-input"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="如 SpaceSniffer"
              required
            />
          </div>
          <div>
            <label className="block text-[12px] font-medium mb-1" style={{ color: "var(--text-secondary)" }}>
              所属分类
            </label>
            <select
              className="fluent-input"
              value={category}
              onChange={(e) => setCategory(e.target.value as ToolCategory)}
            >
              {CATEGORY_META.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.label}
                </option>
              ))}
            </select>
          </div>
        </div>

        <div>
          <label className="block text-[12px] font-medium mb-1" style={{ color: "var(--text-secondary)" }}>
            简介说明
          </label>
          <input
            className="fluent-input"
            value={subtitle}
            onChange={(e) => setSubtitle(e.target.value)}
            placeholder="一句话描述工具用途"
          />
        </div>

        <label className="flex items-center gap-2 text-[12.5px] cursor-pointer">
          <input
            type="checkbox"
            checked={defaultAdmin}
            onChange={(e) => setDefaultAdmin(e.target.checked)}
          />
          <span>默认以管理员权限启动 (UAC)</span>
        </label>

        <div className="flex justify-end gap-2 pt-2">
          <button type="button" onClick={onClose} className="fluent-btn">
            取消
          </button>
          <button type="submit" disabled={saving} className="fluent-btn fluent-btn-accent">
            {saving ? "添加中..." : "添加到工具箱"}
          </button>
        </div>
      </form>
    </ModalShell>
  );
};

interface ImportToolModalProps {
  tool: ToolView | null;
  onClose: () => void;
  onImport: (toolId: string, sourceDir: string, lockVersion: boolean) => Promise<void>;
}

export const ImportToolModal: React.FC<ImportToolModalProps> = ({
  tool,
  onClose,
  onImport,
}) => {
  const [sourceDir, setSourceDir] = useState("");
  const [lockVersion, setLockVersion] = useState(true);
  const [busy, setBusy] = useState(false);

  if (!tool) return null;

  const pickDir = async () => {
    const dir = await api.pickFolder(`选择本地 ${tool.definition.name} 文件夹`);
    if (dir) setSourceDir(dir);
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!sourceDir.trim()) return;
    setBusy(true);
    try {
      await onImport(tool.definition.id, sourceDir.trim(), lockVersion);
      setSourceDir("");
      onClose();
    } finally {
      setBusy(false);
    }
  };

  return (
    <ModalShell title={`导入本地 ${tool.definition.name}`} onClose={onClose}>
      <form onSubmit={handleSubmit} className="flex flex-col gap-3.5">
        <p className="text-[12.5px] m-0 leading-relaxed" style={{ color: "var(--text-secondary)" }}>
          适合导入你本地已配置好的版本（如已激活/汉化的 AIDA64、DiskGenius 或带自定义配置的 TM5）。导入后可锁定版本避免被滚动更新覆盖。
        </p>

        <div>
          <label className="block text-[12px] font-medium mb-1" style={{ color: "var(--text-secondary)" }}>
            本地工具文件夹路径
          </label>
          <div className="flex gap-2">
            <input
              className="fluent-input flex-1"
              value={sourceDir}
              onChange={(e) => setSourceDir(e.target.value)}
              placeholder="选择包含主程序 .exe 的目录"
              required
            />
            <button type="button" onClick={pickDir} className="fluent-btn shrink-0">
              <FolderOpen size={14} />
              <span>选择</span>
            </button>
          </div>
        </div>

        <label className="flex items-center gap-2 text-[12.5px] cursor-pointer">
          <input
            type="checkbox"
            checked={lockVersion}
            onChange={(e) => setLockVersion(e.target.checked)}
          />
          <span>导入后锁定版本（批量更新时自动跳过此工具）</span>
        </label>

        <div className="flex justify-end gap-2 pt-2">
          <button type="button" onClick={onClose} className="fluent-btn">
            取消
          </button>
          <button type="submit" disabled={busy} className="fluent-btn fluent-btn-accent">
            {busy ? "导入中..." : "确认导入"}
          </button>
        </div>
      </form>
    </ModalShell>
  );
};

const ModalShell: React.FC<{
  title: string;
  onClose: () => void;
  children: React.ReactNode;
}> = ({ title, onClose, children }) => (
  <div
    className="fixed inset-0 z-50 flex items-center justify-center p-4"
    style={{ background: "rgba(0, 0, 0, 0.36)", backdropFilter: "blur(4px)" }}
    onClick={onClose}
  >
    <div
      className="fluent-card w-full max-w-[460px] p-5 page-enter"
      style={{
        background: "var(--layer-card-hover)",
        boxShadow: "var(--shadow-popover)",
      }}
      onClick={(e) => e.stopPropagation()}
    >
      <div className="flex items-center justify-between mb-4">
        <h2 className="text-[16px] font-semibold m-0">{title}</h2>
        <button
          onClick={onClose}
          className="p-1 rounded-md border-0 bg-transparent cursor-pointer hover:bg-black/8 dark:hover:bg-white/10"
          style={{ color: "var(--text-secondary)" }}
        >
          <X size={16} />
        </button>
      </div>
      {children}
    </div>
  </div>
);
