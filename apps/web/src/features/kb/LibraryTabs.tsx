import { useLocation } from "react-router-dom";

import { SectionTabs } from "../../shared/ui/SectionTabs";

export function LibraryTabs() {
  const { pathname } = useLocation();
  const tabs = [
    {
      to: "/knowledge",
      label: "笔记",
      active: pathname === "/knowledge" || pathname.startsWith("/knowledge/"),
    },
    {
      to: "/attachments",
      label: "附件",
      active: pathname === "/attachments" || pathname.startsWith("/attachments/"),
    },
    {
      to: "/sharing",
      label: "共享",
      active: pathname === "/sharing" || pathname.startsWith("/sharing/"),
    },
  ];

  return <SectionTabs label="资料库分区" tabs={tabs} />;
}
