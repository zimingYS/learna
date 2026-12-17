import { useEffect, useRef } from "react";
import { BarChart } from "echarts/charts";
import { GridComponent, TooltipComponent } from "echarts/components";
import * as echarts from "echarts/core";
import type { EChartsOption } from "echarts";
import { CanvasRenderer } from "echarts/renderers";

import type { ProjectMinutes } from "./api";

echarts.use([BarChart, GridComponent, TooltipComponent, CanvasRenderer]);

export function ProjectMinutesChart({ items }: { items: ProjectMinutes[] }) {
  const containerRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const container = containerRef.current;
    if (!container || items.length === 0) {
      return;
    }

    const sorted = [...items].sort((left, right) => right.minutes - left.minutes);
    const chart = echarts.init(container);
    const option: EChartsOption = {
      animationDuration: 300,
      grid: { left: 8, right: 24, top: 8, bottom: 28, containLabel: true },
      tooltip: {
        trigger: "axis",
        axisPointer: { type: "shadow" },
      },
      xAxis: {
        type: "value",
        name: "分钟",
        nameGap: 8,
        nameTextStyle: { color: "#64748b" },
        axisLabel: { color: "#64748b" },
        splitLine: { lineStyle: { color: "#e2e8f0" } },
      },
      yAxis: {
        type: "category",
        inverse: true,
        data: sorted.map((item) => item.projectName),
        axisLabel: { color: "#334155", width: 140, overflow: "truncate" },
        axisTick: { show: false },
        axisLine: { lineStyle: { color: "#cbd5e1" } },
      },
      series: [
        {
          name: "学习时长",
          type: "bar",
          barMaxWidth: 22,
          data: sorted.map((item) => item.minutes),
          itemStyle: {
            color: "#059669",
            borderRadius: [0, 6, 6, 0],
          },
          showBackground: true,
          backgroundStyle: {
            color: "#f1f5f9",
            borderRadius: [0, 6, 6, 0],
          },
        },
      ],
    };

    chart.setOption(option);

    const observer = new ResizeObserver(() => chart.resize());
    observer.observe(container);

    return () => {
      observer.disconnect();
      chart.dispose();
    };
  }, [items]);

  return (
    <div
      ref={containerRef}
      className="h-64 w-full"
      role="img"
      aria-label="各项目学习时长条形图"
    />
  );
}
