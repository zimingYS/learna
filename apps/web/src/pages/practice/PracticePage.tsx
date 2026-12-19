import { useState } from "react";

import { QuestionBank } from "../../features/practice/QuestionBank";
import { ReviewSession } from "../../features/practice/ReviewSession";
import { ReviewSettingsPanel } from "../../features/practice/ReviewSettingsPanel";
import { WrongBook } from "../../features/practice/WrongBook";
import { PageHeader } from "../../shared/ui/PageHeader";

const PRACTICE_TABS = [
  { id: "review", label: "今日复习" },
  { id: "bank", label: "题库" },
  { id: "wrong", label: "错题本" },
  { id: "settings", label: "复习设置" },
] as const;

type PracticeTab = (typeof PRACTICE_TABS)[number]["id"];

export function PracticePage() {
  const [tab, setTab] = useState<PracticeTab>("review");

  return (
    <div className="space-y-6">
      <PageHeader
        title="复习"
        description="先想、再对照、最后评分。到期卡片一次一张，题库、错题本和复习设置分开管理。"
      />
      <div
        role="tablist"
        aria-label="复习功能"
        className="-mx-1 flex items-center gap-1 overflow-x-auto border-b border-slate-200 pb-px"
      >
        {PRACTICE_TABS.map((item) => {
          const active = tab === item.id;
          return (
            <button
              key={item.id}
              id={`practice-tab-${item.id}`}
              type="button"
              role="tab"
              aria-selected={active}
              aria-controls={`practice-panel-${item.id}`}
              onClick={() => setTab(item.id)}
              className={`inline-flex min-h-11 shrink-0 items-center whitespace-nowrap rounded-t-lg border-b-2 px-3 text-sm transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-600 focus-visible:ring-offset-2 ${
                active
                  ? "border-emerald-600 font-semibold text-emerald-900"
                  : "border-transparent font-medium text-slate-500 hover:border-slate-300 hover:text-slate-900"
              }`}
            >
              {item.label}
            </button>
          );
        })}
      </div>
      <div
        id={`practice-panel-${tab}`}
        role="tabpanel"
        aria-labelledby={`practice-tab-${tab}`}
      >
        {tab === "review" ? <ReviewSession /> : null}
        {tab === "bank" ? <QuestionBank /> : null}
        {tab === "wrong" ? <WrongBook /> : null}
        {tab === "settings" ? <ReviewSettingsPanel /> : null}
      </div>
    </div>
  );
}
