import React from "react";
import { ToolCategory } from "../types/kitbox";

interface ToolIconProps {
  id: string;
  category: ToolCategory;
  size?: number;
}

const PALETTE: Record<string, { bg: [string, string]; label: string; glyph?: string }> = {
  "cpu-z": { bg: ["#4F46E5", "#2563EB"], label: "CZ" },
  coretemp: { bg: ["#EA580C", "#F59E0B"], label: "°C" },
  smudebugtool: { bg: ["#B91C1C", "#EF4444"], label: "SMU" },
  "y-cruncher": { bg: ["#9333EA", "#EC4899"], label: "YC" },
  "cinebench-r23": { bg: ["#1E40AF", "#0EA5E9"], label: "R23" },
  tm5: { bg: ["#7C3AED", "#A855F7"], label: "TM5" },
  zentimings: { bg: ["#DC2626", "#F97316"], label: "ZEN" },
  "gpu-z": { bg: ["#059669", "#10B981"], label: "GZ" },
  ddu: { bg: ["#0284C7", "#38BDF8"], label: "DDU" },
  crystaldiskinfo: { bg: ["#0EA5E9", "#6366F1"], label: "CDI" },
  crystaldiskmark: { bg: ["#2563EB", "#06B6D4"], label: "CDM" },
  diskgenius: { bg: ["#0D9488", "#14B8A6"], label: "DG" },
  hwinfo: { bg: ["#1D4ED8", "#3B82F6"], label: "HW" },
  rtss: { bg: ["#0F766E", "#06B6D4"], label: "RTSS" },
  geekuninstaller: { bg: ["#16A34A", "#22C55E"], label: "GK" },
  rufus: { bg: ["#334155", "#475569"], label: "RF" },
  ventoy: { bg: ["#4338CA", "#6366F1"], label: "VT" },
};

const CAT_FALLBACK: Record<ToolCategory, [string, string]> = {
  cpu: ["#2563EB", "#4F46E5"],
  memory: ["#7C3AED", "#9333EA"],
  gpu: ["#059669", "#0D9488"],
  disk: ["#0284C7", "#0EA5E9"],
  system: ["#E11D48", "#DB2777"],
  other: ["#475569", "#64748B"],
};

export const ToolBadgeIcon: React.FC<ToolIconProps> = ({ id, category, size = 40 }) => {
  const meta = PALETTE[id];
  const [c1, c2] = meta ? meta.bg : CAT_FALLBACK[category];
  const label = meta ? meta.label : id.slice(0, 2).toUpperCase();
  const gradId = `kitbox-grad-${id.replace(/[^a-zA-Z0-9_-]/g, "")}-${size}`;
  const fontSize = label.length >= 4 ? 9.8 : label.length === 3 ? 11.5 : 13.5;

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 40 40"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      style={{ flexShrink: 0 }}
    >
      <defs>
        <linearGradient id={gradId} x1="4" y1="2" x2="36" y2="38" gradientUnits="userSpaceOnUse">
          <stop stopColor={c1} />
          <stop offset="1" stopColor={c2} />
        </linearGradient>
      </defs>
      <rect x="2" y="2" width="36" height="36" rx="10" fill={`url(#${gradId})`} />
      <rect
        x="2.5"
        y="2.5"
        width="35"
        height="35"
        rx="9.5"
        stroke="white"
        strokeOpacity="0.24"
      />
      <path
        d="M5 13C5 7.47715 9.47715 3 15 3H25C30.5228 3 35 7.47715 35 13V15C28 18.5 12 18.5 5 15V13Z"
        fill="white"
        fillOpacity="0.14"
      />
      <text
        x="20"
        y="24.5"
        textAnchor="middle"
        fill="white"
        fontSize={fontSize}
        fontWeight="700"
        fontFamily="Segoe UI Variable, Segoe UI, sans-serif"
        letterSpacing="-0.3"
      >
        {label}
      </text>
    </svg>
  );
};

export const KitBoxLogo: React.FC<{ size?: number }> = ({ size = 20 }) => (
  <svg width={size} height={size} viewBox="0 0 28 28" fill="none">
    <defs>
      <linearGradient id="kb-brand" x1="2" y1="2" x2="26" y2="26" gradientUnits="userSpaceOnUse">
        <stop stopColor="#0EA5E9" />
        <stop offset="1" stopColor="#4F46E5" />
      </linearGradient>
    </defs>
    <rect x="1" y="1" width="26" height="26" rx="7" fill="url(#kb-brand)" />
    <rect x="6.5" y="6.5" width="6.2" height="6.2" rx="1.6" fill="white" fillOpacity="0.96" />
    <rect x="15.3" y="6.5" width="6.2" height="6.2" rx="1.6" fill="white" fillOpacity="0.65" />
    <rect x="6.5" y="15.3" width="6.2" height="6.2" rx="1.6" fill="white" fillOpacity="0.96" />
    <rect x="15.3" y="15.3" width="6.2" height="6.2" rx="1.6" fill="white" fillOpacity="0.96" />
  </svg>
);
