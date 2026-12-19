import { useLocation } from "react-router-dom";

import { useAuth } from "../auth/AuthProvider";
import { SectionTabs } from "../../shared/ui/SectionTabs";

export function ReviewTabs() {
  const { pathname } = useLocation();
  const { currentLearningDate } = useAuth();
  const today = currentLearningDate ?? "";
  const tabs = [
    {
      to: "/stats",
      label: "统计概览",
      active: pathname === "/stats" || pathname.startsWith("/stats/"),
    },
    {
      to: today ? `/archives/${today}` : "/stats",
      label: "每日档案",
      active: pathname === "/archives" || pathname.startsWith("/archives/"),
    },
    {
      to: "/mastery",
      label: "掌握度",
      active: pathname === "/mastery" || pathname.startsWith("/mastery/"),
    },
    {
      to: "/questions",
      label: "待答疑",
      active: pathname === "/questions" || pathname.startsWith("/questions/"),
    },
  ];

  return <SectionTabs label="回顾分区" tabs={tabs} />;
}
