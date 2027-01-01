import React, { useEffect, useRef, useState } from "react";
import {
  ArrowDownToLine,
  ArrowUpCircle,
  ExternalLink,
  FolderInput,
  FolderOpen,
  LayoutGrid,
  List,
  Lock,
  MoreHorizontal,
  Play,
  RefreshCw,
  Shield,
  Star,
  Trash2,
  Unlock,
} from "lucide-react";
import {
  CATEGORY_META,
  DownloadProgress,
  ToolView,
  ViewMode,
} from "../types/kitbox";
import { ToolBadgeIcon } from "../lib/icons";

interface ToolsPageProps {
  title: string;
  subtitle: string;
  tools: ToolView[];
  viewMode: ViewMode;
  onViewModeChange: (m: ViewMode) => void;
  progressMap: Record<string, DownloadProgress>;
  busyIds: Set<string>;
  onLaunch: (toolId: string, asAdmin?: boolean) => void;
  onInstallOrUpdate: (toolId: string) => void;
  onUpdateAll: () => void;
  onCheckOne: (toolId: string) => void;
  onToggleLock: (toolId: string) => void;
  onToggleFavorite: (toolId: string) => void;
  onOpenFolder: (toolId: string) => void;
  onUninstall: (toolId: string) => void;
  onRemoveCustom: (toolId: string) => void;
  onOpenImportModal: (tool: ToolView) => void;
  showGroupedInCompact?: boolean;
}

