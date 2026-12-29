import { fireEvent, render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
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
    <Tabs defaultValue="a">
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
  expect(screen.getByRole("tab").dataset.state).toBe("active");
  expect(screen.getByRole("combobox").textContent).toBe("B");
});
