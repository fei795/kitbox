import React from "react";
import {
  Cpu,
  HardDrive,
  Layers,
  LayoutGrid,
  MemoryStick,
  Monitor,
  MonitorCheck,
  Plus,
  Settings,
  Star,
  Wrench,
} from "lucide-react";
import { CATEGORY_META, NavSection, ToolCategory, ToolView } from "../types/kitbox";

interface SidebarProps {
  active: NavSection;
  onSelect: (nav: NavSection) => void;
  tools: ToolView[];
  onOpenAddCustom: () => void;
}

const CAT_ICON: Record<ToolCategory, React.ReactNode> = {
  cpu: <Cpu size={16} />,
  memory: <MemoryStick size={16} />,
  gpu: <Monitor size={16} />,
  disk: <HardDrive size={16} />,
  system: <Layers size={16} />,
  other: <Wrench size={16} />,
};

export const Sidebar: React.FC<SidebarProps> = ({
  active,
  onSelect,
  tools,
  onOpenAddCustom,
}) => {
  const installedCount = tools.filter((t) => t.state.installed).length;
  const favCount = tools.filter((t) => t.state.favorite).length;

  const countCategory = (cat: ToolCategory) => {
    const items = tools.filter((t) => t.definition.category === cat);
    const updates = items.filter((t) => t.update_available).length;
    return { total: items.length, updates };
  };

  return (
    <aside
      className="w-[218px] shrink-0 flex flex-col justify-between p-2.5 border-r overflow-y-auto"
      style={{
        background: "var(--mica-sidebar)",
        borderColor: "var(--stroke-card)",
        backdropFilter: "blur(20px)",
      }}
    >
      <div className="flex flex-col gap-1">
        {/* Core Navigation */}
        <button
          className={`nav-item ${active === "hardware" ? "active" : ""}`}
          onClick={() => onSelect("hardware")}
        >
          <MonitorCheck size={16} />
          <span className="flex-1">硬件配置清单</span>
        </button>

        <button
          className={`nav-item ${active === "all" ? "active" : ""}`}
          onClick={() => onSelect("all")}
        >
          <LayoutGrid size={16} />
          <span className="flex-1">全部工具</span>
          <span
            className="text-[11px] tabular-nums px-1.5 py-0.5 rounded-full"
            style={{ background: "var(--layer-subtle)", color: "var(--text-tertiary)" }}
          >
            {installedCount}/{tools.length}
          </span>
        </button>

        {favCount > 0 && (
          <button
            className={`nav-item ${active === "favorites" ? "active" : ""}`}
            onClick={() => onSelect("favorites")}
          >
            <Star size={16} />
            <span className="flex-1">我的常用</span>
            <span
              className="text-[11px] tabular-nums px-1.5 py-0.5 rounded-full"
              style={{ background: "var(--layer-subtle)", color: "var(--text-tertiary)" }}
            >
              {favCount}
            </span>
          </button>
        )}

        <div
          className="my-2 mx-2 border-t"
          style={{ borderColor: "var(--stroke-card)" }}
        />

        <div
          className="px-3 pb-1 text-[11px] font-semibold tracking-wider uppercase"
          style={{ color: "var(--text-tertiary)" }}
        >
          工具分类
        </div>

        {CATEGORY_META.map((cat) => {
          const { total, updates } = countCategory(cat.id);
          return (
            <button
              key={cat.id}
              className={`nav-item ${active === cat.id ? "active" : ""}`}
              onClick={() => onSelect(cat.id)}
            >
              {CAT_ICON[cat.id]}
              <span className="flex-1">{cat.label}</span>
              {updates > 0 ? (
                <span
                  className="text-[10.5px] font-semibold tabular-nums px-1.5 py-0.5 rounded-full"
                  style={{ background: "var(--accent-soft)", color: "var(--accent)" }}
                >
                  ↑{updates}
                </span>
              ) : (
                <span className="text-[11px] tabular-nums" style={{ color: "var(--text-tertiary)" }}>
                  {total}
                </span>
              )}
            </button>
          );
        })}
      </div>

      {/* Bottom Controls */}
      <div className="flex flex-col gap-1 pt-2 border-t" style={{ borderColor: "var(--stroke-card)" }}>
        <button className="nav-item" onClick={onOpenAddCustom}>
          <Plus size={16} />
          <span className="flex-1">添加自定义工具</span>
        </button>
        <button
          className={`nav-item ${active === "settings" ? "active" : ""}`}
          onClick={() => onSelect("settings")}
        >
          <Settings size={16} />
          <span className="flex-1">设置与更新源</span>
        </button>
      </div>
    </aside>
  );
};
