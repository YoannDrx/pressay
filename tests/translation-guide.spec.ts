import { test, expect } from "@playwright/test";

test("the guided exercise shows the configured Shift side and can be skipped", async ({
  page,
}) => {
  await page.goto("/tests/fixtures/translation-guide.html");
  await expect(page.getByRole("status")).toContainText("Maj droite");
  const field = page.getByRole("textbox", { name: "Ta traduction en anglais" });
  await field.fill("I'll be there tomorrow morning.");
  await expect(field).toHaveValue("I'll be there tomorrow morning.");
  await page.getByRole("button", { name: "Fermer le guide" }).click();
  await expect(field).toHaveCount(0);
});

for (const [scenario, hint, destination] of [
  ["model", "Whisper Small", "models"],
  ["shortcut", "raccourci", "general"],
  ["source", "langue parlée", "general"],
]) {
  test(`the guide explains and opens the relevant settings for ${scenario}`, async ({
    page,
  }) => {
    await page.goto(
      `/tests/fixtures/translation-guide.html?scenario=${scenario}`,
    );
    await expect(page.getByRole("status")).toContainText(hint);
    await page.evaluate(() =>
      window.addEventListener("pressay:navigate", (event) => {
        document.body.dataset.destination = (
          event as CustomEvent<string>
        ).detail;
      }),
    );
    await page.getByRole("button", { name: /Ouvrir/ }).click();
    await expect(page.locator("body")).toHaveAttribute(
      "data-destination",
      destination,
    );
  });
}
