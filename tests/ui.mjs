import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, readFile } from "node:fs/promises";
const require = createRequire(new URL("../ui/package.json", import.meta.url));
const pw = require("@playwright/test");
const browser = await pw[process.env.ENGINE || "chromium"].launch({
  channel: process.env.CHANNEL,
  executablePath: process.env.BROWSER_PATH,
});
const base = process.env.SOLARX_URL || "http://127.0.0.1:4317";
const out = "outputs/ui";
await mkdir(out, { recursive: true });
try {
  for (const [width, height] of [
    [1440, 900],
    [390, 844],
  ]) {
    const page = await browser.newPage({
      viewport: { width, height },
      locale: "en-US",
      reducedMotion: "reduce",
    });
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.setDefaultTimeout(5000);
    const btn = (name) => page.getByRole("button", { name, exact: true });
    const shot = (label) =>
      page.screenshot({ path: out + "/" + label + "-" + width + ".png" });
    let release;
    const hold = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      "**/api",
      async (route) => {
        await hold;
        await route.continue();
      },
      { times: 1 },
    );
    await page.goto(base);
    await btn("Cancel").waitFor();
    await page.getByText("Preparing device…").waitFor();
    release();
    await page.getByText("13.71", { exact: true }).waitFor();
    await shot("main");
    assert(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
    );
    await page.keyboard.press(
      process.env.ENGINE === "webkit" && process.platform === "darwin"
        ? "Alt+Tab"
        : "Tab",
    );
    assert(
      await page.evaluate(
        () =>
          document.activeElement.matches("button:focus-visible") &&
          getComputedStyle(document.activeElement).outlineStyle !== "none",
      ),
    );
    if (width < 500) await btn("Edit").click();
    const thickness = page.getByLabel("Thickness · nm");
    await thickness.fill("-50");
    await btn(width < 500 ? "Run" : "Run simulation").click();
    await page.getByRole("alert").waitFor();
    await shot("invalid");
    assert.equal(await page.locator("tbody tr").count(), 1);
    if (width < 500) await btn("Edit").click();
    await thickness.fill("250");
    await btn(width < 500 ? "Run" : "Run simulation").click();
    await page.getByText("#02 · Silicon junction").waitFor();
    await page.getByLabel("#1", { exact: true }).check();
    assert.equal(await page.locator(".legend span").count(), 3);
    const report = page.waitForEvent("download");
    await btn("HTML").click();
    const html = await readFile(await (await report).path(), "utf8");
    assert(
      !html.includes("<script") &&
        html.includes("#02") &&
        html.includes("voltage_v"),
    );
    await page.locator(".diag summary").click();
    const table = page.waitForEvent("download");
    await btn("Layer table CSV").click();
    assert.match(
      await readFile(await (await table).path(), "utf8"),
      /1,0.25,1.12/,
    );
    await btn("Bands").click();
    await page.locator("select").selectOption("2");
    await page.waitForFunction(
      () =>
        document.querySelector("select")?.value === "2" &&
        !document.querySelector("select")?.disabled,
    );
    for (const tab of ["Carriers", "Rates", "P–V", "EQE"])
      await btn(tab).click();
    await page.locator(".plot circle").first().waitFor();
    await page.getByText("IQE", { exact: true }).waitFor();
    const spectrumDownload = page.waitForEvent("download");
    await btn("EQE / IQE CSV · 1 W/m²").click();
    assert.match(
      await readFile(await (await spectrumDownload).path(), "utf8"),
      /eqe,iqe,reflectance,transmittance,active_absorption,parasitic_absorption/,
    );
    const download = page.waitForEvent("download");
    await btn("J–V CSV").click();
    assert.match(
      await readFile(await (await download).path(), "utf8"),
      /^voltage_v,current_ma_cm2/,
    );
    await page
      .locator("input[type=file]")
      .setInputFiles("examples/intrinsic.json");
    await page
      .locator(".name")
      .getByText("Intrinsic reference")
      .or(page.locator(".name"))
      .filter({ hasText: "Intrinsic reference" })
      .waitFor({ state: "attached" });
    await btn(width < 500 ? "Run" : "Run simulation").click();
    await page.getByText(/Missing efficiency/).waitFor();
    await btn("中文").click();
    await page.getByText(/无法计算效率/).waitFor();
    await shot("partial");
    await btn("EN").click();
    await btn("#01 · Silicon junction").click();
    if (width >= 500) {
      await page.getByText("Thickness sweep").click();
      await btn("Run sweep").click();
      await page.getByText("#07 · Silicon junction").waitFor();
      assert.equal(await page.locator(".legend span").count(), 5);
      await btn("Edit full device JSON").click();
      const field = page.locator("textarea");
      const device = JSON.parse(await field.inputValue());
      device.name = "Long device name ".repeat(25);
      device.scan.points = 4001;
      device.layers.forEach((l) => (l.cells = 1024));
      await field.fill(JSON.stringify(device));
      await btn("Validate & apply").click();
      await page.locator("dialog").waitFor({ state: "hidden" });
      assert(
        await page.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
      );
      await btn("Run simulation").click();
      await btn("Cancel").click();
      await page.getByText("Cancelled", { exact: false }).first().waitFor();
      assert.equal(await page.locator("tbody tr").count(), 7);
    }
    await page
      .locator("input[type=file]")
      .setInputFiles("examples/ion-scan.yaml");
    await page
      .locator(".name")
      .filter({ hasText: "Blocking ion ramp" })
      .waitFor({ state: "attached" });
    if (width >= 500) {
      await btn("Experiment").click();
      await page.getByText("Advanced physics").click();
      assert(await page.getByLabel("Return sweep").isChecked());
    }
    await btn(width < 500 ? "Run" : "Run simulation").click();
    await page.getByText(/Time scan in acquisition order/).waitFor();
    assert(await btn("EQE").isDisabled());
    await btn("Carriers").click();
    await page.locator(".legend").getByText(/Ions/).waitFor();
    await page.locator("select").selectOption("80");
    await page.waitForFunction(
      () => document.querySelector("select")?.value === "80",
    );
    const trace = page.waitForEvent("download");
    await btn("J–V CSV").click();
    const lines = (await readFile(await (await trace).path(), "utf8"))
      .trim()
      .split("\n");
    assert.equal(lines.length, 82);
    assert.match(lines[0], /^time_s,voltage_v/);
    assert.equal(Number(lines.at(-1).split(",")[0]), 0.008);
    assert.deepEqual(errors, []);
    await page.close();
    console.log("OK", width);
  }
} finally {
  await browser.close();
}
