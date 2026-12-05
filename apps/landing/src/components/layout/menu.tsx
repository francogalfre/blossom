"use client";

import {
  NavigationMenu,
  NavigationMenuContent,
  NavigationMenuItem,
  NavigationMenuLink,
  NavigationMenuList,
  NavigationMenuTrigger,
} from "@ui-sdk/react/navigation-menu";
import Link from "next/link";
import { navigation, type NavigationLink } from "./links";

const topLevel = "px-3.5 py-1.5 text-small text-ink hover:text-ink-secondary";

const flyout = "rounded-card border border-line-soft bg-card px-4 py-3 text-small shadow-flyout";

type MenuLinkProps = {
  link: NavigationLink;
  className: string;
};

function MenuLink({ link, className }: MenuLinkProps) {
  return (
    <NavigationMenuLink
      className={`group inline-flex items-center ${className}`}
      render={
        link.isExternal ? (
          <a href={link.href} target="_blank" rel="noopener noreferrer" />
        ) : (
          <Link href={link.href} />
        )
      }
    >
      {link.label}
      {link.isExternal ? (
        <span
          aria-hidden="true"
          className="ml-1 opacity-0 transition-opacity group-hover:opacity-100"
        >
          ↗
        </span>
      ) : null}
    </NavigationMenuLink>
  );
}

export function DesktopMenu() {
  return (
    <NavigationMenu aria-label="Main">
      <NavigationMenuList className="flex items-center">
        {navigation.map((entry) =>
          entry.kind === "group" ? (
            <NavigationMenuItem key={entry.label}>
              <NavigationMenuTrigger className={topLevel}>{entry.label}</NavigationMenuTrigger>
              <NavigationMenuContent side="bottom" align="start" sideOffset={8} className={flyout}>
                <ul className={entry.columns === 2 ? "grid grid-cols-2 gap-x-4" : "flex flex-col"}>
                  {entry.links.map((link) => (
                    <li key={link.label} className="min-w-32">
                      <MenuLink link={link} className="py-1.5 text-ink hover:text-ink-secondary" />
                    </li>
                  ))}
                </ul>
              </NavigationMenuContent>
            </NavigationMenuItem>
          ) : (
            <NavigationMenuItem key={entry.label}>
              <MenuLink link={entry} className={topLevel} />
            </NavigationMenuItem>
          ),
        )}
      </NavigationMenuList>
    </NavigationMenu>
  );
}
