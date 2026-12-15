import type { ComponentType } from "react";
import { Radio, type LucideIcon } from "lucide-react";
import { PresencePage } from "./presence/PresencePage";

export interface Tool {
  id: string;
  name: string;
  icon: LucideIcon;
  Page: ComponentType;
}

/** Everything Configy can set up. A new tool is one folder here and one entry. */
export const TOOLS: Tool[] = [{ id: "presence", name: "Discord presence", icon: Radio, Page: PresencePage }];