export const ToolsPage: React.FC<ToolsPageProps> = ({
  title,
  subtitle,
  tools,
  viewMode,
  onViewModeChange,
  progressMap,
  busyIds,
  onLaunch,
  onInstallOrUpdate,
  onUpdateAll,
  onCheckOne,
  onToggleLock,
  onToggleFavorite,
  onOpenFolder,
  onUninstall,
  onRemoveCustom,
  onOpenImportModal,
  showGroupedInCompact = true,
}) => {
  const [openMenuId, setOpenMenuId] = useState<string | null>(null);
  const updatableTools = tools.filter((t) => t.update_available && !t.state.locked);
  const anyBusy = busyIds.size > 0;

  useEffect(() => {
    const close = () => setOpenMenuId(null);
    window.addEventListener("click", close);
    return () => window.removeEventListener("click", close);
  }, []);

  return (
    <div className="page-enter max-w-[1160px] mx-auto flex flex-col gap-4 pb-6">
      {/* Header Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <div className="flex items-center gap-2.5">
            <h1 className="text-[20px] font-semibold tracking-tight m-0">{title}</h1>
            <span
              className="text-[11.5px] px-2 py-0.5 rounded-full tabular-nums font-medium"
              style={{ background: "var(--layer-subtle)", color: "var(--text-secondary)" }}
            >
              {tools.length} 款
            </span>
          </div>
          <p className="text-[12.5px] mt-0.5 mb-0" style={{ color: "var(--text-secondary)" }}>
            {subtitle}
          </p>
        </div>

        <div className="flex items-center gap-2">
          {updatableTools.length > 0 && (
            <button
              onClick={onUpdateAll}
              disabled={anyBusy}
              className="fluent-btn fluent-btn-accent"
            >
              <ArrowUpCircle size={14} />
              <span>一键滚动更新 ({updatableTools.length})</span>
            </button>
          )}

          {/* Segmented View Mode Switcher */}
          <div
            className="flex items-center p-0.5 rounded-lg border"
            style={{
              background: "var(--layer-subtle)",
              borderColor: "var(--stroke-card)",
            }}
          >
            <button
              onClick={() => onViewModeChange("grid")}
              className="flex items-center gap-1.5 px-2.5 py-1 rounded-md text-[12px] font-medium cursor-pointer border-0 transition-all"
              style={{
                background: viewMode === "grid" ? "var(--layer-card-hover)" : "transparent",
                color: viewMode === "grid" ? "var(--text-primary)" : "var(--text-secondary)",
                boxShadow: viewMode === "grid" ? "0 1px 2px rgba(0,0,0,0.06)" : "none",
              }}
              title="卡片网格视图"
            >
              <LayoutGrid size={13} />
              <span>卡片</span>
            </button>
            <button
              onClick={() => onViewModeChange("compact")}
              className="flex items-center gap-1.5 px-2.5 py-1 rounded-md text-[12px] font-medium cursor-pointer border-0 transition-all"
              style={{
                background: viewMode === "compact" ? "var(--layer-card-hover)" : "transparent",
                color: viewMode === "compact" ? "var(--text-primary)" : "var(--text-secondary)",
                boxShadow: viewMode === "compact" ? "0 1px 2px rgba(0,0,0,0.06)" : "none",
              }}
              title="一屏紧凑全览"
            >
              <List size={13} />
              <span>紧凑</span>
            </button>
          </div>
        </div>
      </div>

      {/* Empty State */}
      {tools.length === 0 && (
        <div className="fluent-card p-10 text-center">
          <p className="text-[14px] font-medium m-0">没有匹配的工具</p>
          <p className="text-[12.5px] mt-1 mb-0" style={{ color: "var(--text-secondary)" }}>
            试试更换搜索关键词，或在左侧点击“添加自定义工具”。
          </p>
        </div>
      )}

      {/* Grid View */}
      {tools.length > 0 && viewMode === "grid" && (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3.5">
          {tools.map((tool) => (
            <ToolCard
              key={tool.definition.id}
              tool={tool}
              progress={progressMap[tool.definition.id]}
              busy={busyIds.has(tool.definition.id)}
              menuOpen={openMenuId === tool.definition.id}
              onToggleMenu={(e) => {
                e.stopPropagation();
                setOpenMenuId((cur) => (cur === tool.definition.id ? null : tool.definition.id));
              }}
              onCloseMenu={() => setOpenMenuId(null)}
              onLaunch={onLaunch}
              onInstallOrUpdate={onInstallOrUpdate}
              onCheckOne={onCheckOne}
              onToggleLock={onToggleLock}
              onToggleFavorite={onToggleFavorite}
              onOpenFolder={onOpenFolder}
              onUninstall={onUninstall}
              onRemoveCustom={onRemoveCustom}
              onOpenImportModal={onOpenImportModal}
            />
          ))}
        </div>
      )}

      {/* Compact One-Screen View */}
      {tools.length > 0 && viewMode === "compact" && (
        <div className="flex flex-col gap-3">
          {(showGroupedInCompact
            ? CATEGORY_META.map((c) => ({
                label: c.label,
                items: tools.filter((t) => t.definition.category === c.id),
              })).filter((g) => g.items.length > 0)
            : [{ label: "", items: tools }]
          ).map((group) => (
            <div key={group.label || "flat"} className="fluent-card overflow-visible">
              {group.label && (
                <div
                  className="px-3.5 py-1.5 text-[11.5px] font-semibold border-b flex items-center justify-between"
                  style={{
                    color: "var(--text-secondary)",
                    borderColor: "var(--stroke-card)",
                    background: "var(--layer-subtle)",
                  }}
                >
                  <span>{group.label}</span>
                  <span className="tabular-nums" style={{ color: "var(--text-tertiary)" }}>
                    {group.items.length}
                  </span>
                </div>
              )}
              <div className="divide-y" style={{ borderColor: "var(--stroke-card)" }}>
                {group.items.map((tool) => (
                  <CompactToolRow
                    key={tool.definition.id}
                    tool={tool}
                    progress={progressMap[tool.definition.id]}
                    busy={busyIds.has(tool.definition.id)}
                    menuOpen={openMenuId === tool.definition.id}
                    onToggleMenu={(e) => {
                      e.stopPropagation();
                      setOpenMenuId((cur) =>
                        cur === tool.definition.id ? null : tool.definition.id
                      );
                    }}
                    onCloseMenu={() => setOpenMenuId(null)}
                    onLaunch={onLaunch}
                    onInstallOrUpdate={onInstallOrUpdate}
                    onCheckOne={onCheckOne}
                    onToggleLock={onToggleLock}
                    onToggleFavorite={onToggleFavorite}
                    onOpenFolder={onOpenFolder}
                    onUninstall={onUninstall}
                    onRemoveCustom={onRemoveCustom}
                    onOpenImportModal={onOpenImportModal}
                  />
                ))}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
};

interface ItemProps {
  tool: ToolView;
  progress?: DownloadProgress;
  busy: boolean;
  menuOpen: boolean;
  onToggleMenu: (e: React.MouseEvent) => void;
  onCloseMenu: () => void;
  onLaunch: (toolId: string, asAdmin?: boolean) => void;
  onInstallOrUpdate: (toolId: string) => void;
  onCheckOne: (toolId: string) => void;
  onToggleLock: (toolId: string) => void;
  onToggleFavorite: (toolId: string) => void;
  onOpenFolder: (toolId: string) => void;
  onUninstall: (toolId: string) => void;
  onRemoveCustom: (toolId: string) => void;
  onOpenImportModal: (tool: ToolView) => void;
}

const ToolCard: React.FC<ItemProps> = (props) => {
  const { tool, progress, busy } = props;
  const { definition: def, state } = tool;
  const catLabel = CATEGORY_META.find((c) => c.id === def.category)?.short ?? "";

  return (
    <div className="fluent-card fluent-card-interactive p-4 flex flex-col justify-between gap-3 relative">
      {/* Top Row: Icon + Title + Star/Menu */}
      <div className="flex items-start gap-3">
        <ToolBadgeIcon id={def.id} category={def.category} size={42} />
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-1.5">
            <h3 className="text-[14.5px] font-semibold m-0 truncate">{def.name}</h3>
            <span
              className="text-[10.5px] px-1.5 py-0.5 rounded shrink-0"
              style={{ background: "var(--layer-subtle)", color: "var(--text-tertiary)" }}
            >
              {catLabel}
            </span>
          </div>
          <p
            className="text-[12px] mt-1 mb-0 line-clamp-2 leading-relaxed"
            style={{ color: "var(--text-secondary)" }}
            title={def.subtitle}
          >
            {def.subtitle}
          </p>
        </div>

        <div className="flex items-center gap-0.5 shrink-0">
          <button
            onClick={() => props.onToggleFavorite(def.id)}
            className="p-1.5 rounded-md border-0 bg-transparent cursor-pointer hover:bg-black/6 dark:hover:bg-white/8 transition-colors"
            style={{ color: state.favorite ? "#f59e0b" : "var(--text-tertiary)" }}
            title={state.favorite ? "取消常用" : "加入我的常用"}
          >
            <Star size={14} fill={state.favorite ? "#f59e0b" : "none"} />
          </button>
          <OverflowMenu {...props} />
        </div>
      </div>

      {/* Middle: Version & Rolling Update Status */}
      <div className="flex flex-col gap-1.5">
        <div className="flex items-center justify-between gap-2 text-[11.5px]">
          <VersionBadge tool={tool} />
          <span className="truncate max-w-[140px]" style={{ color: "var(--text-tertiary)" }} title={tool.source_label}>
            {tool.source_label}
          </span>
        </div>

        {/* Live Progress Bar */}
        {busy && progress && (
          <div className="flex flex-col gap-1">
            <div className="flex justify-between text-[11px]" style={{ color: "var(--text-secondary)" }}>
              <span className="truncate">{progress.message}</span>
              {progress.percent != null && (
                <span className="tabular-nums shrink-0 ml-2">{Math.round(progress.percent)}%</span>
              )}
            </div>
            <div
              className="h-1.5 w-full rounded-full overflow-hidden"
              style={{ background: "var(--layer-subtle)" }}
            >
              <div
                className="h-full rounded-full transition-all duration-150"
                style={{
                  width: `${progress.percent ?? 35}%`,
                  background: "var(--accent)",
                }}
              />
            </div>
          </div>
        )}

        {tool.check_error && !busy && (
          <div
            className="text-[11px] truncate px-2 py-1 rounded"
            style={{ background: "var(--danger-soft)", color: "var(--danger)" }}
            title={tool.check_error}
          >
            检查失败：{tool.check_error}
          </div>
        )}
      </div>

      {/* Bottom Action Bar */}
      <div className="flex items-center gap-2 pt-1 border-t" style={{ borderColor: "var(--stroke-card)" }}>
        {state.installed ? (
          <>
            <button
              onClick={() => props.onLaunch(def.id)}
              disabled={busy}
              className="fluent-btn fluent-btn-accent flex-1 !py-1.5"
            >
              <Play size={13} fill="currentColor" />
              <span>启动</span>
            </button>

            {tool.update_available && !state.locked && (
              <button
                onClick={() => props.onInstallOrUpdate(def.id)}
                disabled={busy}
                className="fluent-btn !py-1.5"
                style={{
                  background: "var(--accent-soft)",
                  color: "var(--accent)",
                  borderColor: "transparent",
                }}
                title={`独立滚动更新到 v${tool.remote_version}（自动保留配置）`}
              >
                <ArrowUpCircle size={14} />
                <span>更新</span>
              </button>
            )}
          </>
        ) : (
          <button
            onClick={() => props.onInstallOrUpdate(def.id)}
            disabled={busy || def.update_source.type === "manual"}
            className="fluent-btn flex-1 !py-1.5"
            style={{
              background: "var(--accent-soft)",
              color: "var(--accent)",
              borderColor: "transparent",
            }}
          >
            <ArrowDownToLine size={14} />
            <span>
              {busy
                ? "处理中..."
                : tool.remote_version
                ? `下载安装 v${tool.remote_version}`
                : "下载安装"}
            </span>
          </button>
        )}
      </div>
    </div>
  );
};

const CompactToolRow: React.FC<ItemProps> = (props) => {
  const { tool, progress, busy } = props;
  const { definition: def, state } = tool;

  return (
    <div
      className="px-3.5 py-2 flex items-center gap-3 hover:bg-black/[0.025] dark:hover:bg-white/[0.035] transition-colors relative"
      style={{ borderColor: "var(--stroke-card)" }}
    >
      <ToolBadgeIcon id={def.id} category={def.category} size={28} />

      <div className="w-[150px] shrink-0 min-w-0">
        <div className="text-[13px] font-semibold truncate">{def.name}</div>
      </div>

      <div
        className="flex-1 min-w-0 text-[12px] truncate hidden md:block"
        style={{ color: "var(--text-secondary)" }}
        title={def.subtitle}
      >
        {busy && progress ? progress.message : def.subtitle}
      </div>

      <div className="w-[165px] shrink-0 flex justify-end">
        <VersionBadge tool={tool} />
      </div>

      <div className="flex items-center gap-1.5 shrink-0">
        {state.installed ? (
          <>
            <button
              onClick={() => props.onLaunch(def.id)}
              disabled={busy}
              className="fluent-btn fluent-btn-accent !py-1 !px-2.5 !text-[12px]"
            >
              <Play size={11} fill="currentColor" />
              <span>启动</span>
            </button>
            {tool.update_available && !state.locked && (
              <button
                onClick={() => props.onInstallOrUpdate(def.id)}
                disabled={busy}
                className="fluent-btn !py-1 !px-2 !text-[12px]"
                style={{
                  background: "var(--accent-soft)",
                  color: "var(--accent)",
                  borderColor: "transparent",
                }}
              >
                <ArrowUpCircle size={12} />
                <span>更新</span>
              </button>
            )}
          </>
        ) : (
          <button
            onClick={() => props.onInstallOrUpdate(def.id)}
            disabled={busy}
            className="fluent-btn !py-1 !px-2.5 !text-[12px]"
            style={{
              background: "var(--accent-soft)",
              color: "var(--accent)",
              borderColor: "transparent",
            }}
          >
            <ArrowDownToLine size={12} />
            <span>{busy ? `${Math.round(progress?.percent ?? 0)}%` : "下载"}</span>
          </button>
        )}

        <OverflowMenu {...props} />
      </div>
    </div>
  );
};

const VersionBadge: React.FC<{ tool: ToolView }> = ({ tool }) => {
  const { state, remote_version, update_available } = tool;

  if (!state.installed) {
    return (
      <span
        className="inline-flex items-center gap-1.5 text-[11px] tabular-nums px-2 py-0.5 rounded-full"
        style={{ background: "var(--layer-subtle)", color: "var(--text-tertiary)" }}
      >
        <span className="w-1.5 h-1.5 rounded-full bg-current opacity-50" />
        <span>未安装{remote_version ? ` · 最新 ${remote_version}` : ""}</span>
      </span>
    );
  }

  if (state.locked) {
    return (
      <span
        className="inline-flex items-center gap-1 text-[11px] tabular-nums px-2 py-0.5 rounded-full font-medium"
        style={{ background: "var(--warning-soft)", color: "var(--warning)" }}
        title="已锁定版本，批量滚动更新时将跳过"
      >
        <Lock size={10} />
        <span>{state.installed_version || "已锁定"}</span>
      </span>
    );
  }

  if (update_available && remote_version) {
    return (
      <span
        className="inline-flex items-center gap-1 text-[11px] tabular-nums px-2 py-0.5 rounded-full font-medium"
        style={{ background: "var(--accent-soft)", color: "var(--accent)" }}
      >
        <span>{state.installed_version}</span>
        <span>→</span>
        <span>{remote_version}</span>
      </span>
    );
  }

  return (
    <span
      className="inline-flex items-center gap-1.5 text-[11px] tabular-nums px-2 py-0.5 rounded-full font-medium"
      style={{ background: "var(--success-soft)", color: "var(--success)" }}
    >
      <span className="w-1.5 h-1.5 rounded-full" style={{ background: "var(--success)" }} />
      <span>{state.installed_version || "已就绪"}</span>
    </span>
  );
};

const OverflowMenu: React.FC<ItemProps> = ({
  tool,
  menuOpen,
  onToggleMenu,
  onCloseMenu,
  onLaunch,
  onInstallOrUpdate,
  onCheckOne,
  onToggleLock,
  onOpenFolder,
  onUninstall,
  onRemoveCustom,
  onOpenImportModal,
}) => {
  const { definition: def, state } = tool;
  const menuRef = useRef<HTMLDivElement>(null);

  const act = (fn: () => void) => {
    onCloseMenu();
    fn();
  };

  return (
    <div className="relative" ref={menuRef}>
      <button
        onClick={onToggleMenu}
        className="p-1.5 rounded-md border-0 bg-transparent cursor-pointer hover:bg-black/6 dark:hover:bg-white/8 transition-colors"
        style={{ color: "var(--text-secondary)" }}
        title="更多操作"
      >
        <MoreHorizontal size={15} />
      </button>

      {menuOpen && (
        <div
          onClick={(e) => e.stopPropagation()}
          className="absolute right-0 top-8 z-50 w-48 py-1.5 rounded-lg border flex flex-col"
          style={{
            background: "var(--layer-card-hover)",
            borderColor: "var(--stroke-strong)",
            boxShadow: "var(--shadow-popover)",
            backdropFilter: "blur(24px)",
          }}
        >
          {state.installed && (
            <>
              <MenuItem
                icon={<Shield size={13} />}
                label="以管理员权限运行"
                onClick={() => act(() => onLaunch(def.id, true))}
              />
              <MenuItem
                icon={<Play size={13} />}
                label="以普通权限运行"
                onClick={() => act(() => onLaunch(def.id, false))}
              />
              <MenuDivider />
            </>
          )}

          {def.update_source.type !== "manual" && (
            <>
              <MenuItem
                icon={<RefreshCw size={13} />}
                label="单独检查更新"
                onClick={() => act(() => onCheckOne(def.id))}
              />
              <MenuItem
                icon={<ArrowDownToLine size={13} />}
                label={state.installed ? "强制重新下载覆盖" : "下载安装"}
                onClick={() => act(() => onInstallOrUpdate(def.id))}
              />
            </>
          )}

          <MenuItem
            icon={<FolderInput size={13} />}
            label="从本地文件夹导入..."
            onClick={() => act(() => onOpenImportModal(tool))}
          />

          <MenuItem
            icon={state.locked ? <Unlock size={13} /> : <Lock size={13} />}
            label={state.locked ? "解锁版本（参与更新）" : "锁定版本（跳过更新）"}
            onClick={() => act(() => onToggleLock(def.id))}
          />

          {state.installed && (
            <MenuItem
              icon={<FolderOpen size={13} />}
              label="打开工具目录"
              onClick={() => act(() => onOpenFolder(def.id))}
            />
          )}

          {def.homepage && (
            <MenuItem
              icon={<ExternalLink size={13} />}
              label="访问官方主页"
              onClick={() => act(() => window.open(def.homepage, "_blank"))}
            />
          )}

          {(state.installed || def.is_custom) && (
            <>
              <MenuDivider />
              {def.is_custom ? (
                <MenuItem
                  icon={<Trash2 size={13} />}
                  label="移除自定义工具"
                  danger
                  onClick={() => act(() => onRemoveCustom(def.id))}
                />
              ) : (
                <MenuItem
                  icon={<Trash2 size={13} />}
                  label="卸载本地文件"
                  danger
                  onClick={() => act(() => onUninstall(def.id))}
                />
              )}
            </>
          )}
        </div>
      )}
    </div>
  );
};

const MenuItem: React.FC<{
  icon: React.ReactNode;
  label: string;
  danger?: boolean;
  onClick: () => void;
}> = ({ icon, label, danger, onClick }) => (
  <button
    onClick={onClick}
    className="w-full px-3 py-1.5 text-[12.5px] flex items-center gap-2.5 bg-transparent border-0 text-left cursor-pointer hover:bg-black/6 dark:hover:bg-white/10 transition-colors"
    style={{ color: danger ? "var(--danger)" : "var(--text-primary)" }}
  >
    <span className="opacity-80">{icon}</span>
    <span>{label}</span>
  </button>
);

const MenuDivider: React.FC = () => (
  <div className="my-1 mx-2 border-t" style={{ borderColor: "var(--stroke-card)" }} />
);
