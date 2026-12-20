import { expect, test } from "@playwright/test";

test("opens the rotary array, shows cost, and turns the sound", async ({ page }) => {
  test.setTimeout(90_000);
  await page.goto("/");
  await expect(page.getByTestId("engine-version")).toContainText("0.1.0", { timeout: 15_000 });
  await page.getByTestId("load-rotary-example").click();
  await expect(page.getByTestId("design-name")).toHaveText("rotary-array.seatlock.json", {
    timeout: 20_000,
  });
  await expect(page.getByTestId("outer-kind")).toContainText("ring", { timeout: 20_000 });
  await expect(page.getByTestId("rotary-panel")).toBeVisible();
  await expect(page.getByTestId("rotary-limits")).toContainText("drivers stay still");
  await expect(page.getByTestId("rotary-limits")).toContainText("Pitch shift");
  await expect(page.getByTestId("rotary-limits")).toContainText("where the listener sits");
  await expect(page.getByTestId("cost-note")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByTestId("scores")).toContainText("Cost:", { timeout: 30_000 });
  await expect(page.getByTestId("response-graph")).toBeVisible({ timeout: 30_000 });
  await expect(page.locator("canvas")).toBeVisible({ timeout: 20_000 });

  await page.getByTestId("rotary-enable").check();
  await expect(page.getByTestId("rotary-turn-graph")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByTestId("response-graph")).toHaveCount(0);
  await expect(page.getByTestId("rotary-cost")).toContainText("Cost:");
  await page.getByTestId("rotary-rpm-300").click();
  await expect(page.getByTestId("rotary-rpm-value")).toHaveText("300");

  await page.getByTestId("rotary-enable").uncheck();
  await expect(page.getByTestId("response-graph")).toBeVisible({ timeout: 30_000 });
});
