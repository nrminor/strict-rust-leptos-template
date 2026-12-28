import { expect, test } from "@playwright/test";

test("the server-rendered counter becomes interactive", async ({ page }) => {
  await page.goto("/");
  await expect(page).toHaveTitle("Welcome to Leptos");
  const counter = page.getByRole("button");
  await expect(counter).toHaveText("Click Me: 0");
  await counter.click();
  await expect(counter).toHaveText("Click Me: 1");
});
