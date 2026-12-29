import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { compiler } from "../../../scripts/check-classes";
import { Alert, AlertAction, AlertDescription, AlertTitle } from "./alert";
import { Avatar, AvatarFallback, AvatarGroup, AvatarImage } from "./avatar";
import { Badge } from "./badge";
import { Button } from "./button";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "./collapsible";
import { Input } from "./input";
import { ScrollArea } from "./scroll-area";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectSeparator,
  SelectTrigger,
  SelectValue,
} from "./select";
import { Skeleton } from "./skeleton";
import { Switch } from "./switch";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "./tabs";

test("fields, badges, avatars and alert actions render inside a scrolling area", () => {
  const { container } = render(
    <ScrollArea>
      <Input defaultValue="abc" />
      <AvatarGroup>
        <Avatar>
          <AvatarImage alt="" />
          <AvatarFallback>AB</AvatarFallback>
        </Avatar>
      </AvatarGroup>
      <Alert variant="destructive">
        <AlertTitle>A</AlertTitle>
        <AlertDescription>B</AlertDescription>
        <AlertAction>
          <Button>C</Button>
        </AlertAction>
      </Alert>
      <Badge>01</Badge>
      <Skeleton />
    </ScrollArea>,
  );
  const viewport = container.querySelector('[data-slot="scroll-area-viewport"]');
  expect(viewport?.classList.contains("[&>div]:block!")).toBe(true);
  expect(screen.getByDisplayValue("abc").classList.contains("text-13")).toBe(true);
  expect(screen.getByText("AB").dataset.slot).toBe("avatar-fallback");
  expect(screen.getByText("01").dataset.slot).toBe("badge");
  expect(screen.getByRole("alert").contains(screen.getByRole("button"))).toBe(true);
  expect(
    container.querySelector('[data-slot="scroll-area-viewport"] [data-slot="skeleton"]'),
  ).toBeTruthy();
});

test("the switch and collapsible expose state changes", () => {
  render(
    <Collapsible>
      <CollapsibleTrigger>A</CollapsibleTrigger>
      <CollapsibleContent>
        <Switch />
      </CollapsibleContent>
    </Collapsible>,
  );
  fireEvent.click(screen.getByRole("button"));
  const toggle = screen.getByRole("switch");
  fireEvent.click(toggle);
  expect(toggle.getAttribute("aria-checked")).toBe("true");
});

test("tabs expose the active panel and select value", () => {
  render(
    <Tabs defaultValue="a" orientation="vertical">
      <TabsList>
        <TabsTrigger value="a">A</TabsTrigger>
      </TabsList>
      <TabsContent value="a">
        <Select defaultValue="b">
          <SelectTrigger>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectGroup>
              <SelectLabel>A</SelectLabel>
              <SelectItem value="b">B</SelectItem>
            </SelectGroup>
            <SelectSeparator />
          </SelectContent>
        </Select>
      </TabsContent>
    </Tabs>,
  );
  expect(screen.getByRole("tablist").getAttribute("aria-orientation")).toBe("vertical");
  expect(screen.getByRole("tab").dataset.state).toBe("active");
  expect(screen.getByRole("combobox").textContent).toBe("B");
});

test("select items use the same highlight for keyboard and pointer focus", () => {
  render(
    <Select open>
      <SelectTrigger />
      <SelectContent>
        <SelectItem value="a">A</SelectItem>
      </SelectContent>
    </Select>,
  );
  expect(screen.getByRole("option").classList.contains("outline-hidden")).toBe(true);
});

test.each(["default", "ghost", "primary"] as const)(
  "%s buttons guard hover and press when disabled",
  (variant) => {
    render(<Button variant={variant} disabled />);
    const classes = [...screen.getByRole("button").classList];
    for (const name of classes.filter((name) => /(?:hover|active):/.test(name))) {
      expect(name).toMatch(/^not-disabled:(hover|active):/);
    }
    if (variant === "primary") {
      expect(classes).toContain("not-disabled:active:inset-ring-1");
      expect(classes).toContain("not-disabled:active:inset-ring-button-pressed-ring");
      return;
    }
    if (variant === "ghost") {
      expect(classes).toContain("not-disabled:active:text-button-text");
    } else {
      expect(classes).toContain("inset-ring-button-border");
      expect(classes.some((name) => name.includes("active:inset-ring"))).toBe(false);
    }
    const hover =
      variant === "ghost"
        ? "not-disabled:hover:bg-button-bg"
        : "not-disabled:hover:bg-button-hover-bg";
    const pressed = "not-disabled:active:bg-button-pressed-bg";
    expect(classes).toContain(hover);
    expect(classes).toContain(pressed);
    const [[, hoverOrder], [, pressedOrder]] = compiler.getClassOrder([hover, pressed]);
    expect(hoverOrder).not.toBeNull();
    expect(pressedOrder).toBeGreaterThan(hoverOrder ?? -1n);
  },
);
