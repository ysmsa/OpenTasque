import { createHashRouter } from "react-router-dom";
import { AppShell } from "../components/layout/AppShell";
import { ModulePlaceholder } from "../components/ModulePlaceholder";
import { moduleEntries } from "../navigation/navigation";
import { Automation } from "../pages/Automation";
import { Calendar } from "../pages/Calendar";
import { Dashboard } from "../pages/Dashboard";
import { Habits } from "../pages/Habits";
import { Learn } from "../pages/Learn";
import { NotFound } from "../pages/NotFound";
import { Notes } from "../pages/Notes";
import { Schedule } from "../pages/Schedule";
import { Settings } from "../pages/Settings";
import { Tasks } from "../pages/Tasks";

/**
 * Hash routing works both under the Vite dev server and the Tauri asset
 * protocol in production without any server-side rewrite rules.
 */
export const router = createHashRouter([
  {
    path: "/",
    element: <AppShell />,
    children: [
      { index: true, element: <Dashboard /> },
      { path: "tasks", element: <Tasks /> },
      { path: "calendar", element: <Calendar /> },
      { path: "schedule", element: <Schedule /> },
      { path: "notes", element: <Notes /> },
      { path: "habits", element: <Habits /> },
      { path: "learn", element: <Learn /> },
      { path: "automation", element: <Automation /> },
      ...moduleEntries
        .filter(
          (entry) =>
            entry.key !== "tasks" &&
            entry.key !== "calendar" &&
            entry.key !== "schedule" &&
            entry.key !== "notes" &&
            entry.key !== "habits" &&
            entry.key !== "learn" &&
            entry.key !== "automation",
        )
        .map((entry) => ({
          path: entry.path.replace(/^\//, ""),
          element: <ModulePlaceholder entry={entry} />,
        })),
      { path: "settings", element: <Settings /> },
      { path: "*", element: <NotFound /> },
    ],
  },
]);
