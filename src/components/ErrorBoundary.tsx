import { Component, type ReactNode } from "react";
import { createTranslator } from "@/i18n";
import { Banner } from "./Banner";
import { TitleBarStrip } from "./TitleBarStrip";

export class ErrorBoundary extends Component<{ children: ReactNode }, { failed: boolean }> {
  state = { failed: false };

  static getDerivedStateFromError(): { failed: boolean } {
    return { failed: true };
  }

  render() {
    if (!this.state.failed) return this.props.children;

    const t = createTranslator(document.documentElement.lang);
    return (
      <div className="h-screen bg-panel-solid-bg">
        <TitleBarStrip />
        <div className="p-13">
          <Banner
            kind="failure"
            text={t("banner.screen_failed")}
            button={{ label: t("banner.reload"), onClick: () => location.reload() }}
          />
        </div>
      </div>
    );
  }
}
