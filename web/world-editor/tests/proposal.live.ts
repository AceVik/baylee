import { test, expect } from "@playwright/test";

// Explicit opt-in. The only POSTs allowed here generate and validate a
// proposal. Never accept or persist it in a developer's current workspace.
test("review one local model proposal without saving", async ({ page }, info) => {
  test.setTimeout(155_000);
  const origin = "http://127.0.0.1:28796";
  await page.route("**/*", (route) => {
    const request = route.request(),
      url = new URL(request.url());
    if (
      url.origin !== origin ||
      (request.method() !== "GET" && !["/api/check", "/api/draft"].includes(url.pathname))
    )
      return route.abort();
    return route.continue();
  });
  await page.goto(origin + "/");
  await expect(page.locator("#message")).toContainText("gültig");
  await page.locator("#ai").click();
  await expect(page.locator("#model")).toContainText("Lokales Modell");
  await expect(page.locator("#generate")).toBeEnabled();
  await page.locator("#steps").selectOption("1");
  await page
    .locator("#idea")
    .fill(
      "Genau eine kurze Botenquest. Mira bittet um die Übergabe eines Briefs an Juna. Kein Duell, kein neues Profil.",
    );
  await page.locator("#generate").click();
  await expect(page.locator("#result")).toHaveText(/^(?!.*schreibt).+$/, { timeout: 140_000 });
  await page.screenshot({ path: info.outputPath("proposal.png") });
  await expect(page.locator("#result")).toContainText("Prüfung bestanden");
  await expect(page.locator("#changes")).toContainText("Neu · Quest");
  await expect(page.locator("#apply")).toBeVisible();
  await page.locator("#close").click();
});
