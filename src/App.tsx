import React, { useCallback, useEffect, useMemo, useState } from "react";
import { TitleBar } from "./components/TitleBar";
import { Sidebar } from "./components/Sidebar";
import { HardwarePage } from "./components/HardwarePage";
import { ToolsPage } from "./components/ToolsPage";
import { SettingsPage } from "./components/SettingsPage";
import { AddCustomToolModal, ImportToolModal } from "./components/ToolActionModal";
import { api } from "./lib/api";
import {
  AppSettings,
  CATEGORY_META,
  CustomToolInput,
  DownloadProgress,
  HardwareSnapshot,
  NavSection,
  ToolView,
  ViewMode,
} from "./types/kitbox";

export const App: React.FC = () => {
  const [nav, setNav] = useState<NavSection>("all");
  const [search, setSearch] = useState("");
  const [tools, setTools] = useState<ToolView[]>([]);
  const [settings, setSettings] = useState<AppSettings>({
    tools_dir: "",
    proxy_url: null,
    github_mirror: null,
    theme: "system",
    view_mode: "grid",
    check_updates_on_startup: true,
  });
  const [hardware, setHardware] = useState<HardwareSnapshot | null>(null);
  const [hwLoading, setHwLoading] = useState(false);
  const [checking, setChecking] = useState(false);
  const [busyIds, setBusyIds] = useState<Set<string>>(new Set());
  const [progressMap, setProgressMap] = useState<Record<string, DownloadProgress>>({});
  const [toast, setToast] = useState<string | null>(null);
  const [addModalOpen, setAddModalOpen] = useState(false);
  const [importToolTarget, setImportToolTarget] = useState<ToolView | null>(null);
  const [systemDark, setSystemDark] = useState(
    () => window.matchMedia?.("(prefers-color-scheme: dark)").matches ?? false
  );

  const notify = useCallback((msg: string) => {
    setToast(msg);
  }, []);

  useEffect(() => {
    if (!toast) return;
    const t = setTimeout(() => setToast(null), 3200);
    return () => clearTimeout(t);
  }, [toast]);

  // Listen to OS dark mode changes
  useEffect(() => {
    const mq = window.matchMedia?.("(prefers-color-scheme: dark)");
    if (!mq) return;
    const onChange = (e: MediaQueryListEvent) => setSystemDark(e.matches);
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, []);

  const resolvedDark =
    settings.theme === "dark" || (settings.theme === "system" && systemDark);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", resolvedDark ? "dark" : "light");
  }, [resolvedDark]);

  const loadHardware = useCallback(async () => {
    setHwLoading(true);
    try {
      const snap = await api.getHardwareSnapshot();
      setHardware(snap);
    } catch (e) {
      notify(`读取硬件信息失败：${String(e)}`);
    } finally {
      setHwLoading(false);
    }
  }, [notify]);

  const handleCheckUpdates = useCallback(
    async (toolId?: string, silent = false) => {
      setChecking(true);
      try {
        const updated = await api.checkUpdates(toolId);
        setTools(updated);
        if (!silent) {
          const count = updated.filter((t) => t.update_available && !t.state.locked).length;
          notify(
            toolId
              ? "已完成单个工具更新检查"
              : count > 0
              ? `发现 ${count} 款工具可独立滚动更新`
              : "所有已安装工具均已是最新版本"
          );
        }
      } catch (e) {
        if (!silent) notify(`检查更新失败：${String(e)}`);
      } finally {
        setChecking(false);
      }
    },
    [notify]
  );

  // Initial load + subscribe to Rust download progress events
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    (async () => {
      try {
        const [loadedTools, loadedSettings] = await Promise.all([
          api.getTools(),
          api.getSettings(),
        ]);
        setTools(loadedTools);
        setSettings(loadedSettings);
        loadHardware();
        if (loadedSettings.check_updates_on_startup) {
          handleCheckUpdates(undefined, true);
        }
      } catch (e) {
        notify(`初始化失败：${String(e)}`);
      }
      unlisten = await api.onProgress((p) => {
        setProgressMap((prev) => ({ ...prev, [p.tool_id]: p }));
      });
    })();
    return () => {
      unlisten?.();
    };
  }, [loadHardware, handleCheckUpdates, notify]);

  const handleInstallOrUpdate = useCallback(
    async (toolId: string) => {
      setBusyIds((prev) => new Set(prev).add(toolId));
      try {
        const updated = await api.installOrUpdateTool(toolId);
        setTools(updated);
        const item = updated.find((t) => t.definition.id === toolId);
        notify(`${item?.definition.name ?? toolId} 已更新至 v${item?.state.installed_version ?? ""}`);
      } catch (e) {
        notify(`更新失败：${String(e)}`);
      } finally {
        setBusyIds((prev) => {
          const next = new Set(prev);
          next.delete(toolId);
          return next;
        });
      }
    },
    [notify]
  );

  const handleUpdateAll = useCallback(async () => {
    const queue = tools.filter((t) => t.update_available && !t.state.locked);
    for (const item of queue) {
      await handleInstallOrUpdate(item.definition.id);
    }
  }, [tools, handleInstallOrUpdate]);

  const handleLaunch = useCallback(
    async (toolId: string, asAdmin?: boolean) => {
      try {
        const msg = await api.launchTool(toolId, asAdmin);
        if (msg) notify(msg);
      } catch (e) {
        notify(`启动失败：${String(e)}`);
      }
    },
    [notify]
  );

  const handleToggleLock = useCallback(
    async (toolId: string) => {
      const updated = await api.toggleLock(toolId);
      setTools(updated);
      const t = updated.find((x) => x.definition.id === toolId);
      notify(t?.state.locked ? `已锁定 ${t.definition.name} 版本` : `已解锁 ${t?.definition.name} 滚动更新`);
    },
    [notify]
  );

  const handleToggleFavorite = useCallback(async (toolId: string) => {
    const updated = await api.toggleFavorite(toolId);
    setTools(updated);
  }, []);

  const handleUninstall = useCallback(
    async (toolId: string) => {
      try {
        const updated = await api.uninstallTool(toolId);
        setTools(updated);
        notify("已清理该工具的本地文件");
      } catch (e) {
        notify(`卸载失败：${String(e)}`);
      }
    },
    [notify]
  );

  const handleAddCustom = useCallback(
    async (input: CustomToolInput) => {
      const updated = await api.addCustomTool(input);
      setTools(updated);
      notify(`已添加自定义工具 ${input.name}`);
    },
    [notify]
  );

  const handleRemoveCustom = useCallback(
    async (toolId: string) => {
      const updated = await api.removeCustomTool(toolId);
      setTools(updated);
      notify("已移除自定义工具");
    },
    [notify]
  );

  const handleImportTool = useCallback(
    async (toolId: string, sourceDir: string, lockVersion: boolean) => {
      try {
        const updated = await api.importToolFolder(toolId, sourceDir, lockVersion);
        setTools(updated);
        notify("本地工具导入成功");
      } catch (e) {
        notify(`导入失败：${String(e)}`);
      }
    },
    [notify]
  );

  const handleImportTuba = useCallback(
    async (tubaRoot: string, lockImported: boolean) => {
      try {
        const imported = await api.importTubaFolder(tubaRoot, lockImported);
        const refreshed = await api.getTools();
        setTools(refreshed);
        notify(
          imported.length > 0
            ? `已从图吧工具箱导入 ${imported.length} 款工具：${imported.slice(0, 4).join("、")}${imported.length > 4 ? " 等" : ""}`
            : "该目录下未匹配到清单中的工具子目录"
        );
      } catch (e) {
        notify(`批量导入失败：${String(e)}`);
      }
    },
    [notify]
  );

  const handleSaveSettings = useCallback(async (next: AppSettings) => {
    const saved = await api.saveSettings(next);
    setSettings(saved);
  }, []);

  const handleViewModeChange = useCallback(
    (mode: ViewMode) => {
      const next = { ...settings, view_mode: mode };
      setSettings(next);
      void api.saveSettings(next);
    },
    [settings]
  );

  const handleToggleTheme = useCallback(() => {
    const nextTheme = resolvedDark ? "light" : "dark";
    const next: AppSettings = { ...settings, theme: nextTheme };
    setSettings(next);
    void api.saveSettings(next);
  }, [resolvedDark, settings]);

  // Searching switches seamlessly to tools view
  const handleSearchChange = (val: string) => {
    setSearch(val);
    if (val.trim() && (nav === "hardware" || nav === "settings")) {
      setNav("all");
    }
  };

  const updateCount = useMemo(
    () => tools.filter((t) => t.update_available && !t.state.locked).length,
    [tools]
  );

  const filteredTools = useMemo(() => {
    const q = search.trim().toLowerCase();
    return tools.filter((t) => {
      if (nav === "favorites" && !t.state.favorite) return false;
      if (
        nav !== "all" &&
        nav !== "favorites" &&
        nav !== "hardware" &&
        nav !== "settings" &&
        t.definition.category !== nav
      ) {
        return false;
      }
      if (!q) return true;
      return (
        t.definition.name.toLowerCase().includes(q) ||
        t.definition.id.toLowerCase().includes(q) ||
        t.definition.subtitle.toLowerCase().includes(q)
      );
    });
  }, [tools, nav, search]);

  const pageMeta = useMemo(() => {
    if (search.trim()) {
      return {
        title: `搜索 “${search.trim()}”`,
        subtitle: "在全部工具中实时筛选结果",
        grouped: false,
      };
    }
    if (nav === "all") {
      return {
        title: "全部工具",
        subtitle: "精选 14 款常用硬件与系统工具 · 支持按需下载与独立滚动更新",
        grouped: true,
      };
    }
    if (nav === "favorites") {
      return {
        title: "我的常用",
        subtitle: "你星标置顶的高频工具",
        grouped: false,
      };
    }
    const cat = CATEGORY_META.find((c) => c.id === nav);
    return {
      title: cat?.label ?? "工具",
      subtitle: "点击启动或独立检查更新，升级自动保留个人配置",
      grouped: false,
    };
  }, [nav, search]);

  return (
    <div className="app-shell">
      <TitleBar
        search={search}
        onSearchChange={handleSearchChange}
        checking={checking}
        updateCount={updateCount}
        onCheckUpdates={() => handleCheckUpdates(undefined, false)}
        resolvedDark={resolvedDark}
        onToggleTheme={handleToggleTheme}
      />

      <div className="flex flex-1 min-h-0 overflow-hidden">
        <Sidebar
          active={nav}
          onSelect={(n) => {
            setNav(n);
            if (n === "hardware" || n === "settings") setSearch("");
          }}
          tools={tools}
          onOpenAddCustom={() => setAddModalOpen(true)}
        />

        <main
          className="flex-1 overflow-y-auto px-6 py-5"
          style={{ background: "var(--mica-content)" }}
        >
          {nav === "hardware" && !search.trim() ? (
            <HardwarePage
              snapshot={hardware}
              loading={hwLoading}
              onRefresh={loadHardware}
              onNotify={notify}
            />
          ) : nav === "settings" && !search.trim() ? (
            <SettingsPage
              settings={settings}
              onSave={handleSaveSettings}
              onImportTuba={handleImportTuba}
              onNotify={notify}
            />
          ) : (
            <ToolsPage
              title={pageMeta.title}
              subtitle={pageMeta.subtitle}
              tools={filteredTools}
              viewMode={settings.view_mode}
              onViewModeChange={handleViewModeChange}
              progressMap={progressMap}
              busyIds={busyIds}
              onLaunch={handleLaunch}
              onInstallOrUpdate={handleInstallOrUpdate}
              onUpdateAll={handleUpdateAll}
              onCheckOne={(id) => handleCheckUpdates(id, false)}
              onToggleLock={handleToggleLock}
              onToggleFavorite={handleToggleFavorite}
              onOpenFolder={(id) => api.openToolFolder(id)}
              onUninstall={handleUninstall}
              onRemoveCustom={handleRemoveCustom}
              onOpenImportModal={(t) => setImportToolTarget(t)}
              showGroupedInCompact={pageMeta.grouped}
            />
          )}
        </main>
      </div>

      {/* Modals */}
      <AddCustomToolModal
        open={addModalOpen}
        onClose={() => setAddModalOpen(false)}
        onSubmit={handleAddCustom}
      />
      <ImportToolModal
        tool={importToolTarget}
        onClose={() => setImportToolTarget(null)}
        onImport={handleImportTool}
      />

      {/* Fluent Toast Notification */}
      {toast && (
        <div
          className="fixed bottom-5 right-5 z-50 px-4 py-2.5 rounded-lg text-[13px] font-medium page-enter border"
          style={{
            background: "var(--layer-card-hover)",
            borderColor: "var(--stroke-strong)",
            boxShadow: "var(--shadow-popover)",
            color: "var(--text-primary)",
          }}
        >
          {toast}
        </div>
      )}
    </div>
  );
};
