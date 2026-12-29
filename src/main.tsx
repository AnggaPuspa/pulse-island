import React from "react";
import ReactDOM from "react-dom/client";
import { PulseIslandApp } from "./app/PulseIslandApp";
import { applySemanticTokens, watchMotionPreference } from "./shared/design/tokens/apply-semantic-tokens";
import "./shared/design/tokens/tokens.css";
import "./shared/design/components/typography.css";
import "./shared/design/components/controls.css";
import "./app/pill-shell.css";
import "./app/pill-toast.css";
import "./app/pill-dock.css";
import "./app/panel-modules.css";
import "./app/panel-home.css";
import "./app/panel-views.css";
import "./app/panel-shelf.css";
import "./app/panel-forms.css";
import "./app/panel-clipboard-settings.css";
import "./app/panel-monitor.css";
import "./app/panel-planner.css";
import "./app/panel-planner-timeline.css";
import "./app/panel-notices.css";
import "./app/panel-notices-detail.css";
import "./app/panel-notices-list.css";
import "./app/panel-agents.css";
import "./app/panel-ai-usage.css";
import "./app/panel-settings.css";

applySemanticTokens();
watchMotionPreference();

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <PulseIslandApp />
  </React.StrictMode>,
);
