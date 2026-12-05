"use client";

import { ArrowUpRight } from "lucide-react";
import Link from "next/link";
import {
  NavigationMenu,
  NavigationMenuContent,
  NavigationMenuItem,
  NavigationMenuLink,
  NavigationMenuList,
  NavigationMenuTrigger,
} from "@/components/ui/navigation";
import { cn } from "@/lib/classes";
import { navigation, type NavigationLink } from "./links";

const topLevel = "px-3 py-1.5 text-small text-ink-secondary hover:bg-transparent hover:text-ink";

type MenuLinkProps = {
  link: NavigationLink;
  className?: string;
};

function MenuLink({ link, className }: MenuLinkProps) {
  return (
    <NavigationMenuLink asChild className={cn("group justify-between gap-3", className)}>
      {link.isExternal ? (
        <a href={link.href} target="_blank" rel="noopener noreferrer">
          {link.label}
          <ArrowUpRight
            aria-hidden="true"
            className="size-3.5 text-ink-tertiary opacity-0 transition-opacity group-hover:opacity-100"
          />
        </a>
      ) : (
        <Link href={link.href}>{link.label}</Link>
      )}
    </NavigationMenuLink>
  );
}

export function DesktopMenu() {
  return (
    <NavigationMenu aria-label="Main">
      <NavigationMenuList>
        {navigation.map((entry) =>
          entry.kind === "group" ? (
            <NavigationMenuItem key={entry.label}>
              <NavigationMenuTrigger>{entry.label}</NavigationMenuTrigger>
              <NavigationMenuContent>
                <ul className={entry.columns === 2 ? "grid w-80 grid-cols-2" : "flex flex-col"}>
                  {entry.links.map((link) => (
                    <li key={link.label}>
                      <MenuLink link={link} />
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
