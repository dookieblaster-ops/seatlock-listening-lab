import path from "node:path";
import { expect, test } from "@playwright/test";

test("where the money matters ranks single-part catalog swaps", async ({ page }) => {
  test.setTimeout(300_000);
  await page.goto("/");
  const example = path.resolve(import.meta.dirname, "../../designs/examples/mdf-box.seatlock.json");
  await page.getByTestId("open-design-input").setInputFiles(example);
  await expect(page.getByTestId("scores")).toBeVisible({ timeout: 30_000 });
  const button = page.getByRole("button", { name: "Where the money matters" });
  await expect(button).toBeEnabled({ timeout: 20_000 });
  await button.click();
  const table = page.getByTestId("money-matters-table");
  await expect(table).toBeVisible({ timeout: 240_000 });
  await expect(table).toContainText("This design");
  await expect(table).toContainText("Amplifier");
  await expect(table).toContainText("Pref / $");
  await expect(page.getByTestId("cost-quality-note")).toContainText("Ranked");
  await table.getByRole("button", { name: "Open" }).nth(1).click();
  await expect(page.getByTestId("scores")).toBeVisible();
});
