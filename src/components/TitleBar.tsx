import React, { useEffect, useRef } from "react";
import {
  Minus,
  Moon,
  RefreshCw,
  Search,
  Square,
  Sun,
  X,
} from "lucide-react";
import { KitBoxLogo } from "../lib/icons";
import { isTauriRuntime } from "../lib/api";

interface TitleBarProps {
  search: string;
  onSearchChange: (val: string) => void;
  checking: boolean;
  updateCount: number;
  onCheckUpdates: () => void;
  resolvedDark: boolean;
  onToggleTheme: () => void;
}

export const TitleBar: React.FC<TitleBarProps> = ({
  search,
  onSearchChange,
  checking,
  updateCount,
  onCheckUpdates,
  resolvedDark,
  onToggleTheme,
}) => {
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        inputRef.current?.focus();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const winAction = async (action: "min" | "max" | "close") => {
    if (!isTauriRuntime()) return;
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    const win = getCurrentWindow();
    if (action === "min") await win.minimize();
    else if (action === "max") await win.toggleMaximize();
    else await win.close();
  };

  return (
    <header
      data-tauri-drag-region
      className="h-12 shrink-0 flex items-center justify-between px-3 gap-3 border-b"
      style={{
        borderColor: "var(--stroke-card)",
        background: "var(--mica-sidebar)",
        backdropFilter: "blur(20px)",
      }}
    >
      {/* Left Brand */}
      <div
        data-tauri-drag-region
        className="flex items-center gap-2.5 min-w-[180px] pl-1"
      >
        <KitBoxLogo size={20} />
        <span className="text-[13.5px] font-semibold tracking-tight" data-tauri-drag-region>
          KitBox
        </span>
        {!isTauriRuntime() && (
          <span
            className="text-[10.5px] px-1.5 py-0.5 rounded font-medium"
            style={{ background: "var(--accent-soft)", color: "var(--accent)" }}
          >
            预览
          </span>
        )}
      </div>

      {/* Center Search */}
      <div className="flex-1 max-w-[420px] relative">
        <Search
          size={14}
          className="absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none"
          style={{ color: "var(--text-tertiary)" }}
        />
        <input
          ref={inputRef}
          type="text"
          value={search}
          onChange={(e) => onSearchChange(e.target.value)}
          placeholder="搜索工具名称或用途... (Ctrl+K)"
          className="fluent-input !pl-8 !pr-7 !py-1.5 !text-[12.5px]"
        />
        {search && (
          <button
            onClick={() => onSearchChange("")}
            className="absolute right-2 top-1/2 -translate-y-1/2 p-0.5 rounded hover:opacity-80 cursor-pointer bg-transparent border-0"
            style={{ color: "var(--text-tertiary)" }}
            title="清空搜索"
          >
            <X size={13} />
          </button>
        )}
      </div>

      {/* Right Actions + Window Controls */}
      <div className="flex items-center gap-1.5">
        <button
          onClick={onCheckUpdates}
          disabled={checking}
          className="fluent-btn !py-1 !px-2.5 !text-[12px]"
          title="检查全部 14 款工具的上游最新版本"
        >
          <RefreshCw size={13} className={checking ? "animate-spin" : ""} />
          <span>{checking ? "检查中..." : "检查更新"}</span>
          {updateCount > 0 && !checking && (
            <span
              className="ml-0.5 px-1.5 py-0.2 rounded-full text-[10.5px] font-semibold tabular-nums"
              style={{ background: "var(--accent)", color: "var(--accent-text)" }}
            >
              {updateCount}
            </span>
          )}
        </button>

        <button
          onClick={onToggleTheme}
          className="fluent-btn fluent-btn-subtle !p-1.5"
          title={resolvedDark ? "切换到浅色主题" : "切换到深色主题"}
        >
          {resolvedDark ? <Sun size={15} /> : <Moon size={15} />}
        </button>

        {isTauriRuntime() && (
          <div className="flex items-center ml-1 pl-1.5 border-l" style={{ borderColor: "var(--stroke-card)" }}>
            <button
              onClick={() => winAction("min")}
              className="w-8 h-7 flex items-center justify-center rounded hover:bg-black/8 dark:hover:bg-white/10 transition-colors cursor-pointer bg-transparent border-0"
              style={{ color: "var(--text-secondary)" }}
              title="最小化"
            >
              <Minus size={13} />
            </button>
            <button
              onClick={() => winAction("max")}
              className="w-8 h-7 flex items-center justify-center rounded hover:bg-black/8 dark:hover:bg-white/10 transition-colors cursor-pointer bg-transparent border-0"
              style={{ color: "var(--text-secondary)" }}
              title="最大化 / 还原"
            >
              <Square size={11} />
            </button>
            <button
              onClick={() => winAction("close")}
              className="w-8 h-7 flex items-center justify-center rounded hover:bg-[#c42b1c] hover:text-white transition-colors cursor-pointer bg-transparent border-0"
              style={{ color: "var(--text-secondary)" }}
              title="关闭"
            >
              <X size={14} />
            </button>
          </div>
        )}
      </div>
    </header>
  );
};
