import { BellOff, Bot, Layers, type LucideIcon, Settings, User } from "lucide-react";
import type { ComponentType } from "react";
import type { MessageKey } from "@/i18n";
import type { SettingsStateDto } from "@/ipc/generated/SettingsStateDto";
import { AccountPage } from "./AccountPage";
import { BotsPage } from "./BotsPage";
import { GeneralPage } from "./GeneralPage";
import { GroupingPage } from "./grouping/GroupingPage";
import { MutedPage } from "./muted/MutedPage";

export type SettingsPageId = "grouping" | "muted" | "bots" | "general" | "account";

export type PageProps = { state: SettingsStateDto };

export const pages: {
  id: SettingsPageId;
  title: MessageKey;
  icon: LucideIcon;
  component: ComponentType<PageProps>;
}[] = [
  {
    id: "grouping",
    title: "settings.page.grouping",
    icon: Layers,
    component: GroupingPage,
  },
  {
    id: "muted",
    title: "settings.page.muted",
    icon: BellOff,
    component: MutedPage,
  },
  {
    id: "bots",
    title: "settings.page.bots",
    icon: Bot,
    component: BotsPage,
  },
  {
    id: "general",
    title: "settings.page.general",
    icon: Settings,
    component: GeneralPage,
  },
  {
    id: "account",
    title: "settings.page.account",
    icon: User,
    component: AccountPage,
  },
];
