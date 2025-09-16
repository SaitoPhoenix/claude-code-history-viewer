import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

import { Settings, Folder } from "lucide-react";

import { cn } from "@/utils/cn";
import { COLORS } from "@/constants/colors";

// useSmartUpdater removed for web version
import { useTranslation } from "react-i18next";
import { useModal } from "@/contexts/modal";
import { ThemeMenuGroup } from "./ThemeMenuGroup";
import { LanguageMenuGroup } from "./LanguageMenuGroup";

export const SettingDropdown = () => {
  const { t } = useTranslation("common");
  const { openModal } = useModal();

  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <button
            className={cn(
              "p-2 rounded-lg transition-colors cursor-pointer relative",
              COLORS.ui.text.disabled,
              "hover:text-gray-600 hover:bg-gray-100 dark:hover:text-gray-300 dark:hover:bg-gray-800"
            )}
          >
            <Settings className={cn("w-5 h-5", COLORS.ui.text.primary)} />
            {/* Update checking spinner removed for web version */}
          </button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-56">
          <DropdownMenuLabel>{t("settings.title")}</DropdownMenuLabel>
          <DropdownMenuSeparator />
          <DropdownMenuItem
            onClick={() => openModal("folderSelector", { mode: "change" })}
          >
            <Folder className={cn("mr-2 h-4 w-4", COLORS.ui.text.primary)} />
            <span>{t("settings.changeFolder")}</span>
          </DropdownMenuItem>
          {/* Feedback removed for web version */}
          {/* Update settings removed for web version */}
          <DropdownMenuSeparator />
          <ThemeMenuGroup />

          <DropdownMenuSeparator />
          <LanguageMenuGroup />

          {/* Manual update check removed for web version */}
        </DropdownMenuContent>
      </DropdownMenu>
    </>
  );
};
