import { createBrowserRouter } from "react-router-dom";

import { GuestOnly, RequireAuth } from "../features/auth/guards";
import { AppLayout } from "./layouts/AppLayout";
import { AuthLayout } from "./layouts/AuthLayout";
import { AiChatPage } from "../pages/ai/AiChatPage";
import { ArchivePage } from "../pages/archives/ArchivePage";
import { LoginPage } from "../pages/auth/LoginPage";
import { RegisterPage } from "../pages/auth/RegisterPage";
import { KnowledgeDocumentPage } from "../pages/kb/KnowledgeDocumentPage";
import { KnowledgeHubPage } from "../pages/kb/KnowledgeHubPage";
import { KnowledgePage } from "../pages/kb/KnowledgePage";
import { PublicDocumentPage } from "../pages/kb/PublicDocumentPage";
import { AttachmentsPage } from "../pages/attachments/AttachmentsPage";
import { SharingPage } from "../pages/sharing/SharingPage";
import { MasteryPage } from "../pages/mastery/MasteryPage";
import { NotFoundPage } from "../pages/NotFoundPage";
import { PracticePage } from "../pages/practice/PracticePage";
import { ProjectDetailPage } from "../pages/projects/ProjectDetailPage";
import { ProjectsPage } from "../pages/projects/ProjectsPage";
import { QuestionsPage } from "../pages/questions/QuestionsPage";
import { RecordEditorPage } from "../pages/records/RecordEditorPage";
import { SearchPage } from "../pages/search/SearchPage";
import { SettingsPage } from "../pages/settings/SettingsPage";
import { StatsPage } from "../pages/stats/StatsPage";
import { TemplatesPage } from "../pages/templates/TemplatesPage";
import { TodayPage } from "../pages/today/TodayPage";

export const router = createBrowserRouter([
  {
    element: (
      <GuestOnly>
        <AuthLayout />
      </GuestOnly>
    ),
    children: [
      { path: "/login", element: <LoginPage /> },
      { path: "/register", element: <RegisterPage /> },
    ],
  },
  {
    path: "/",
    element: (
      <RequireAuth>
        <AppLayout />
      </RequireAuth>
    ),
    children: [
      { index: true, element: <TodayPage /> },
      { path: "projects", element: <ProjectsPage /> },
      { path: "projects/:projectId", element: <ProjectDetailPage /> },
      { path: "templates", element: <TemplatesPage /> },
      { path: "search", element: <SearchPage /> },
      { path: "knowledge", element: <KnowledgeHubPage /> },
      { path: "knowledge/documents/:documentId", element: <PublicDocumentPage /> },
      { path: "attachments", element: <AttachmentsPage /> },
      { path: "sharing", element: <SharingPage /> },
      { path: "projects/:projectId/kb", element: <KnowledgePage /> },
      {
        path: "projects/:projectId/kb/documents/:documentId",
        element: <KnowledgeDocumentPage />,
      },
      { path: "mastery", element: <MasteryPage /> },
      { path: "questions", element: <QuestionsPage /> },
      { path: "practice", element: <PracticePage /> },
      { path: "ai", element: <AiChatPage /> },
      { path: "ai/sessions/:sessionId", element: <AiChatPage /> },
      { path: "projects/:projectId/ai", element: <AiChatPage /> },
      {
        path: "projects/:projectId/ai/sessions/:sessionId",
        element: <AiChatPage />,
      },
      { path: "records/new", element: <RecordEditorPage /> },
      { path: "records/:recordId/edit", element: <RecordEditorPage /> },
      { path: "archives/:date", element: <ArchivePage /> },
      { path: "stats", element: <StatsPage /> },
      { path: "settings", element: <SettingsPage /> },
      { path: "*", element: <NotFoundPage /> },
    ],
  },
]);
